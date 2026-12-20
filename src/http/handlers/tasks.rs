use laravel::db;
use laravel::http::UploadedFile;
use laravel::model::{create, update};
use laravel::prelude::*;
use laravel::storage;
use laravel::time::ToSpan;
use laravel::validation::{Field, RuleError, Sometimes, ValidationRule, invalid};
use serde::Serialize;
use serde_json::{Value, json};

use crate::config::uploads::UploadSettings;
use crate::http::responses;
use crate::jobs::DeleteTaskFiles;
use crate::models::{Media, Task, TaskStatus, User};

#[laravel::input(fills = Task)]
#[validate(authenticated)]
pub struct NewTask {
    #[validate(required, max_length(255), alpha_dash)]
    title: String,
    #[validate(required, max_length(255))]
    description: String,
    #[fill(skip)]
    status: Option<TaskStatus>,
    #[fill(skip)]
    #[validate(
        max_items(5),
        extensions("jpg", "jpeg", "png", "gif", "pdf", "doc", "docx", "csv", "xls", "xlsx", "txt"),
        max_kilobytes(2048),
        each(ContentMatchesName)
    )]
    files: Option<Vec<UploadedFile>>,
}

#[laravel::input(fills = Task)]
#[validate(authenticated)]
pub struct TaskChanges {
    #[validate(required, max_length(255), alpha_dash)]
    title: Sometimes<String>,
    #[validate(required, max_length(255))]
    description: Sometimes<String>,
    status: Sometimes<TaskStatus>,
    #[fill(skip)]
    #[validate(
        max_items(5),
        extensions("jpg", "jpeg", "png", "gif", "pdf", "doc", "docx", "csv", "xls", "xlsx", "txt"),
        max_kilobytes(2048),
        each(ContentMatchesName)
    )]
    files: Option<Vec<UploadedFile>>,
}

/// The file's first bytes agree with its extension, so a renamed file can't pose as another type.
struct ContentMatchesName;

impl ValidationRule for ContentMatchesName {
    async fn validate(&self, field: &Field<'_>) -> Result<(), RuleError> {
        let Some(file) = field.value.and_then(|value| value.as_file()) else {
            return Ok(());
        };

        if !matches_extension(&extension(file), &file.bytes().await?) {
            return Err(field.reject("The file's contents don't match its extension."));
        }

        Ok(())
    }
}

fn extension(file: &UploadedFile) -> String {
    file.client_extension().unwrap_or_default().to_lowercase()
}

fn matches_extension(extension: &str, bytes: &[u8]) -> bool {
    match extension {
        "jpg" | "jpeg" => bytes.starts_with(&[0xFF, 0xD8, 0xFF]),
        "png" => bytes.starts_with(b"\x89PNG\r\n\x1a\n"),
        "gif" => bytes.starts_with(b"GIF87a") || bytes.starts_with(b"GIF89a"),
        "pdf" => bytes.starts_with(b"%PDF-"),
        // Office files are ZIP archives, or OLE containers in the older formats...
        "docx" | "xlsx" => bytes.starts_with(b"PK\x03\x04"),
        "doc" | "xls" => bytes.starts_with(&[0xD0, 0xCF, 0x11, 0xE0, 0xA1, 0xB1, 0x1A, 0xE1]),
        // Text has no signature, so binary data, markup and scripts are what give it away...
        "csv" | "txt" => {
            let text = bytes.strip_prefix(b"\xEF\xBB\xBF").unwrap_or(bytes).trim_ascii_start();

            !text.contains(&0) && !text.starts_with(b"<") && !text.starts_with(b"#!")
        }
        _ => false,
    }
}

/// The type to store, taken from the validated extension rather than the client's header.
fn mime_type(extension: &str) -> &'static str {
    match extension {
        "jpg" | "jpeg" => "image/jpeg",
        "png" => "image/png",
        "gif" => "image/gif",
        "pdf" => "application/pdf",
        "doc" => "application/msword",
        "docx" => "application/vnd.openxmlformats-officedocument.wordprocessingml.document",
        "xls" => "application/vnd.ms-excel",
        "xlsx" => "application/vnd.openxmlformats-officedocument.spreadsheetml.sheet",
        "csv" => "text/csv",
        "txt" => "text/plain",
        _ => "application/octet-stream",
    }
}

#[derive(Serialize)]
struct TaskResource {
    #[serde(flatten)]
    task: Task,
    file_url: Vec<String>,
}

impl TaskResource {
    async fn new(task: Task) -> laravel::Result<Self> {
        let disk = storage::disk("local")?;
        let mut file_url = Vec::new();

        for media in task.media.iter() {
            // Downloaded rather than displayed, so an upload never renders on the API's origin...
            let url = disk.download(&media.path)?.temporary_url(30.minutes()).await?;
            file_url.push(url);
        }

        Ok(Self { task, file_url })
    }
}

pub async fn index(Authenticated(user): Authenticated<User>) -> laravel::Result<Json<Value>> {
    let page = Task::query()
        .filter(Task::user_id.eq(user.id))
        .with(Task::media)
        .order_by(Task::id)
        .paginate(15)
        .await?;

    let meta = json!({
        "current_page": page.current_page(),
        "last_page": page.last_page(),
        "per_page": page.per_page(),
        "total": page.total(),
    });

    let mut tasks = Vec::new();
    for task in page.into_items() {
        tasks.push(TaskResource::new(task).await?);
    }

    Ok(responses::paginated("Tasks retrieved successfully.", tasks, meta))
}

pub async fn store(
    Authenticated(user): Authenticated<User>,
    Valid(input): Valid<NewTask>,
) -> laravel::Result<(StatusCode, Json<Value>)> {
    let mut stored = Vec::new();
    let saved = db::transaction(async |_| {
        let task = create!(Task {
            user: &user,
            status: input.status.unwrap_or(TaskStatus::Open),
            ..&input
        })
        .await?;
        attach(&user, &task, input.files.as_deref(), &mut stored).await?;

        Ok(task)
    })
    .await;

    if saved.is_err() {
        discard(&stored).await;
    }
    let mut task = saved?;

    task.load(Task::media).await?;

    Ok((
        StatusCode::CREATED,
        responses::data("Task created successfully.", TaskResource::new(task).await?),
    ))
}

pub async fn show(Authenticated(user): Authenticated<User>, Params(id): Params<u64>) -> laravel::Result<Json<Value>> {
    let mut task = find(&user, id).await?;
    task.load(Task::media).await?;

    Ok(responses::data(
        "Task retrieved successfully.",
        TaskResource::new(task).await?,
    ))
}

pub async fn update(
    Authenticated(user): Authenticated<User>,
    Params(id): Params<u64>,
    Valid(input): Valid<TaskChanges>,
) -> laravel::Result<Json<Value>> {
    let mut task = find(&user, id).await?;

    let mut stored = Vec::new();
    let saved = db::transaction(async |_| {
        update!(task { ..&input }).await?;
        attach(&user, &task, input.files.as_deref(), &mut stored).await
    })
    .await;

    if saved.is_err() {
        discard(&stored).await;
    }
    saved?;

    Ok(responses::message("Task updated successfully."))
}

pub async fn destroy(
    Authenticated(user): Authenticated<User>,
    Params(id): Params<u64>,
) -> laravel::Result<Json<Value>> {
    let task = find(&user, id).await?;
    let task_id = task.id;

    // The job is only queued once the delete commits. The database cascades to the media rows.
    db::transaction(async |_| {
        task.delete().await?;
        DeleteTaskFiles { task_id }.dispatch().await?;

        Ok(())
    })
    .await?;

    Ok(responses::message("Task deleted successfully."))
}

/// Another user's task is reported as missing, so IDs reveal nothing.
async fn find(user: &User, id: u64) -> laravel::Result<Task> {
    Task::query()
        .filter(Task::id.eq(id))
        .filter(Task::user_id.eq(user.id))
        .first_or_fail()
        .await
}

async fn attach(
    user: &User,
    task: &Task,
    files: Option<&[UploadedFile]>,
    stored: &mut Vec<String>,
) -> laravel::Result<()> {
    let files = files.unwrap_or_default();
    if files.is_empty() {
        return Ok(());
    }
    check_quota(user, task, files).await?;

    for file in files {
        let extension = extension(file);
        let file_name = format!("{}.{extension}", laravel::str::uuid7());
        let path = file
            .store_as(Task::directory(task.id), &file_name)
            .disk("local")
            .await?;
        stored.push(path.clone());

        create!(Media {
            task_id: task.id,
            file_name: file_name,
            original_file_name: file.client_name().chars().take(255).collect::<String>(),
            mime_type: mime_type(&extension),
            extension: extension,
            size: i64::try_from(file.size())?,
            path: path,
        })
        .await?;
    }

    Ok(())
}

async fn check_quota(user: &User, task: &Task, files: &[UploadedFile]) -> laravel::Result<()> {
    let config = laravel::config();
    let limits = config.section::<UploadSettings>();
    // Held until commit, so simultaneous uploads can't each fit under the same remaining space...
    User::query()
        .filter(User::id.eq(user.id))
        .lock_for_update()
        .first_or_fail()
        .await?;

    let on_task = Media::query().filter(Media::task_id.eq(task.id)).count().await?;
    if on_task + u64::try_from(files.len())? > limits.max_files_per_task {
        invalid!(files => format!("A task may hold {} files.", limits.max_files_per_task));
    }

    let task_ids: Vec<u64> = Task::query().filter(Task::user_id.eq(user.id)).pluck(Task::id).await?;
    let used: Option<i64> = Media::query()
        .filter(Media::task_id.is_in(task_ids))
        .sum(Media::size)
        .await?;
    let mut total = used.unwrap_or(0);
    for file in files {
        total = total.saturating_add(i64::try_from(file.size())?);
    }
    if total > limits.max_bytes_per_user {
        invalid!(files => "You have reached your storage limit.");
    }

    Ok(())
}

/// Removes files whose database records were rolled back.
async fn discard(paths: &[String]) {
    for path in paths {
        let deleted = async { storage::disk("local")?.delete(path).await }.await;
        if let Err(error) = deleted {
            tracing::error!(%path, %error, "Could not remove an orphaned upload");
        }
    }
}
