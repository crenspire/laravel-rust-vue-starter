use crenspire_settings::SettingsGroup;
use laravel::inertia::{self, Page, props};

use crate::settings::GeneralSettings;

pub async fn show() -> laravel::Result<Page> {
    let general = GeneralSettings::load().await?;

    Ok(inertia::render("welcome", props! { canRegister => general.registration_enabled }))
}
