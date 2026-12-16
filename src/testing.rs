use crenspire_permission::HasRoles;
use laravel::Application;
use laravel::foundation::ApplicationBuilder;

use crate::models::User;
use crate::models::access::{ROLE_SUPER_ADMIN, ROLE_USER};

/// Create a fresh application for tests, reading `.env.testing` or `.env` with the overrides below.
pub fn create() -> Application {
    configure().create()
}

pub fn configure() -> ApplicationBuilder {
    crate::configure()
        .for_testing(env!("CARGO_MANIFEST_DIR"))
        .with_envs([
            ("APP_ENV", "testing"),
            ("APP_DEBUG", "true"),
            ("BCRYPT_ROUNDS", "4"),
            ("BROADCAST_CONNECTION", "discard"),
            ("CACHE_STORE", "memory"),
            ("DATABASE_URL", "sqlite::memory:"),
            ("FEATURE_STORE", "memory"),
            ("HONEYPOT_SECONDS", "0"),
            ("INERTIA_SSR", "false"),
            ("DEBUGBAR_ENABLED", "false"),
            ("INSIGHT_ENABLED", "false"),
            ("MAIL_MAILER", "log"),
            ("MEDIA_DISK", "public"),
            ("OTEL_SDK_DISABLED", "true"),
            ("QUEUE_CONNECTION", "sync"),
            ("SEARCH_ENGINE", "database"),
            ("SESSION_DRIVER", "memory"),
            ("SMS_SENDER", "log"),
            ("WORKFLOW_STORE", "memory"),
        ])
        .refresh_database()
        .seed_once(crate::seeders::roles)
}

/// Creates a verified user with the user role.
pub async fn user() -> laravel::Result<User> {
    let user = User::factory().create().await?;
    user.assign_role(ROLE_USER).await?;

    Ok(user)
}

/// Creates a verified user with the role, such as the super admin role.
pub async fn admin_with(role: &str) -> laravel::Result<User> {
    let user = User::factory().create().await?;
    user.assign_role(role).await?;

    Ok(user)
}

/// Creates a verified super admin.
pub async fn admin() -> laravel::Result<User> {
    admin_with(ROLE_SUPER_ADMIN).await
}
