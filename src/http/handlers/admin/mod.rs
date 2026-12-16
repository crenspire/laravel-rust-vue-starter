//! The administration pages. Routes check the permissions; see `routes/web.rs`.

pub mod activity;
pub mod backups;
pub mod dashboard;
pub mod permissions;
pub mod roles;
pub mod settings;
pub mod users;

use crenspire_permission::Role;

/// Every role's name, in order.
pub(crate) async fn role_names() -> laravel::Result<Vec<String>> {
    Ok(Role::query().order_by(Role::name).get().await?.into_iter().map(|role| role.name).collect())
}
