use app::models::User;
use laravel::db;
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

#[laravel::test]
async fn a_successful_login_clears_the_failed_attempts(app: Application) -> laravel::Result<()> {
    let user = create!(User::factory() { password: "password" }).await?;
    let attempt = async |password: &str| {
        app.post("/api/v1/login")
            .json(json!({ "email": &user.email, "password": password }))
            .await
    };

    for _ in 0..4 {
        attempt("wrong-password").await.assert_unauthorized();
    }
    attempt("password").await.assert_ok();
    for _ in 0..5 {
        attempt("wrong-password").await.assert_unauthorized();
    }

    Ok(())
}

#[laravel::test]
async fn bad_tokens_are_throttled(app: Application) {
    for _ in 0..60 {
        app.get("/api/v1/user").token("wrong").await.assert_unauthorized();
    }

    app.get("/api/v1/user").token("wrong").await.assert_too_many_requests();
}

#[laravel::test]
async fn losing_a_registration_race_is_a_validation_error(app: Application) -> laravel::Result<()> {
    // Stands in for a concurrent insert that lands after the `unique` rule has passed.
    // Both statements are rolled back with the rest of the test.
    db::query!(
        "CREATE FUNCTION email_taken() RETURNS trigger LANGUAGE plpgsql
         AS $$ BEGIN RAISE unique_violation; END $$"
    )
    .statement()
    .await?;
    db::query!("CREATE TRIGGER email_taken BEFORE INSERT ON users FOR EACH ROW EXECUTE FUNCTION email_taken()")
        .statement()
        .await?;

    app.post("/api/v1/register")
        .json(json!({ "name": "taylor", "email": "taylor@laravel.com", "password": "secret123" }))
        .await
        .assert_unprocessable()
        .assert_json(json!({ "errors": { "email": ["The email has already been taken."] } }));

    Ok(())
}
