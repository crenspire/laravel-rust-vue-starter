//! The application's settings groups, which the settings package stores in the database so
//! administrators can change them without a deploy.

use crenspire_settings::SettingsGroup;
use serde::{Deserialize, Serialize};

/// The settings on the admin settings page.
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct GeneralSettings {
    pub site_name: String,
    pub registration_enabled: bool,
    pub announcement: String,
}

impl Default for GeneralSettings {
    fn default() -> Self {
        Self { site_name: "Laravel".into(), registration_enabled: true, announcement: String::new() }
    }
}

impl SettingsGroup for GeneralSettings {
    fn group() -> &'static str {
        "general"
    }
}
