use app::models::User;
use laravel::testing::prelude::*;

#[laravel::test]
async fn home_renders_login_for_guests(app: Application) {
    app.get("/").await.assert_ok().assert_see("auth/Login");
}

#[laravel::test]
async fn home_renders_welcome_for_authenticated_users(app: Application) -> laravel::Result<()> {
    let user = User::factory().create().await?;

    app.get("/").acting_as(&user).await.assert_ok().assert_see("Welcome");

    Ok(())
}
