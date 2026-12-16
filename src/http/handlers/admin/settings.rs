use crenspire_settings::SettingsGroup;
use laravel::inertia::{self, Page, props};
use laravel::prelude::*;
use serde_json::json;

use crate::http::handlers::toast;
use crate::settings::GeneralSettings;

#[laravel::input]
#[validate(authenticated)]
pub struct UpdateSettings {
    #[validate(required, max_length(255))]
    site_name: String,
    #[serde(default)]
    registration_enabled: bool,
    #[validate(max_length(500))]
    announcement: Option<String>,
}

pub async fn edit() -> laravel::Result<Page> {
    let general = GeneralSettings::load().await?;
    let announcement = (!general.announcement.is_empty()).then_some(general.announcement.clone());

    Ok(inertia::render("admin/settings", props! {
        settings => json!({
            "site_name": general.site_name,
            "registration_enabled": general.registration_enabled,
            "announcement": announcement,
        }),
    }))
}

pub async fn update(Valid(form): Valid<UpdateSettings>) -> laravel::Result<Redirect> {
    let general = GeneralSettings {
        site_name: form.site_name,
        registration_enabled: form.registration_enabled,
        announcement: form.announcement.unwrap_or_default(),
    };
    general.save().await?;
    toast("Settings saved.")?;

    Ok(Redirect::back())
}
