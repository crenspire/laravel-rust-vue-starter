use app::testing;
use laravel::testing::prelude::*;
use serde_json::json;

#[laravel::test]
async fn users_can_update_their_profile(app: Application) -> laravel::Result<()> {
    let user = testing::user().await?;

    app.get("/settings/profile").acting_as(&user).await.assert_ok().assert_inertia().component("settings/profile");
    app.patch("/settings/profile")
        .acting_as(&user)
        .form([("name", "New Name"), ("email", user.email.as_str())])
        .await
        .assert_redirect();

    app.assert_database_has("users", json!({ "id": user.id, "name": "New Name" })).await;

    Ok(())
}

#[laravel::test]
async fn changing_the_email_asks_for_verification_again(app: Application) -> laravel::Result<()> {
    let user = testing::user().await?;

    app.patch("/settings/profile")
        .acting_as(&user)
        .form([("name", user.name.as_str()), ("email", "new@example.com")])
        .await
        .assert_redirect();

    app.assert_database_has("users", json!({ "id": user.id, "email": "new@example.com", "email_verified_at": null }))
        .await;

    Ok(())
}

#[laravel::test]
async fn users_can_change_their_password(app: Application) -> laravel::Result<()> {
    let user = testing::user().await?;

    app.put("/settings/password")
        .acting_as(&user)
        .form([("current_password", "wrong"), ("password", "new-password"), ("password_confirmation", "new-password")])
        .await
        .assert_invalid(&["current_password"]);

    app.put("/settings/password")
        .acting_as(&user)
        .form([("current_password", "password"), ("password", "new-password"), ("password_confirmation", "new-password")])
        .await
        .assert_redirect();

    Ok(())
}

#[laravel::test]
async fn the_security_page_needs_the_password(app: Application) -> laravel::Result<()> {
    let user = testing::user().await?;

    app.get("/settings/security").acting_as(&user).await.assert_redirect_to("/user/confirm-password");

    Ok(())
}

#[laravel::test]
async fn users_can_delete_their_account(app: Application) -> laravel::Result<()> {
    let user = testing::user().await?;

    app.delete("/settings/profile").acting_as(&user).json(json!({ "password": "wrong" })).await.assert_invalid(&["password"]);
    app.delete("/settings/profile").acting_as(&user).form([("password", "password")]).await.assert_redirect_to("/");

    app.assert_database_missing("users", json!({ "id": user.id })).await;

    Ok(())
}

#[laravel::test]
async fn api_tokens_are_created_and_listed(app: Application) -> laravel::Result<()> {
    let user = testing::user().await?;

    app.get("/settings/api-tokens").acting_as(&user).await.assert_ok().assert_inertia().component("settings/api-tokens");

    app.post("/settings/api-tokens")
        .acting_as(&user)
        .form([("name", "CI"), ("abilities[]", "read")])
        .await
        .assert_redirect();
    app.assert_database_has("personal_access_tokens", json!({ "name": "CI" })).await;

    app.get("/settings/api-tokens").acting_as(&user).await.assert_inertia().equals("tokens.0.name", "CI");
    app.get("/api/user").await.assert_unauthorized();

    Ok(())
}
