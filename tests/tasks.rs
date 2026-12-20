use app::models::{ErrorLog, Media, Task, TaskStatus, User};
use laravel::http::client::Attachment;
use laravel::model::create;
use laravel::storage;
use laravel::testing::prelude::*;
use laravel::time::ToSpan;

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

    assert_eq!(Task::query().count().await?, 0);
    disk.assert_missing("task-1").await;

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
    app.get(&link).await.assert_ok().assert_see("a,b");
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
