use app::models::{PersonalAccessToken, User};
use laravel::auth::ResetPasswordEmail;
use laravel::mail::{self, MailFake};
use laravel::{db, hash};
use laravel::model::create;
use laravel::task;
use laravel::testing::prelude::*;
use laravel::time::ToSpan;

async fn request_link(app: &Application, email: &str) {
    app.get(format!("/api/v1/forgot-password?email={email}"))
        .await
        .assert_ok()
        .assert_json(json!({ "success": true }));
}

/// The link is sent in the background, so give it time to finish.
async fn sent_links(mail: &MailFake, expected: usize) -> Vec<String> {
    for _ in 0..100 {
        if mail.sent::<ResetPasswordEmail>().len() >= expected {
            break;
        }
        task::sleep(20.milliseconds()).await;
    }
    task::sleep(100.milliseconds()).await;

    let emails = mail.sent::<ResetPasswordEmail>();
    assert_eq!(emails.len(), expected);

    emails.iter().map(|email| email.mailable().token.clone()).collect()
}

fn new_password(token: &str, email: &str) -> serde_json::Value {
    json!({
        "token": token,
        "email": email,
        "password": "new-password",
        "password_confirmation": "new-password",
    })
}

#[laravel::test]
async fn a_user_resets_their_password_and_loses_their_tokens(app: Application) -> laravel::Result<()> {
    let mail = mail::fake();
    let user = create!(User::factory() { email: "taylor@laravel.com" }).await?;
    let api_token = PersonalAccessToken::issue(user.id).await?;

    request_link(&app, "Taylor@laravel.com").await;
    let token = sent_links(&mail, 1).await.remove(0);
    assert_eq!(
        mail.sent::<ResetPasswordEmail>()[0].mailable().url,
        format!("http://localhost:3000/reset-password/{token}?email=taylor%40laravel.com"),
    );

    app.post("/api/v1/reset-password")
        .json(new_password(&token, &user.email))
        .await
        .assert_ok();

    app.get("/api/v1/user").token(&api_token).await.assert_unauthorized();
    app.post("/api/v1/login")
        .json(json!({ "email": &user.email, "password": "new-password" }))
        .await
        .assert_ok();
    app.post("/api/v1/reset-password")
        .json(new_password(&token, &user.email))
        .await
        .assert_unprocessable();

    Ok(())
}

#[laravel::test]
async fn unknown_emails_look_like_known_ones(app: Application) {
    let mail = mail::fake();

    request_link(&app, "nobody@laravel.com").await;
    sent_links(&mail, 0).await;

    app.post("/api/v1/reset-password")
        .json(new_password("wrong", "nobody@laravel.com"))
        .await
        .assert_unprocessable()
        .assert_json(json!({ "errors": { "email": ["This password reset token is invalid."] } }));
}

#[laravel::test]
async fn an_account_gets_one_link_a_minute(app: Application) -> laravel::Result<()> {
    let mail = mail::fake();
    let user = User::factory().create().await?;

    request_link(&app, &user.email).await;
    sent_links(&mail, 1).await;
    request_link(&app, &user.email).await;
    sent_links(&mail, 1).await;

    app.travel(61.seconds());
    request_link(&app, &user.email).await;
    sent_links(&mail, 2).await;

    Ok(())
}

#[laravel::test]
async fn reset_links_expire_after_an_hour(app: Application) -> laravel::Result<()> {
    let mail = mail::fake();
    let user = User::factory().create().await?;

    request_link(&app, &user.email).await;
    let token = sent_links(&mail, 1).await.remove(0);
    app.travel(61.minutes());

    app.post("/api/v1/reset-password")
        .json(new_password(&token, &user.email))
        .await
        .assert_unprocessable();

    Ok(())
}

#[laravel::test]
async fn the_requests_are_validated(app: Application) {
    app.get("/api/v1/forgot-password").await.assert_unprocessable();
    app.post("/api/v1/reset-password")
        .json(json!({
            "token": "token",
            "email": "taylor@laravel.com",
            "password": "new-password",
            "password_confirmation": "different",
        }))
        .await
        .assert_unprocessable();
}

#[laravel::test]
async fn reset_submissions_are_throttled(app: Application) {
    for _ in 0..5 {
        app.post("/api/v1/reset-password")
            .json(json!({}))
            .await
            .assert_unprocessable();
    }

    app.post("/api/v1/reset-password")
        .json(json!({}))
        .await
        .assert_too_many_requests();
}

#[laravel::test]
async fn a_reset_that_cannot_revoke_tokens_keeps_the_old_password(app: Application) -> laravel::Result<()> {
    let mail = mail::fake();
    let user = create!(User::factory() { password: "password" }).await?;
    request_link(&app, &user.email).await;
    let token = sent_links(&mail, 1).await.remove(0);
    // Rolled back with the rest of the test.
    db::query!("ALTER TABLE personal_access_tokens RENAME TO unavailable_tokens")
        .statement()
        .await?;

    app.post("/api/v1/reset-password")
        .json(new_password(&token, &user.email))
        .await
        .assert_server_error();

    let saved = User::find_or_fail(user.id).await?.password;
    assert!(hash::check("password", &saved).await);

    Ok(())
}
