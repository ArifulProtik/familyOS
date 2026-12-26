use laravel::auth::Auth;
use laravel::inertia::{self, Page, props};

use crate::models::User;

#[laravel::auth::page(home)]
pub async fn show(auth: Auth<User>) -> laravel::Result<Page> {
    if auth.check().await? {
        return Ok(inertia::render(
            "Welcome",
            props! { laravelVersion => laravel::VERSION },
        ));
    }

    Ok(inertia::render("auth/Login", props! {}))
}
