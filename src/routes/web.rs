use crenspire_honeypot::ProtectAgainstSpam;
use crenspire_impersonate::ProtectFromImpersonation;
use crenspire_permission::RequirePermission;
use crenspire_twofactor::{
    CHALLENGE_PATH, CONFIRM_PASSWORD_PATH, destroy, require_password, show_qr_code, show_recovery_codes,
    show_secret_key, store_challenge, store_confirm_password, store_confirmation, store_enable,
    store_recovery_codes,
};
use laravel::auth::{Authenticate, RedirectIfAuthenticated, RequireVerifiedEmail};
use laravel::http::middleware::Throttle;
use laravel::prelude::*;

use crate::http::handlers::{admin, auth, dashboard, settings, welcome};
use crate::models::User;
use crate::models::access::*;

/// Lets through users who hold one of the permissions.
fn can(permissions: &[&str]) -> RequirePermission<User> {
    RequirePermission::<User>::new(permissions.to_vec())
}

pub fn routes(route: &mut Router) {
    route.get("/", welcome::show);

    // Pages for guests. The honeypot turns away bots that fill in the forms.
    route.middleware(RedirectIfAuthenticated).group(|route| {
        route.get("/login", auth::show_login);
        route.get("/register", auth::show_register);
        route.get("/forgot-password", auth::show_forgot_password);
        route.get("/reset-password/{token}", auth::show_reset_password);
        route.post("/reset-password", auth::reset_password);

        route.get(CHALLENGE_PATH, auth::show_two_factor_challenge);
        route.post(CHALLENGE_PATH, store_challenge::<User>);

        route.middleware(ProtectAgainstSpam).group(|route| {
            route.post("/login", auth::login);
            route.post("/register", auth::register);
            route
                .post("/forgot-password", auth::send_reset_link)
                .middleware(Throttle::per_minute(6).bucket("password-reset"));
        });
    });

    route.middleware(Authenticate).group(|route| {
        route.post("/logout", auth::logout);
        route.delete("/impersonate", admin::users::leave_impersonation);

        route.get("/verify-email", auth::verification_notice);
        route
            .post("/verify-email", auth::resend_verification)
            .middleware(Throttle::per_minute(6).bucket("verification-resend"));
        route
            .get("/verify-email/{id}/{hash}", auth::verify_email)
            .middleware(Throttle::per_minute(6).bucket("verification-verify"));

        route.get(CONFIRM_PASSWORD_PATH, auth::show_confirm_password);
        route.post(CONFIRM_PASSWORD_PATH, store_confirm_password);

        route.middleware(RequireVerifiedEmail).group(|route| {
            route.get("/dashboard", dashboard::show);

            route.redirect("/settings", "/settings/profile");
            route.get("/settings/profile", settings::profile);
            route.patch("/settings/profile", settings::update_profile);
            route.post("/settings/avatar", settings::update_avatar);
            route.delete("/settings/avatar", settings::destroy_avatar);
            route.get("/settings/appearance", settings::appearance);
            route.get("/settings/api-tokens", settings::api_tokens);
            route.post("/settings/api-tokens", settings::store_api_token);
            route.delete("/settings/api-tokens/{id}", settings::destroy_api_token);

            // Two-factor management, at Fortify's paths, behind a fresh password confirmation.
            route.middleware(require_password).group(|route| {
                route.get("/settings/security", settings::security);
                route.post("/user/two-factor-authentication", store_enable::<User>);
                route.delete("/user/two-factor-authentication", destroy::<User>);
                route.post("/user/confirmed-two-factor-authentication", store_confirmation::<User>);
                route.get("/user/two-factor-qr-code", show_qr_code::<User>);
                route.get("/user/two-factor-secret-key", show_secret_key::<User>);
                route.get("/user/two-factor-recovery-codes", show_recovery_codes::<User>);
                route.post("/user/two-factor-recovery-codes", store_recovery_codes::<User>);
            });

            // Only the account's owner may change its password or delete it, not an
            // administrator who is impersonating them.
            route.middleware(ProtectFromImpersonation::new()).group(|route| {
                route.delete("/settings/profile", settings::destroy_account);
                route.put("/settings/password", settings::update_password);
                route.post("/settings/other-devices", settings::logout_other_devices);
            });

            route.prefix("/admin").middleware(can(&[PERMISSION_ADMIN_ACCESS])).group(|route| {
                route.get("/", admin::dashboard::show);

                route.get("/users", admin::users::index).middleware(can(&[PERMISSION_USERS_VIEW]));
                route.get("/users/create", admin::users::create_form).middleware(can(&[PERMISSION_USERS_CREATE]));
                route.post("/users", admin::users::store).middleware(can(&[PERMISSION_USERS_CREATE]));
                route.get("/users/{user}/edit", admin::users::edit).middleware(can(&[PERMISSION_USERS_UPDATE]));
                route.put("/users/{user}", admin::users::update).middleware(can(&[PERMISSION_USERS_UPDATE]));
                route.delete("/users/{user}", admin::users::destroy).middleware(can(&[PERMISSION_USERS_DELETE]));
                route
                    .post("/users/{user}/impersonate", admin::users::impersonate)
                    .middleware(can(&[PERMISSION_USERS_IMPERSONATE]));

                route.middleware(can(&[PERMISSION_ROLES_MANAGE])).group(|route| {
                    route.get("/roles", admin::roles::index);
                    route.get("/roles/create", admin::roles::create_form);
                    route.post("/roles", admin::roles::store);
                    route.get("/roles/{role}/edit", admin::roles::edit);
                    route.put("/roles/{role}", admin::roles::update);
                    route.delete("/roles/{role}", admin::roles::destroy);

                    route.get("/permissions", admin::permissions::index);
                    route.post("/permissions", admin::permissions::store);
                    route.delete("/permissions/{permission}", admin::permissions::destroy);
                });

                route.get("/activity", admin::activity::index).middleware(can(&[PERMISSION_ACTIVITY_VIEW]));

                route.get("/settings", admin::settings::edit).middleware(can(&[PERMISSION_SETTINGS_MANAGE]));
                route.put("/settings", admin::settings::update).middleware(can(&[PERMISSION_SETTINGS_MANAGE]));

                route.get("/backups", admin::backups::index).middleware(can(&[PERMISSION_BACKUPS_MANAGE]));
                route.post("/backups", admin::backups::store).middleware(can(&[PERMISSION_BACKUPS_MANAGE]));
            });
        });
    });

    route.fallback(async || laravel::abort(404));
}
