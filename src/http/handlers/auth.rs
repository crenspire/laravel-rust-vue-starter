//! Logging in and out, registration, password resets, email verification, and the two-factor
//! pages.

use crenspire_permission::HasRoles;
use crenspire_settings::SettingsGroup;
use laravel::auth::{Auth, EmailVerification, InvalidVerificationLink, MustVerifyEmail, Passwords};
use laravel::hash::Password;
use laravel::inertia::{self, Inertia, Page, props};
use laravel::model::create;
use laravel::prelude::*;
use laravel::rate_limit::{self, Limit};
use laravel::url::InvalidSignature;
use laravel::validation::{ValidRequest, invalid};
use serde_json::json;

use crate::http::handlers::dashboard;
use crate::models::User;
use crate::models::access::ROLE_USER;
use crate::settings::GeneralSettings;

#[laravel::input]
#[validate(anyone)]
pub struct Login {
    #[transform(lowercase)]
    #[validate(required, email)]
    email: String,
    #[validate(required)]
    password: Password,
    #[serde(default)]
    remember: bool,
}

#[laravel::auth::page(login)]
pub async fn show_login() -> laravel::Result<Page> {
    let general = GeneralSettings::load().await?;

    Ok(inertia::render("auth/login", props! {
        canResetPassword => true,
        canRegister => general.registration_enabled,
    }))
}

/// Checks the password, sends users with two-factor authentication to the challenge, and logs
/// everyone else in. Failed attempts are limited to five a minute per email and IP.
pub async fn login(auth: Auth<User>, session: Session, input: ValidRequest<Login>) -> laravel::Result<Response> {
    let (form, request) = input.into_parts();

    let limit = Limit::per_minute(5);
    let key = format!("login:{}|{}", form.email.to_lowercase(), request.ip());
    rate_limit::check(&key, limit).await??;

    let Some(user) = auth.validate(&form.email, &form.password).await? else {
        rate_limit::hit(&key, limit).await?;
        invalid!(email => "These credentials do not match our records.");
    };
    rate_limit::clear(&key).await?;

    if crenspire_twofactor::challenge(&session, &user, form.remember).await? {
        return Ok(crenspire_twofactor::challenge_response(&request));
    }

    auth.login(&user).remember(form.remember).await?;

    Ok(Redirect::intended(dashboard::show, ()).into_response())
}

/// Logs the user out. While impersonating, it logs out only this device.
pub async fn logout(
    impersonation: crenspire_impersonate::Impersonation<User>,
    inertia: Inertia,
) -> laravel::Result<Redirect> {
    impersonation.logout().await?;
    inertia.clear_history();

    Ok(Redirect::to("/"))
}

#[laravel::input]
#[validate(anyone)]
pub struct SignUp {
    #[validate(required, max_length(255))]
    name: String,
    #[transform(lowercase)]
    #[validate(required, email, max_length(255), unique(User::email))]
    email: String,
    #[validate(required, password, confirmed)]
    password: Password,
}

/// Fails with a 404 when an administrator turned registration off.
async fn registration_open() -> laravel::Result<()> {
    if GeneralSettings::load().await?.registration_enabled {
        Ok(())
    } else {
        Err(laravel::abort(404))
    }
}

pub async fn show_register() -> laravel::Result<Page> {
    registration_open().await?;

    Ok(inertia::render("auth/register", props! {}))
}

pub async fn register(
    auth: Auth<User>,
    verification: EmailVerification<User>,
    Valid(form): Valid<SignUp>,
) -> laravel::Result<Redirect> {
    registration_open().await?;

    let user = create!(User {
        name: &form.name,
        email: &form.email,
        password: &form.password,
    })
    .await?;
    user.assign_role(ROLE_USER).await?;

    auth.login(&user).await?;
    verification.send_link(&user).await?;

    Ok(redirect!(dashboard::show))
}

#[laravel::input]
#[validate(anyone)]
pub struct ForgotPassword {
    #[transform(lowercase)]
    #[validate(required, email)]
    email: String,
}

pub async fn show_forgot_password() -> Page {
    inertia::render("auth/forgot-password", props! {})
}

pub async fn send_reset_link(passwords: Passwords<User>, Valid(form): Valid<ForgotPassword>) -> laravel::Result<Redirect> {
    passwords.send_reset_link(&form.email).await?;

    Ok(Redirect::back().with("status", "If that email has an account, we've sent it a reset link."))
}

#[laravel::input]
#[validate(anyone)]
pub struct ResetPassword {
    #[validate(required)]
    token: String,
    #[transform(lowercase)]
    #[validate(required, email)]
    email: String,
    #[validate(required, password, confirmed)]
    password: Password,
}

#[laravel::query]
pub struct ResetLink {
    #[default]
    email: String,
}

#[laravel::auth::page(reset_password)]
pub async fn show_reset_password(Params(token): Params<String>, Query(ResetLink { email }): Query<ResetLink>) -> Page {
    inertia::render("auth/reset-password", props! { "token" => token, "email" => email })
}

pub async fn reset_password(passwords: Passwords<User>, Valid(form): Valid<ResetPassword>) -> laravel::Result<Redirect> {
    passwords.reset(&form.email, &form.token, &form.password).await?;

    Ok(redirect!(show_login).with("status", "Your password has been reset."))
}

#[laravel::auth::page(verification_notice)]
pub async fn verification_notice(user: Authenticated<User>) -> Response {
    if user.has_verified_email() {
        return Redirect::intended(dashboard::show, ()).into_response();
    }

    inertia::render("auth/verify-email", props! { "email" => &user.email }).into_response()
}

pub async fn resend_verification(
    user: Authenticated<User>,
    verification: EmailVerification<User>,
) -> laravel::Result<Redirect> {
    if user.has_verified_email() {
        return Ok(Redirect::intended(dashboard::show, ()));
    }

    verification.send_link(&user).await?;

    Ok(Redirect::back().with("status", "verification-link-sent"))
}

#[laravel::auth::page(verify_email)]
pub async fn verify_email(verification: EmailVerification<User>) -> laravel::Result<Redirect> {
    if let Err(error) = verification.verify().await {
        if error.is::<InvalidSignature>() || error.is::<InvalidVerificationLink>() {
            inertia::flash(
                "toast",
                json!({
                    "type": "error",
                    "message": "That verification link has expired or is invalid. Please request a new one.",
                }),
            )?;

            return Ok(redirect!(verification_notice));
        }

        return Err(error);
    }

    inertia::flash("toast", json!({ "type": "success", "message": "Your email is verified." }))?;

    Ok(Redirect::intended(dashboard::show, ()))
}

/// The two-factor challenge, for a login that is waiting for a code.
pub async fn show_two_factor_challenge(session: Session) -> Response {
    if !crenspire_twofactor::has_pending_challenge(&session) {
        return redirect!(show_login).into_response();
    }

    inertia::render("auth/two-factor-challenge", props! {}).into_response()
}

/// Asks for the password before a sensitive page, such as the security settings.
pub async fn show_confirm_password() -> Page {
    inertia::render("auth/confirm-password", props! {})
}
