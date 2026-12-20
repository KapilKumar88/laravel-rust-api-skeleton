use app::jobs::DeleteTaskFiles;
use app::models::{ErrorLog, Media, PersonalAccessToken, Task, TaskStatus, User};
use futures_util::TryStreamExt;
use laravel::http::client::Attachment;
use laravel::model::create;
use laravel::testing::prelude::*;
use laravel::time::ToSpan;
use laravel::{db, queue, storage};

async fn user() -> laravel::Result<User> {
    User::factory().create().await
}

/// The path and query of the first signed link on the task.
async fn file_link(app: &Application, user: &User, task: &Task) -> String {
    let response = app.get(format!("/api/v1/task/{}", task.id)).acting_as(user).await;
    response.assert_ok();
    let url = response.json()["data"]["file_url"][0]
        .as_str()
        .expect("a link")
        .to_owned();

    url[url.find("/storage/").expect("a storage path")..].to_owned()
}

#[laravel::test]
async fn a_user_creates_reads_updates_and_deletes_a_task(app: Application) -> laravel::Result<()> {
    let user = user().await?;

    let created = app
        .post("/api/v1/task")
        .acting_as(&user)
        .json(json!({ "title": "write-docs", "description": "All of them." }))
        .await;
    created.assert_created().assert_json(json!({
        "success": true,
        "data": { "user_id": user.id, "title": "write-docs", "status": "OPEN", "file_url": [] },
    }));
    assert!(created.json()["data"].get("user").is_none());

    let task = Task::query().first_or_fail().await?;
    let uri = format!("/api/v1/task/{}", task.id);

    app.put(&uri)
        .acting_as(&user)
        .json(json!({ "status": "in_progress" }))
        .await
        .assert_ok();
    app.get(&uri)
        .acting_as(&user)
        .await
        .assert_ok()
        .assert_json(json!({ "data": { "title": "write-docs", "status": "IN_PROGRESS" } }));

    app.patch(&uri)
        .acting_as(&user)
        .json(json!({ "title": "shipped", "status": "CLOSE" }))
        .await
        .assert_ok();
    let task = Task::find_or_fail(task.id).await?;
    assert_eq!(task.title, "shipped");
    assert_eq!(task.description, "All of them.");
    assert_eq!(task.status, TaskStatus::Close);

    app.delete(&uri).acting_as(&user).await.assert_ok();
    app.get(&uri).acting_as(&user).await.assert_not_found();

    Ok(())
}

#[laravel::test]
async fn other_users_tasks_are_not_found(app: Application) -> laravel::Result<()> {
    let task = Task::factory().create().await?;
    let stranger = user().await?;
    let uri = format!("/api/v1/task/{}", task.id);

    app.get(&uri).acting_as(&stranger).await.assert_not_found();
    app.put(&uri)
        .acting_as(&stranger)
        .json(json!({ "title": "mine" }))
        .await
        .assert_not_found();
    app.delete(&uri).acting_as(&stranger).await.assert_not_found();
    app.get("/api/v1/task")
        .acting_as(&stranger)
        .await
        .assert_ok()
        .assert_json(json!({ "meta": { "total": 0 } }));

    assert_eq!(Task::find_or_fail(task.id).await?.title, task.title);

    Ok(())
}

#[laravel::test]
async fn guests_cannot_reach_tasks(app: Application) {
    app.get("/api/v1/task").await.assert_unauthorized();
    app.post("/api/v1/task").await.assert_unauthorized();
}

#[laravel::test]
async fn tasks_are_listed_fifteen_to_a_page(app: Application) -> laravel::Result<()> {
    let user = user().await?;
    for _ in 0..16 {
        create!(Task::factory() { user: &user }).await?;
    }

    app.get("/api/v1/task?page=2")
        .acting_as(&user)
        .await
        .assert_ok()
        .assert_json(json!({
            "meta": { "current_page": 2, "last_page": 2, "per_page": 15, "total": 16 },
        }));

    let response = app.get("/api/v1/task").acting_as(&user).await;
    let body = response.json();
    let ids: Vec<u64> = body["data"]
        .as_array()
        .expect("a list")
        .iter()
        .filter_map(|task| task["id"].as_u64())
        .collect();
    assert_eq!(ids.len(), 15);
    assert!(ids.is_sorted());

    Ok(())
}

#[laravel::test]
async fn task_input_is_validated(app: Application) -> laravel::Result<()> {
    let user = user().await?;
    let task = create!(Task::factory() { user: &user }).await?;

    for body in [
        json!({}),
        json!({ "title": "has a space", "description": "x" }),
        json!({ "title": "ok", "description": "x".repeat(256) }),
        json!({ "title": "ok", "description": "x", "status": "done" }),
    ] {
        app.post("/api/v1/task")
            .acting_as(&user)
            .json(body)
            .await
            .assert_unprocessable();
    }

    for body in [
        json!({ "title": null }),
        json!({ "description": "" }),
        json!({ "status": null }),
    ] {
        app.patch(format!("/api/v1/task/{}", task.id))
            .acting_as(&user)
            .json(body)
            .await
            .assert_unprocessable();
    }

    Ok(())
}

#[laravel::test]
async fn attachments_are_validated(app: Application) -> laravel::Result<()> {
    let disk = storage::fake("local")?;
    let user = user().await?;

    for attachment in [Attachment::fake("script.php", 1), Attachment::fake("large.pdf", 2049)] {
        app.post("/api/v1/task")
            .acting_as(&user)
            .form([("title", "upload"), ("description", "x")])
            .attach("files[]", attachment)
            .await
            .assert_unprocessable();
    }

    let mut request = app
        .post("/api/v1/task")
        .acting_as(&user)
        .form([("title", "upload"), ("description", "x")]);
    for number in 0..6 {
        request = request.attach("files[]", Attachment::fake(format!("{number}.txt"), 1));
    }
    request.await.assert_unprocessable();

    for (name, contents) in [
        ("notes.txt", &b"<html><script>alert(1)</script>"[..]),
        ("data.csv", b"MZ\x90\0\x03\0"),
        ("photo.jpg", b"plain text"),
        ("report.pdf", b"PK\x03\x04"),
    ] {
        app.post("/api/v1/task")
            .acting_as(&user)
            .form([("title", "upload"), ("description", "x")])
            .attach("files[]", Attachment::from_data(contents, name))
            .await
            .assert_unprocessable();
    }

    assert_eq!(Task::query().count().await?, 0);
    let stored: Vec<String> = disk.all_files("").try_collect().await?;
    assert!(stored.is_empty());

    Ok(())
}

#[laravel::test]
async fn attachments_are_stored_served_by_signed_links_and_deleted(app: Application) -> laravel::Result<()> {
    let disk = storage::fake("local")?;
    let user = user().await?;

    app.post("/api/v1/task")
        .acting_as(&user)
        .form([("title", "upload"), ("description", "x")])
        .attach("files[]", Attachment::from_data("a,b\n1,2\n", "Report.CSV"))
        .await
        .assert_created();

    let task = Task::query().first_or_fail().await?;
    let uri = format!("/api/v1/task/{}", task.id);

    app.put(&uri)
        .acting_as(&user)
        .attach("files[]", Attachment::fake_image("photo.png", 2, 2))
        .await
        .assert_ok();
    app.patch(&uri)
        .acting_as(&user)
        .attach("files[]", Attachment::from_data("notes", "notes.txt"))
        .await
        .assert_ok();

    let media = Media::query().order_by(Media::id).get().await?;
    assert_eq!(media.len(), 3);
    assert_eq!(media[0].original_file_name, "Report.CSV");
    assert_eq!(media[0].extension, "csv");
    assert_eq!(media[0].size, 8);
    assert_eq!(media[1].mime_type, "image/png");
    for file in media.iter() {
        assert!(file.path.starts_with(&format!("task-{}/", task.id)));
        disk.assert_exists(&file.path).await;
    }

    let link = file_link(&app, &user, &task).await;
    app.get(&link)
        .await
        .assert_ok()
        .assert_see("a,b")
        .assert_header_contains("content-disposition", "attachment");
    app.get(link.split('?').next().expect("a path"))
        .await
        .assert_not_found();
    app.travel(31.minutes());
    app.get(&link).await.assert_not_found();
    app.travel_back();

    app.delete(&uri).acting_as(&user).await.assert_ok();
    assert_eq!(Media::query().count().await?, 0);
    for file in media.iter() {
        disk.assert_missing(&file.path).await;
    }

    Ok(())
}

#[laravel::test]
async fn a_server_error_is_recorded_and_answered_with_its_id(app: Application) -> laravel::Result<()> {
    let disk = storage::fake("local")?;
    let user = user().await?;
    let task = create!(Task::factory() { user: &user }).await?;
    // A file where the task's directory belongs makes storing the upload fail.
    disk.put(&format!("task-{}", task.id), "in the way").await?;

    let response = app
        .patch(format!("/api/v1/task/{}", task.id))
        .acting_as(&user)
        .form([("title", "renamed")])
        .attach("files[]", Attachment::from_data("notes", "notes.txt"))
        .await;
    response
        .assert_server_error()
        .assert_json(json!({ "success": false, "message": "Internal server error." }));

    let error = ErrorLog::query().first_or_fail().await?;
    assert_eq!(response.json()["error_id"], error.error_id.as_str());
    assert_eq!(Task::find_or_fail(task.id).await?.title, task.title);

    Ok(())
}

#[laravel::test]
async fn office_documents_are_accepted(app: Application) -> laravel::Result<()> {
    let _disk = storage::fake("local")?;
    let user = user().await?;
    let ole = &[0xD0, 0xCF, 0x11, 0xE0, 0xA1, 0xB1, 0x1A, 0xE1][..];

    app.post("/api/v1/task")
        .acting_as(&user)
        .form([("title", "upload"), ("description", "x")])
        .attach("files[]", Attachment::from_data(&b"PK\x03\x04"[..], "a.docx"))
        .attach("files[]", Attachment::from_data(&b"PK\x03\x04"[..], "b.xlsx"))
        .attach("files[]", Attachment::from_data(ole, "c.doc"))
        .attach("files[]", Attachment::from_data(ole, "d.xls"))
        .attach("files[]", Attachment::from_data(&b"%PDF-1.7"[..], "e.pdf"))
        .await
        .assert_created();

    Ok(())
}

async fn stored_media(task: &Task, size: i64) -> laravel::Result<()> {
    create!(Media {
        task_id: task.id,
        file_name: "a.txt",
        original_file_name: "a.txt",
        mime_type: "text/plain",
        extension: "txt",
        size: size,
        path: "a.txt",
    })
    .await?;

    Ok(())
}

#[laravel::test]
async fn a_task_holds_a_limited_number_of_files(app: Application) -> laravel::Result<()> {
    let _disk = storage::fake("local")?;
    let user = user().await?;
    let task = create!(Task::factory() { user: &user }).await?;
    for _ in 0..20 {
        stored_media(&task, 1).await?;
    }

    app.patch(format!("/api/v1/task/{}", task.id))
        .acting_as(&user)
        .attach("files[]", Attachment::from_data("notes", "notes.txt"))
        .await
        .assert_unprocessable();

    Ok(())
}

#[laravel::test]
async fn a_user_has_a_storage_limit(app: Application) -> laravel::Result<()> {
    let disk = storage::fake("local")?;
    let user = user().await?;
    let task = create!(Task::factory() { user: &user }).await?;
    stored_media(&task, 100 * 1024 * 1024).await?;

    app.post("/api/v1/task")
        .acting_as(&user)
        .form([("title", "upload"), ("description", "x")])
        .attach("files[]", Attachment::from_data("notes", "notes.txt"))
        .await
        .assert_unprocessable();

    assert_eq!(Task::query().count().await?, 1);
    let stored: Vec<String> = disk.all_files("").try_collect().await?;
    assert!(stored.is_empty());

    Ok(())
}

#[laravel::test]
async fn a_failed_upload_leaves_no_files_behind(app: Application) -> laravel::Result<()> {
    let disk = storage::fake("local")?;
    let user = user().await?;
    // Makes the second file's record fail. Rolled back with the rest of the test.
    db::query!("ALTER TABLE media ADD CONSTRAINT no_second CHECK (original_file_name <> 'second.txt')")
        .statement()
        .await?;

    app.post("/api/v1/task")
        .acting_as(&user)
        .form([("title", "upload"), ("description", "x")])
        .attach("files[]", Attachment::from_data("one", "first.txt"))
        .attach("files[]", Attachment::from_data("two", "second.txt"))
        .await
        .assert_server_error();

    assert_eq!(Task::query().count().await?, 0);
    let stored: Vec<String> = disk.all_files("").try_collect().await?;
    assert!(stored.is_empty());

    Ok(())
}

#[laravel::test]
async fn deleting_a_task_queues_the_removal_of_its_files(app: Application) -> laravel::Result<()> {
    let queue = queue::fake();
    let user = user().await?;
    let task = create!(Task::factory() { user: &user }).await?;

    app.delete(format!("/api/v1/task/{}", task.id))
        .acting_as(&user)
        .await
        .assert_ok();

    queue.assert_pushed_where::<DeleteTaskFiles>(|job| job.task_id == task.id);

    Ok(())
}

#[laravel::test]
async fn tasks_accept_a_bearer_token(app: Application) -> laravel::Result<()> {
    let user = user().await?;
    let token = PersonalAccessToken::issue(user.id).await?;

    app.get("/api/v1/task").token(&token).await.assert_ok();

    Ok(())
}
