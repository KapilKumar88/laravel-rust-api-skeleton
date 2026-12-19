use app::models::User;
use laravel::model::create;
use laravel::testing::prelude::*;
use laravel::time::ToSpan;

async fn log_in(app: &Application, email: &str, password: &str) -> String {
    let response = app
        .post("/api/v1/login")
        .json(json!({ "email": email, "password": password }))
        .await;
    response.assert_ok();

    response.json()["data"]["token"].as_str().expect("a token").to_owned()
}

#[laravel::test]
async fn a_user_registers_logs_in_reads_their_profile_and_logs_out(app: Application) {
    app.post("/api/v1/register")
        .json(json!({ "name": "taylor", "email": "Taylor@laravel.com", "password": "secret123" }))
        .await
        .assert_created()
        .assert_json(json!({ "success": true, "data": { "email": "taylor@laravel.com" } }));

    let token = log_in(&app, "taylor@laravel.com", "secret123").await;

    app.get("/api/v1/user")
        .token(&token)
        .await
        .assert_ok()
        .assert_json(json!({ "data": { "name": "taylor" } }));

    app.get("/api/v1/logout").token(&token).await.assert_ok();
    app.get("/api/v1/user").token(&token).await.assert_unauthorized();
}

#[laravel::test]
async fn registration_is_validated(app: Application) {
    app.post("/api/v1/register")
        .json(json!({ "name": "has a space", "email": "nope", "password": "short" }))
        .await
        .assert_unprocessable();
}

#[laravel::test]
async fn wrong_credentials_are_rejected_and_throttled(app: Application) -> laravel::Result<()> {
    let user = create!(User::factory() { password: "password" }).await?;

    for _ in 0..5 {
        app.post("/api/v1/login")
            .json(json!({ "email": &user.email, "password": "wrong-password" }))
            .await
            .assert_unauthorized();
    }

    app.post("/api/v1/login")
        .json(json!({ "email": &user.email, "password": "password" }))
        .await
        .assert_too_many_requests();

    Ok(())
}

#[laravel::test]
async fn tokens_expire_after_thirty_days(app: Application) -> laravel::Result<()> {
    let user = create!(User::factory() { password: "password" }).await?;
    let token = log_in(&app, &user.email, "password").await;

    app.travel(31.days());
    app.get("/api/v1/user").token(&token).await.assert_unauthorized();

    Ok(())
}

#[laravel::test]
async fn guests_are_rejected_with_json(app: Application) {
    app.get("/api/v1/user").await.assert_unauthorized();
}
