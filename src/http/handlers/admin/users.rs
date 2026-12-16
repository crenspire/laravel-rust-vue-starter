use crenspire_medialibrary::media;
use crenspire_permission::{HasRoles, Role, with_role};
use laravel::hash::Password;
use laravel::inertia::{self, Page, props};
use laravel::model::{create, update};
use laravel::pagination::Paginator;
use laravel::prelude::*;
use serde_json::json;

use crate::http::handlers::admin::role_names;
use crate::http::handlers::toast;
use crate::models::User;
use crate::models::access::ROLE_SUPER_ADMIN;
use crate::present::AdminUser;

#[laravel::query]
pub struct Filters {
    #[validate(max_length(100))]
    search: Option<String>,
    #[validate(max_length(100))]
    role: Option<String>,
}

pub async fn index(Query(filters): Query<Filters>) -> laravel::Result<Page> {
    let search = filters.search.clone().filter(|s| !s.trim().is_empty());
    let role = filters.role.clone().filter(|s| !s.is_empty());

    let mut query = User::query().filter(
        search
            .as_deref()
            .map(|term| User::name.contains(term) | User::email.contains(term)),
    );
    if let Some(role) = &role {
        query = query.scope(with_role(role.as_str()));
    }

    let page = query.order_by(User::name).paginate(15).await?;
    let rows = AdminUser::all(page.items()).await?;
    let users = Paginator::new(rows, page.total(), page.per_page(), page.current_page());

    Ok(inertia::render("admin/users/index", props! {
        users,
        roles => role_names().await?,
        filters => json!({ "search": search, "role": role }),
    }))
}

#[laravel::input]
#[validate(authenticated)]
pub struct StoreUser {
    #[validate(required, max_length(255))]
    name: String,
    #[transform(lowercase)]
    #[validate(required, email, max_length(255), unique(User::email))]
    email: String,
    #[validate(required, password, confirmed)]
    password: Password,
    #[serde(default)]
    #[validate(max_items(50), each(exists(Role::name)))]
    roles: Vec<String>,
    #[serde(default)]
    verified: bool,
}

#[laravel::input]
#[validate(authenticated)]
pub struct UpdateUser {
    #[validate(required, max_length(255))]
    name: String,
    #[transform(lowercase)]
    #[validate(required, email, max_length(255), unique(User::email, ignore = route("user")))]
    email: String,
    #[validate(password, confirmed)]
    password: Option<Password>,
    #[serde(default)]
    #[validate(max_items(50), each(exists(Role::name)))]
    roles: Vec<String>,
    #[serde(default)]
    verified: bool,
}

pub async fn create_form() -> laravel::Result<Page> {
    Ok(inertia::render("admin/users/form", props! {
        "user" => None::<AdminUser>,
        roles => role_names().await?,
    }))
}

pub async fn store(Valid(form): Valid<StoreUser>) -> laravel::Result<Redirect> {
    let verified = form.verified.then(|| laravel::now().timestamp());
    let user = create!(User {
        name: &form.name,
        email: &form.email,
        password: &form.password,
        email_verified_at: verified,
    })
    .await?;
    user.sync_roles(&form.roles).await?;

    toast("User created.")?;

    Ok(Redirect::to("/admin/users"))
}

pub async fn edit(user: User) -> laravel::Result<Page> {
    Ok(inertia::render("admin/users/form", props! {
        "user" => AdminUser::of(&user).await?,
        roles => role_names().await?,
    }))
}

pub async fn update(
    current: Authenticated<User>,
    mut user: User,
    Valid(form): Valid<UpdateUser>,
) -> laravel::Result<Redirect> {
    let verified_at = match (form.verified, user.email_verified_at) {
        (true, Some(at)) => Some(at),
        (true, None) => Some(laravel::now().timestamp()),
        (false, _) => None,
    };
    update!(user { name: &form.name, email: &form.email, email_verified_at: verified_at }).await?;
    if let Some(password) = &form.password {
        update!(user { password: password }).await?;
    }

    // Nobody may take the super admin role away from themselves, or they could lock everyone out.
    let mut roles = form.roles.clone();
    if user.id == current.id
        && !roles.iter().any(|role| role == ROLE_SUPER_ADMIN)
        && user.has_role(ROLE_SUPER_ADMIN).await?
    {
        roles.push(ROLE_SUPER_ADMIN.to_owned());
    }
    user.sync_roles(&roles).await?;

    toast("User updated.")?;

    Ok(Redirect::to("/admin/users"))
}

pub async fn destroy(current: Authenticated<User>, user: User) -> laravel::Result<Redirect> {
    if user.id == current.id {
        return Err(laravel::abort(403));
    }

    media(&user).forget().await?;
    user.forget_roles_and_permissions().await?;
    crenspire_apitoken::revoke_all(&user).await?;
    user.delete().await?;

    toast("User deleted.")?;

    Ok(Redirect::back())
}

/// Logs in as the user. `Impersonatable` on `User` checks who may: holders of the
/// users.impersonate permission, and never for a super admin.
pub async fn impersonate(impersonation: crenspire_impersonate::Impersonation<User>, user: User) -> laravel::Result<Redirect> {
    impersonation.take(&user).await?;

    Ok(Redirect::to("/dashboard"))
}

/// Logs the administrator back in.
pub async fn leave_impersonation(impersonation: crenspire_impersonate::Impersonation<User>) -> laravel::Result<Redirect> {
    impersonation.leave().await?;

    Ok(Redirect::to("/admin/users"))
}
