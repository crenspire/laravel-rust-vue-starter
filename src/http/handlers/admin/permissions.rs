use std::collections::HashMap;

use crenspire_permission::{Permission, Role, create_permission, delete_permission, role_permissions};
use laravel::inertia::{self, Page, props};
use laravel::prelude::*;
use serde::Serialize;

use crate::http::handlers::toast;

#[derive(Serialize)]
struct PermissionData {
    id: i64,
    name: String,
    roles: Vec<String>,
}

#[laravel::input]
#[validate(authenticated)]
pub struct StorePermission {
    #[validate(required, max_length(255), regex(r"\A[a-z0-9_.*-]+\z"), unique(Permission::name))]
    name: String,
}

pub async fn index() -> laravel::Result<Page> {
    let mut holders: HashMap<String, Vec<String>> = HashMap::new();
    for role in Role::query().order_by(Role::name).get().await? {
        for name in role_permissions(&role.name).await? {
            holders.entry(name).or_default().push(role.name.clone());
        }
    }

    let permissions: Vec<PermissionData> = Permission::query()
        .order_by(Permission::name)
        .get()
        .await?
        .into_iter()
        .map(|p| PermissionData { id: p.id, roles: holders.remove(&p.name).unwrap_or_default(), name: p.name })
        .collect();

    Ok(inertia::render("admin/permissions/index", props! { permissions }))
}

pub async fn store(Valid(form): Valid<StorePermission>) -> laravel::Result<Redirect> {
    create_permission(&form.name).await?;
    toast("Permission added.")?;

    Ok(Redirect::back())
}

pub async fn destroy(permission: Permission) -> laravel::Result<Redirect> {
    delete_permission(&permission.name).await?;
    toast("Permission deleted.")?;

    Ok(Redirect::back())
}
