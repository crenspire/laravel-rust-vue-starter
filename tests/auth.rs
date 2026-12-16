use app::models::User;
use app::testing;
use laravel::auth::ResetPasswordEmail;
use laravel::mail;
use laravel::testing::prelude::*;
use serde_json::json;

#[laravel::test]
async fn the_welcome_page_renders(app: Application) {
    app.get("/").await.assert_ok().assert_inertia().component("welcome").equals("canRegister", true);
}

#[laravel::test]
async fn the_login_page_renders(app: Application) {
    app.get("/login").await.assert_ok().assert_inertia().component("auth/login").equals("canResetPassword", true);
}

#[laravel::test]
async fn users_can_log_in_and_out(app: Application) -> laravel::Result<()> {
    let user = testing::user().await?;

    let login = app
        .post("/login")
        .form([("email", user.email.as_str()), ("password", "password")])
        .await;
    login.assert_redirect_to("/dashboard").assert_authenticated_as(&user);

    app.get("/dashboard").with_cookies_from(&login).await.assert_ok().assert_inertia().component("dashboard");

    app.post("/logout").with_cookies_from(&login).await.assert_redirect_to("/").assert_guest();

    Ok(())
}

#[laravel::test]
async fn a_wrong_password_is_rejected(app: Application) -> laravel::Result<()> {
    let user = testing::user().await?;

    app.post("/login")
        .form([("email", user.email.as_str()), ("password", "wrong-password")])
        .await
        .assert_invalid(&["email"])
        .assert_guest();

    Ok(())
}

#[laravel::test]
async fn new_users_can_register(app: Application) {
    let response = app
        .post("/register")
        .form([
            ("name", "Taylor"),
            ("email", "Taylor@Example.com"),
            ("password", "password123"),
            ("password_confirmation", "password123"),
        ])
        .await;
    response.assert_redirect_to("/dashboard").assert_authenticated();

    app.assert_database_has("users", json!({ "email": "taylor@example.com" })).await;
    app.get("/dashboard").with_cookies_from(&response).await.assert_redirect_to("/verify-email");
}

#[laravel::test]
async fn registration_can_be_turned_off(app: Application) -> laravel::Result<()> {
    let admin = testing::admin().await?;

    app.put("/admin/settings")
        .acting_as(&admin)
        .form([("site_name", "Acme"), ("registration_enabled", "false")])
        .await
        .assert_redirect();

    app.get("/register").await.assert_not_found();
    app.get("/login").await.assert_inertia().equals("canRegister", false);

    Ok(())
}

#[laravel::test]
async fn users_can_reset_their_password(app: Application) -> laravel::Result<()> {
    let mail = mail::fake();
    let user = testing::user().await?;

    app.post("/forgot-password").form([("email", user.email.as_str())]).await.assert_redirect();

    let emails = mail.queued::<ResetPasswordEmail>();
    let token = emails[0].mailable().token.clone();

    app.post("/reset-password")
        .form([
            ("token", token.as_str()),
            ("email", user.email.as_str()),
            ("password", "new-password"),
            ("password_confirmation", "new-password"),
        ])
        .await
        .assert_redirect_to("/login");

    app.post("/login")
        .form([("email", user.email.as_str()), ("password", "new-password")])
        .await
        .assert_authenticated_as(&user);

    Ok(())
}

#[laravel::test]
async fn unverified_users_are_asked_to_verify(app: Application) -> laravel::Result<()> {
    let user = User::factory().unverified().create().await?;

    app.get("/dashboard").acting_as(&user).await.assert_redirect_to("/verify-email");
    app.get("/verify-email").acting_as(&user).await.assert_ok().assert_inertia().component("auth/verify-email");

    Ok(())
}

#[laravel::test]
async fn shared_props_describe_the_user(app: Application) -> laravel::Result<()> {
    let admin = testing::admin().await?;

    app.get("/dashboard")
        .acting_as(&admin)
        .await
        .assert_ok()
        .assert_inertia()
        .equals("auth.user.email", admin.email.as_str())
        .equals("auth.roles", json!(["super-admin"]))
        .equals("auth.impersonating", false)
        .equals("features.registration", true);

    Ok(())
}
