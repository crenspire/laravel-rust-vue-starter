//! The logged-in user's settings pages.

use crenspire_medialibrary::media;
use crenspire_permission::HasRoles;
use laravel::auth::{Auth, EmailVerification};
use laravel::hash::Password;
use laravel::http::UploadedFile;
use laravel::inertia::{self, Page, props};
use laravel::model::update;
use laravel::prelude::*;
use serde::Serialize;

use crate::http::handlers::toast;
use crate::models::User;
use crate::models::access::TOKEN_ABILITIES;

pub async fn profile() -> Page {
    inertia::render("settings/profile", props! { mustVerifyEmail => true })
}

#[laravel::input]
#[validate(authenticated)]
pub struct UpdateProfile {
    #[validate(required, max_length(255))]
    name: String,
    #[transform(lowercase)]
    #[validate(required, email, max_length(255), unique(User::email, ignore = user))]
    email: String,
}

pub async fn update_profile(
    Authenticated(mut user): Authenticated<User>,
    verification: EmailVerification<User>,
    Valid(form): Valid<UpdateProfile>,
) -> laravel::Result<Redirect> {
    if form.email == user.email {
        update!(user { name: &form.name }).await?;
    } else {
        update!(user { name: &form.name, email: &form.email, email_verified_at: None }).await?;
        verification.send_link(&user).await?;
    }

    toast("Profile updated.")?;

    Ok(Redirect::back())
}

#[laravel::input]
#[validate(authenticated)]
pub struct ConfirmPassword {
    #[validate(required, current_password)]
    password: Password,
}

/// Deletes the account and everything the packages keep for it.
pub async fn destroy_account(
    Authenticated(user): Authenticated<User>,
    impersonation: crenspire_impersonate::Impersonation<User>,
    inertia: laravel::inertia::Inertia,
    Valid(_form): Valid<ConfirmPassword>,
) -> laravel::Result<Redirect> {
    media(&user).forget().await?;
    user.forget_roles_and_permissions().await?;
    crenspire_apitoken::revoke_all(&user).await?;
    impersonation.logout().await?;
    user.delete().await?;
    inertia.clear_history();

    Ok(Redirect::to("/"))
}

#[laravel::input]
#[validate(authenticated)]
pub struct UploadAvatar {
    #[validate(required, image, max_kilobytes(2048))]
    avatar: UploadedFile,
}

/// Stores the picture in the avatar collection, which keeps one file, and saves its
/// thumbnail's URL on the user so lists of users need no extra queries.
pub async fn update_avatar(
    Authenticated(mut user): Authenticated<User>,
    Valid(form): Valid<UploadAvatar>,
) -> laravel::Result<Redirect> {
    let file = media(&user).add(form.avatar).to_collection("avatar").save().await?;
    let url = file.conversion_url("thumb").await?;
    update!(user { avatar: Some(url) }).await?;

    toast("Avatar updated.")?;

    Ok(Redirect::back())
}

pub async fn destroy_avatar(Authenticated(mut user): Authenticated<User>) -> laravel::Result<Redirect> {
    media(&user).clear("avatar").await?;
    update!(user { avatar: None::<String> }).await?;

    Ok(Redirect::back())
}

pub async fn security(user: Authenticated<User>) -> laravel::Result<Page> {
    let enabled = crenspire_twofactor::is_enabled(&*user).await?;

    Ok(inertia::render("settings/security", props! {
        canManageTwoFactor => true,
        twoFactorEnabled => enabled,
        requiresConfirmation => true,
    }))
}

#[laravel::input]
#[validate(authenticated)]
pub struct UpdatePassword {
    #[validate(required, current_password)]
    current_password: Password,
    #[validate(required, password, confirmed)]
    password: Password,
}

pub async fn update_password(auth: Auth<User>, Valid(form): Valid<UpdatePassword>) -> laravel::Result<Redirect> {
    auth.update_password(&form.password).await?;
    toast("Password updated.")?;

    Ok(Redirect::back())
}

/// Stores the password again, which logs out every other session and "remember me" cookie.
pub async fn logout_other_devices(auth: Auth<User>, Valid(form): Valid<ConfirmPassword>) -> laravel::Result<Redirect> {
    auth.update_password(&form.password).await?;
    toast("You're logged out on your other devices.")?;

    Ok(Redirect::back())
}

pub async fn appearance() -> Page {
    inertia::render("settings/appearance", props! {})
}

#[derive(Serialize)]
struct ApiTokenData {
    id: i64,
    name: String,
    abilities: Vec<String>,
    last_used_at: Option<laravel::time::Timestamp>,
    expires_at: Option<laravel::time::Timestamp>,
    created_at: Option<laravel::time::Timestamp>,
}

pub async fn api_tokens(user: Authenticated<User>) -> laravel::Result<Page> {
    let tokens: Vec<ApiTokenData> = crenspire_apitoken::tokens(&*user)
        .await?
        .into_iter()
        .map(|t| ApiTokenData {
            id: t.id,
            name: t.name,
            abilities: t.abilities,
            last_used_at: t.last_used_at,
            expires_at: t.expires_at,
            created_at: t.created_at,
        })
        .collect();

    Ok(inertia::render("settings/api-tokens", props! { tokens, abilities => TOKEN_ABILITIES }))
}

#[laravel::input]
#[validate(authenticated)]
pub struct CreateToken {
    #[validate(required, max_length(255))]
    name: String,
    #[validate(required, each(one_of("read", "write")))]
    abilities: Vec<String>,
}

/// Creates a token and flashes its plain text, which the page shows once.
pub async fn store_api_token(user: Authenticated<User>, Valid(form): Valid<CreateToken>) -> laravel::Result<Redirect> {
    let token = crenspire_apitoken::create(&*user, form.name).abilities(form.abilities).await?;
    inertia::flash("token", token.plain_text)?;

    Ok(Redirect::back())
}

pub async fn destroy_api_token(user: Authenticated<User>, Params(id): Params<i64>) -> laravel::Result<Redirect> {
    if !crenspire_apitoken::revoke(&*user, id).await? {
        return Err(laravel::abort(404));
    }
    toast("Token deleted.")?;

    Ok(Redirect::back())
}
