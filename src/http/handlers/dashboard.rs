use crenspire_activitylog::Activity;
use laravel::inertia::{self, Page, props};
use laravel::prelude::*;
use serde_json::json;

use crate::models::User;
use crate::present;

#[laravel::auth::page(home)]
pub async fn show(user: Authenticated<User>) -> laravel::Result<Page> {
    let count = Activity::query().caused_by(&*user).count().await?;
    let recent = Activity::query().caused_by(&*user).latest().limit(8).get().await?;
    let tokens = crenspire_apitoken::tokens(&*user).await?;
    let two_factor = crenspire_twofactor::is_enabled(&*user).await?;

    Ok(inertia::render("dashboard", props! {
        stats => json!({
            "activities": count,
            "tokens": tokens.len(),
            "twoFactor": two_factor,
        }),
        recentActivity => present::activities(recent).await?,
    }))
}
