use crenspire_activitylog::Activity;
use crenspire_permission::{Permission, Role};
use laravel::inertia::{self, Page, props};
use serde_json::json;

use crate::models::User;
use crate::present::{self, AdminUser};

pub async fn show() -> laravel::Result<Page> {
    let counts = json!({
        "users": User::query().count().await?,
        "roles": Role::query().count().await?,
        "permissions": Permission::query().count().await?,
        "activities": Activity::query().count().await?,
    });

    let newest = User::query().order_by(User::id.desc()).limit(5).get().await?;
    let recent = Activity::query().latest().limit(8).get().await?;

    Ok(inertia::render("admin/dashboard", props! {
        counts,
        recentUsers => AdminUser::all(&newest).await?,
        recentActivity => present::activities(recent).await?,
    }))
}
