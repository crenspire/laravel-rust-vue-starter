pub mod admin;
pub mod auth;
pub mod dashboard;
pub mod settings;
pub mod welcome;

use serde_json::json;

/// Flashes a toast that the page shows once.
pub(crate) fn toast(message: &str) -> laravel::Result<()> {
    laravel::inertia::flash("toast", json!({ "type": "success", "message": message }))
}
