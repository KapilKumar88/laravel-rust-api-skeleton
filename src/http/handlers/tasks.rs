use laravel::db;
use laravel::http::UploadedFile;
use laravel::model::{create, update};
use laravel::prelude::*;
use laravel::storage;
use laravel::time::ToSpan;
use laravel::validation::Sometimes;
use serde::Serialize;
use serde_json::{Value, json};

use crate::http::responses;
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
        max_kilobytes(2048)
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
        max_kilobytes(2048)
    )]
    files: Option<Vec<UploadedFile>>,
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
            file_url.push(disk.temporary_url(&media.path, 30.minutes()).await?);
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
    let mut task = db::transaction(async |_| {
        let task = create!(Task {
            user: &user,
            status: input.status.unwrap_or(TaskStatus::Open),
            ..&input
        })
        .await?;
        attach(&task, input.files.as_deref()).await?;

        Ok(task)
    })
    .await?;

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

    db::transaction(async |_| {
        update!(task { ..&input }).await?;
        attach(&task, input.files.as_deref()).await
    })
    .await?;

    Ok(responses::message("Task updated successfully."))
}

pub async fn destroy(
    Authenticated(user): Authenticated<User>,
    Params(id): Params<u64>,
) -> laravel::Result<Json<Value>> {
    let task = find(&user, id).await?;
    let directory = directory(&task);

    // The database cascades to the task's media rows.
    task.delete().await?;
    storage::disk("local")?.delete_directory(&directory).await?;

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

fn directory(task: &Task) -> String {
    format!("task-{}", task.id)
}

async fn attach(task: &Task, files: Option<&[UploadedFile]>) -> laravel::Result<()> {
    for file in files.unwrap_or_default() {
        // Validation has already limited the client's extension to the allowed list.
        let extension = file.client_extension().unwrap_or_default().to_lowercase();
        let file_name = format!("{}.{extension}", laravel::str::uuid7());
        let path = file.store_as(directory(task), &file_name).disk("local").await?;

        create!(Media {
            task_id: task.id,
            file_name: file_name,
            original_file_name: file.client_name().chars().take(255).collect::<String>(),
            mime_type: file
                .content_type()
                .or(file.client_content_type())
                .unwrap_or("application/octet-stream"),
            extension: extension,
            size: i64::try_from(file.size())?,
            path: path,
        })
        .await?;
    }

    Ok(())
}
