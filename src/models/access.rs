//! The permissions and roles the starter kit checks. Add your own here, then give them to roles
//! on the admin roles page (or in the seeder).

pub const PERMISSION_ADMIN_ACCESS: &str = "admin.access";
pub const PERMISSION_USERS_VIEW: &str = "users.view";
pub const PERMISSION_USERS_CREATE: &str = "users.create";
pub const PERMISSION_USERS_UPDATE: &str = "users.update";
pub const PERMISSION_USERS_DELETE: &str = "users.delete";
pub const PERMISSION_USERS_IMPERSONATE: &str = "users.impersonate";
pub const PERMISSION_ROLES_MANAGE: &str = "roles.manage";
pub const PERMISSION_ACTIVITY_VIEW: &str = "activity.view";
pub const PERMISSION_SETTINGS_MANAGE: &str = "settings.manage";
pub const PERMISSION_BACKUPS_MANAGE: &str = "backups.manage";
pub const PERMISSION_INSIGHT_VIEW: &str = "insight.view";

/// Every permission above, in the order the admin pages show them.
pub const PERMISSIONS: [&str; 11] = [
    PERMISSION_ADMIN_ACCESS,
    PERMISSION_USERS_VIEW,
    PERMISSION_USERS_CREATE,
    PERMISSION_USERS_UPDATE,
    PERMISSION_USERS_DELETE,
    PERMISSION_USERS_IMPERSONATE,
    PERMISSION_ROLES_MANAGE,
    PERMISSION_ACTIVITY_VIEW,
    PERMISSION_SETTINGS_MANAGE,
    PERMISSION_BACKUPS_MANAGE,
    PERMISSION_INSIGHT_VIEW,
];

/// Holders of this role pass every permission check.
pub const ROLE_SUPER_ADMIN: &str = "super-admin";
pub const ROLE_ADMIN: &str = "admin";
pub const ROLE_USER: &str = "user";

/// The abilities a user may give an API token.
pub const TOKEN_ABILITIES: [&str; 2] = ["read", "write"];
