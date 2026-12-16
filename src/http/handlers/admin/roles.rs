use crenspire_permission::{Permission, Role, create_role, delete_role, role_permissions, sync_role_permissions, with_role};
use laravel::inertia::{self, Page, props};
use laravel::model::update;
use laravel::prelude::*;
use serde::Serialize;

use crate::http::handlers::toast;
use crate::models::User;
use crate::models::access::ROLE_SUPER_ADMIN;

#[derive(Serialize)]
pub struct RoleData {
    id: i64,
    name: String,
    permissions: Vec<String>,
    users_count: u64,
}

impl RoleData {
    async fn of(role: &Role) -> laravel::Result<Self> {
        Ok(Self {
            id: role.id,
            name: role.name.clone(),
            permissions: role_permissions(&role.name).await?,
            users_count: User::query().scope(with_role(role.name.as_str())).count().await?,
        })
    }
}

pub(crate) async fn permission_names() -> laravel::Result<Vec<String>> {
    Ok(Permission::query()
        .order_by(Permission::name)
        .get()
        .await?
        .into_iter()
        .map(|p| p.name)
        .collect())
}

#[laravel::input]
#[validate(authenticated)]
pub struct StoreRole {
    #[validate(required, max_length(255), alpha_dash, unique(Role::name))]
    name: String,
    #[serde(default)]
    #[validate(max_items(200), each(exists(Permission::name)))]
    permissions: Vec<String>,
}

#[laravel::input]
#[validate(authenticated)]
pub struct UpdateRole {
    #[validate(required, max_length(255), alpha_dash, unique(Role::name, ignore = route("role")))]
    name: String,
    #[serde(default)]
    #[validate(max_items(200), each(exists(Permission::name)))]
    permissions: Vec<String>,
}

pub async fn index() -> laravel::Result<Page> {
    let mut roles = Vec::new();
    for role in Role::query().order_by(Role::name).get().await? {
        roles.push(RoleData::of(&role).await?);
    }

    Ok(inertia::render("admin/roles/index", props! { roles }))
}

pub async fn create_form() -> laravel::Result<Page> {
    Ok(inertia::render("admin/roles/form", props! {
        "role" => None::<RoleData>,
        permissions => permission_names().await?,
    }))
}

pub async fn store(Valid(form): Valid<StoreRole>) -> laravel::Result<Redirect> {
    create_role(&form.name).await?;
    sync_role_permissions(&form.name, &form.permissions).await?;
    toast("Role created.")?;

    Ok(Redirect::to("/admin/roles"))
}

pub async fn edit(role: Role) -> laravel::Result<Page> {
    Ok(inertia::render("admin/roles/form", props! {
        "role" => RoleData::of(&role).await?,
        permissions => permission_names().await?,
    }))
}

pub async fn update(mut role: Role, Valid(form): Valid<UpdateRole>) -> laravel::Result<Redirect> {
    // The super admin role keeps its name: the permission package looks it up by name.
    if form.name != role.name && role.name != ROLE_SUPER_ADMIN {
        update!(role { name: &form.name }).await?;
    }
    sync_role_permissions(&role.name, &form.permissions).await?;
    toast("Role updated.")?;

    Ok(Redirect::to("/admin/roles"))
}

pub async fn destroy(role: Role) -> laravel::Result<Redirect> {
    if role.name == ROLE_SUPER_ADMIN {
        return Err(laravel::abort(403));
    }
    delete_role(&role.name).await?;
    toast("Role deleted.")?;

    Ok(Redirect::back())
}
