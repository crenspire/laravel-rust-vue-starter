//! Turns models into the props the frontend's pages expect, as CONTRACT.md describes them.

use std::collections::HashMap;

use crenspire_activitylog::Activity;
use crenspire_permission::{HasRoles, Permission};
use laravel::model::Model;
use laravel::time::Timestamp;
use serde::Serialize;
use serde_json::{Map, Value};

use crate::models::User;
use crate::models::access::ROLE_SUPER_ADMIN;

/// A user as pages receive it.
#[derive(Debug, Clone, Serialize)]
pub struct UserData {
    pub id: u64,
    pub name: String,
    pub email: String,
    pub email_verified_at: Option<Timestamp>,
    pub avatar: Option<String>,
    pub two_factor_enabled: bool,
    pub created_at: Timestamp,
    pub updated_at: Timestamp,
}

impl UserData {
    /// Presents a user without checking two-factor authentication.
    pub fn new(user: &User) -> Self {
        Self {
            id: user.id,
            name: user.name.clone(),
            email: user.email.clone(),
            email_verified_at: user.email_verified_at,
            avatar: user.avatar.clone(),
            two_factor_enabled: false,
            created_at: user.created_at,
            updated_at: user.updated_at,
        }
    }

    /// Presents the logged-in user, with whether they turned on two-factor authentication.
    pub async fn current(user: &User) -> laravel::Result<Self> {
        let mut data = Self::new(user);
        data.two_factor_enabled = crenspire_twofactor::is_enabled(user).await?;

        Ok(data)
    }
}

/// A user with their roles, for the admin pages.
#[derive(Debug, Clone, Serialize)]
pub struct AdminUser {
    #[serde(flatten)]
    pub user: UserData,
    pub roles: Vec<String>,
}

impl AdminUser {
    pub async fn of(user: &User) -> laravel::Result<Self> {
        Ok(Self { user: UserData::new(user), roles: user.role_names().await? })
    }

    pub async fn all(users: &[User]) -> laravel::Result<Vec<Self>> {
        let mut out = Vec::with_capacity(users.len());
        for user in users {
            out.push(Self::of(user).await?);
        }

        Ok(out)
    }
}

/// Who caused an activity.
#[derive(Debug, Clone, Serialize)]
pub struct Causer {
    pub id: u64,
    pub name: String,
}

/// An activity log entry as pages receive it.
#[derive(Debug, Clone, Serialize)]
pub struct ActivityData {
    pub id: i64,
    pub log_name: String,
    pub description: String,
    pub event: Option<String>,
    pub subject_type: Option<String>,
    pub subject_id: Option<String>,
    pub causer: Option<Causer>,
    pub properties: Map<String, Value>,
    pub created_at: Option<Timestamp>,
}

/// Presents activities, loading the users who caused them in one query.
pub async fn activities(activities: Vec<Activity>) -> laravel::Result<Vec<ActivityData>> {
    let user_type = User::META.morph;
    let ids: Vec<u64> = activities
        .iter()
        .filter(|a| a.causer_type.as_deref() == Some(user_type))
        .filter_map(|a| a.causer_id.as_deref()?.parse().ok())
        .collect();

    let mut names = HashMap::new();
    if !ids.is_empty() {
        for user in User::query().filter(User::id.is_in(ids)).get().await? {
            names.insert(user.id.to_string(), user.name);
        }
    }

    Ok(activities
        .into_iter()
        .map(|a| {
            let causer = a.causer_id.as_ref().and_then(|id| {
                names.get(id).map(|name| Causer { id: id.parse().unwrap_or_default(), name: name.clone() })
            });
            ActivityData {
                id: a.id,
                log_name: a.log_name,
                description: a.description,
                event: a.event,
                subject_type: a.subject_type,
                subject_id: a.subject_id,
                causer,
                properties: a.properties,
                created_at: a.created_at,
            }
        })
        .collect())
}

/// The user's roles and every permission they have, directly or through their roles. Holders
/// of the super admin role pass every check, so they get every permission.
pub async fn access(user: &User) -> laravel::Result<(Vec<String>, Vec<String>)> {
    let roles = user.role_names().await?;
    let permissions = if roles.iter().any(|role| role == ROLE_SUPER_ADMIN) {
        Permission::query().order_by(Permission::name).get().await?.into_iter().map(|p| p.name).collect()
    } else {
        user.permission_names().await?
    };

    Ok((roles, permissions))
}
