use crenspire_permission::{HasRoles, create_permission, create_role, sync_role_permissions};
use laravel::db::seeder;
use laravel::model::create;

use crate::models::User;
use crate::models::access::{PERMISSION_BACKUPS_MANAGE, PERMISSIONS, ROLE_ADMIN, ROLE_SUPER_ADMIN, ROLE_USER};

#[seeder(default, without_events)]
pub async fn database() -> laravel::Result<()> {
    roles().await?;

    let admin = create!(User::factory() {
        name: "Admin",
        email: "admin@example.com",
    })
    .await?;
    admin.assign_role(ROLE_SUPER_ADMIN).await?;

    let user = create!(User::factory() {
        name: "Test User",
        email: "test@example.com",
    })
    .await?;
    user.assign_role(ROLE_USER).await?;

    Ok(())
}

/// Creates the starter kit's permissions and roles. It's safe to run again, such as in
/// production with `laravel db:seed roles`.
#[seeder(without_events)]
pub async fn roles() -> laravel::Result<()> {
    for name in PERMISSIONS {
        create_permission(name).await?;
    }
    for role in [ROLE_SUPER_ADMIN, ROLE_ADMIN, ROLE_USER] {
        create_role(role).await?;
    }

    let admin: Vec<&str> = PERMISSIONS.into_iter().filter(|name| *name != PERMISSION_BACKUPS_MANAGE).collect();
    sync_role_permissions(ROLE_ADMIN, admin).await
}
