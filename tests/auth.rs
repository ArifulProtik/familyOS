use app::models::User;
use laravel::auth::ResetPasswordEmail;
use laravel::mail;
use laravel::testing::prelude::*;

#[laravel::test]
async fn auth_pages_render_for_guests(app: Application) {
    app.get("/login").await.assert_ok();
    app.get("/register").await.assert_ok();
    app.get("/forgot-password").await.assert_ok();
    app.get("/reset-password/sample-token?email=test%40example.com")
        .await
        .assert_ok();
}

#[laravel::test]
async fn users_can_register_and_logout(app: Application) -> laravel::Result<()> {
    let register = app
        .post("/register")
        .form([
            ("name", "Aria Chen"),
            ("email", "aria@example.com"),
            ("password", "secret-password-123"),
            ("password_confirmation", "secret-password-123"),
        ])
        .await;

    register.assert_redirect().assert_authenticated();

    app.post("/logout")
        .with_cookies_from(&register)
        .await
        .assert_redirect()
        .assert_guest();

    Ok(())
}

#[laravel::test]
async fn users_can_sign_in_with_valid_credentials(app: Application) -> laravel::Result<()> {
    let user = User::factory().create().await?;

    app.post("/login")
        .form([("email", user.email.as_str()), ("password", "password")])
        .await
        .assert_redirect()
        .assert_authenticated_as(&user);

    Ok(())
}

#[laravel::test]
async fn users_cannot_sign_in_with_invalid_password(app: Application) -> laravel::Result<()> {
    let user = User::factory().create().await?;

    app.post("/login")
        .form([("email", user.email.as_str()), ("password", "wrong-password")])
        .await
        .assert_redirect()
        .assert_guest();

    Ok(())
}

#[laravel::test]
async fn users_can_request_and_reset_their_password(app: Application) -> laravel::Result<()> {
    let mail = mail::fake();
    let user = User::factory().create().await?;

    app.post("/forgot-password")
        .form([("email", user.email.as_str())])
        .await
        .assert_redirect();

    let emails = mail.queued::<ResetPasswordEmail>();
    assert_eq!(emails.len(), 1);
    let token = &emails[0].mailable().token;

    app.post("/reset-password")
        .form([
            ("token", token.as_str()),
            ("email", user.email.as_str()),
            ("password", "new-strong-password-456"),
            ("password_confirmation", "new-strong-password-456"),
        ])
        .await
        .assert_redirect();

    app.post("/login")
        .form([("email", user.email.as_str()), ("password", "new-strong-password-456")])
        .await
        .assert_redirect()
        .assert_authenticated_as(&user);

    Ok(())
}
