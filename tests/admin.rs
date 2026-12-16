use app::models::User;
use app::models::access::{ROLE_ADMIN, ROLE_USER};
use app::testing;
use crenspire_permission::role_permissions;
use laravel::model::create;
use laravel::testing::prelude::*;
use serde_json::json;

#[laravel::test]
async fn guests_and_users_cant_enter_the_admin_area(app: Application) -> laravel::Result<()> {
    let user = testing::user().await?;

    app.get("/admin").await.assert_redirect_to("/login");
    app.get("/admin").acting_as(&user).await.assert_forbidden();
    app.get("/admin/users").acting_as(&user).await.assert_forbidden();

    Ok(())
}

#[laravel::test]
async fn admins_see_the_dashboard(app: Application) -> laravel::Result<()> {
    let admin = testing::admin().await?;

    app.get("/admin")
        .acting_as(&admin)
        .await
        .assert_ok()
        .assert_inertia()
        .component("admin/dashboard")
        .equals("counts.users", 1);

    Ok(())
}

#[laravel::test]
async fn the_admin_role_cant_manage_backups(app: Application) -> laravel::Result<()> {
    let admin = testing::admin_with(ROLE_ADMIN).await?;

    app.get("/admin/users").acting_as(&admin).await.assert_ok();
    app.get("/admin/backups").acting_as(&admin).await.assert_forbidden();

    Ok(())
}

#[laravel::test]
async fn admins_list_and_search_users(app: Application) -> laravel::Result<()> {
    let admin = testing::admin().await?;
    let grace = create!(User::factory() { name: "Grace Hopper" }).await?;
    crenspire_permission::HasRoles::assign_role(&grace, ROLE_USER).await?;

    app.get("/admin/users?search=grace")
        .acting_as(&admin)
        .await
        .assert_ok()
        .assert_inertia()
        .component("admin/users/index")
        .equals("users.total", 1)
        .equals("users.data.0.name", "Grace Hopper")
        .equals("users.data.0.roles", json!([ROLE_USER]));

    Ok(())
}

#[laravel::test]
async fn admins_create_update_and_delete_users(app: Application) -> laravel::Result<()> {
    let admin = testing::admin().await?;

    app.post("/admin/users")
        .acting_as(&admin)
        .form([
            ("name", "Ada"),
            ("email", "ada@example.com"),
            ("password", "password123"),
            ("password_confirmation", "password123"),
            ("roles[]", ROLE_ADMIN),
            ("verified", "true"),
        ])
        .await
        .assert_redirect_to("/admin/users");

    let ada = User::query().filter(User::email.eq("ada@example.com")).first().await?.expect("Ada was created");

    app.put(&format!("/admin/users/{}", ada.id))
        .acting_as(&admin)
        .form([("name", "Ada Lovelace"), ("email", "ada@example.com"), ("roles[]", ROLE_USER), ("verified", "true")])
        .await
        .assert_redirect_to("/admin/users");
    app.assert_database_has("users", json!({ "id": ada.id, "name": "Ada Lovelace" })).await;

    app.delete(&format!("/admin/users/{}", ada.id)).acting_as(&admin).await.assert_redirect();
    app.assert_database_missing("users", json!({ "id": ada.id })).await;

    Ok(())
}

#[laravel::test]
async fn admins_cant_delete_themselves(app: Application) -> laravel::Result<()> {
    let admin = testing::admin().await?;

    app.delete(&format!("/admin/users/{}", admin.id)).acting_as(&admin).await.assert_forbidden();

    Ok(())
}

#[laravel::test]
async fn admins_manage_roles_and_permissions(app: Application) -> laravel::Result<()> {
    let admin = testing::admin().await?;

    app.post("/admin/permissions").acting_as(&admin).form([("name", "posts.publish")]).await.assert_redirect();
    app.post("/admin/roles")
        .acting_as(&admin)
        .form([("name", "editor"), ("permissions[]", "posts.publish")])
        .await
        .assert_redirect_to("/admin/roles");

    assert_eq!(role_permissions("editor").await?, vec!["posts.publish".to_owned()]);

    app.get("/admin/roles").acting_as(&admin).await.assert_ok().assert_inertia().component("admin/roles/index");
    app.get("/admin/permissions").acting_as(&admin).await.assert_ok().assert_inertia().component("admin/permissions/index");

    Ok(())
}

#[laravel::test]
async fn the_activity_log_records_user_changes(app: Application) -> laravel::Result<()> {
    let admin = testing::admin().await?;

    app.patch("/settings/profile")
        .acting_as(&admin)
        .form([("name", "Renamed"), ("email", admin.email.as_str())])
        .await
        .assert_redirect();

    app.get("/admin/activity")
        .acting_as(&admin)
        .await
        .assert_ok()
        .assert_inertia()
        .component("admin/activity/index")
        .equals("activities.data.0.event", "updated")
        .equals("activities.data.0.causer.name", "Renamed");

    Ok(())
}

#[laravel::test]
async fn admins_can_impersonate_and_leave(app: Application) -> laravel::Result<()> {
    let admin = testing::admin().await?;
    let user = testing::user().await?;

    let login = app
        .post("/login")
        .form([("email", admin.email.as_str()), ("password", "password")])
        .await;
    login.assert_authenticated_as(&admin);

    let taken = app.post(&format!("/admin/users/{}/impersonate", user.id)).with_cookies_from(&login).await;
    taken.assert_redirect_to("/dashboard").assert_authenticated_as(&user);

    app.get("/dashboard").with_cookies_from(&taken).await.assert_inertia().equals("auth.impersonating", true);

    app.delete("/impersonate")
        .with_cookies_from(&taken)
        .await
        .assert_redirect_to("/admin/users")
        .assert_authenticated_as(&admin);

    Ok(())
}

#[laravel::test]
async fn admin_settings_are_saved(app: Application) -> laravel::Result<()> {
    let admin = testing::admin().await?;

    app.put("/admin/settings")
        .acting_as(&admin)
        .form([("site_name", "Acme"), ("registration_enabled", "true"), ("announcement", "Maintenance tonight")])
        .await
        .assert_redirect();

    app.get("/admin/settings")
        .acting_as(&admin)
        .await
        .assert_inertia()
        .equals("settings.site_name", "Acme")
        .equals("settings.announcement", "Maintenance tonight");
    app.get("/dashboard")
        .acting_as(&admin)
        .await
        .assert_inertia()
        .equals("name", "Acme")
        .equals("features.announcement", "Maintenance tonight");

    Ok(())
}
