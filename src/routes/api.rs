use crenspire_apitoken::{CheckAbilities, TokenGuard};
use laravel::auth::Authenticate;
use laravel::prelude::*;
use serde_json::json;

use crate::models::User;
use crate::present::UserData;

/// Serves /api. Send an API token from the settings page in the Authorization: Bearer header.
pub fn routes(route: &mut Router) {
    route.get("/version", async || Json(json!({ "laravel": laravel::VERSION })));

    route.middleware(Authenticate::via::<TokenGuard<User>>()).group(|route| {
        route.get("/user", user).middleware(CheckAbilities::new(["read"]));
    });
}

async fn user(Authenticated(user): Authenticated<User>) -> Json<UserData> {
    Json(UserData::new(&user))
}
