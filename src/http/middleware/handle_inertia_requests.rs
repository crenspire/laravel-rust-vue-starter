use crenspire_settings::SettingsGroup;
use laravel::inertia::{self, Props, props};
use laravel::prelude::*;
use serde_json::json;

use crate::models::User;
use crate::present::{self, UserData};
use crate::settings::GeneralSettings;

pub struct HandleInertiaRequests;

impl inertia::Middleware for HandleInertiaRequests {
    /// The props every page receives. See CONTRACT.md.
    async fn share(&self, request: &Request) -> laravel::Result<Props> {
        let general = GeneralSettings::load().await?;

        let user: Option<User> = request.user().await?;
        let (data, roles, permissions) = match &user {
            Some(user) => {
                let (roles, permissions) = present::access(user).await?;
                (Some(UserData::current(user).await?), roles, permissions)
            }
            None => (None, Vec::new(), Vec::new()),
        };

        let announcement = (!general.announcement.is_empty()).then_some(general.announcement.clone());

        Ok(props! {
            name => general.site_name.clone(),
            auth => json!({
                "user": data,
                "roles": roles,
                "permissions": permissions,
                "impersonating": crenspire_impersonate::is_impersonating(),
            }),
            features => json!({
                "registration": general.registration_enabled,
                "announcement": announcement,
            }),
            status => request.session().ok().and_then(|session| session.get::<String>("status")),
        })
    }

    fn error_page(&self) -> Option<&str> {
        Some("Error")
    }

    fn configure(&self, config: inertia::Config) -> inertia::Config {
        config.encrypt_history(true)
    }
}
