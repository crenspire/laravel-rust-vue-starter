use crenspire_activitylog::{LogOptions, LogsActivity};
use crenspire_impersonate::Impersonatable;
use crenspire_permission::HasRoles;
use laravel::auth::{Access, Authenticatable, MustVerifyEmail, RememberToken};
use laravel::hash::PasswordHash;
use laravel::mail::Address;
use laravel::model::{Faker, IntoCreate, create, factory, model};
use laravel::time::Timestamp;

use crate::models::access::{PERMISSION_USERS_IMPERSONATE, ROLE_SUPER_ADMIN};

#[model]
#[derive(Authenticatable, MustVerifyEmail)]
pub struct User {
    pub id: u64,
    pub name: String,
    pub email: String,
    pub email_verified_at: Option<Timestamp>,
    /// The URL of the user's avatar thumbnail, which the media library stores.
    pub avatar: Option<String>,
    #[serde(skip)]
    pub password: PasswordHash,
    #[serde(skip)]
    pub remember_token: Option<RememberToken>,
    pub created_at: Timestamp,
    pub updated_at: Timestamp,
}

/// Password reset and verification emails go to the user's address.
impl From<&User> for Address {
    fn from(user: &User) -> Self {
        Address::new(&user.email).with_name(&user.name)
    }
}

/// Authenticator apps show the account by its email address.
impl crenspire_twofactor::Labeled for User {
    fn two_factor_label(&self) -> String {
        self.email.clone()
    }
}

/// Holders of the users.impersonate permission may impersonate anyone but a super admin.
impl Impersonatable for User {
    async fn find_by_auth_id(id: &u64) -> laravel::Result<Option<Self>> {
        User::find(*id).await
    }

    async fn can_impersonate(&self) -> laravel::Result<Access> {
        Ok(self.has_permission_to(PERMISSION_USERS_IMPERSONATE).await?.into())
    }

    async fn can_be_impersonated_by(&self, _admin: &Self) -> laravel::Result<Access> {
        Ok(if self.has_role(ROLE_SUPER_ADMIN).await? {
            Access::deny("Super admins can't be impersonated.")
        } else {
            Access::allow()
        })
    }
}

/// The activity log records every change to a user.
impl LogsActivity for User {
    fn activity_options() -> LogOptions {
        LogOptions::new()
            .in_log("users")
            .except([User::updated_at])
            .only_dirty()
            .skip_empty()
    }
}

#[factory(User)]
pub struct UserFactory;

impl UserFactory {
    fn definition(fake: &mut Faker) -> impl IntoCreate<User> {
        create!(User {
            name: fake.name(),
            email: fake.unique().email(),
            email_verified_at: laravel::now(),
            password: "password",
        })
    }

    pub fn unverified(self) -> Self {
        self.state(|user, _| user.email_verified_at(None::<Timestamp>))
    }
}
