use crenspire_activitylog::{ActivityLogServiceProvider, RecordCauser};
use crenspire_apitoken::{ApiTokenServiceProvider, TokenGuard};
use crenspire_backup::BackupServiceProvider;
use crenspire_debugbar::{DebugbarServiceProvider, RecordUser};
use crenspire_honeypot::{HoneypotServiceProvider, ShareWithInertia};
use crenspire_impersonate::ImpersonateServiceProvider;
use crenspire_insight::{InsightConfig, InsightServiceProvider};
use crenspire_medialibrary::{Collection, Conversion, MediaConfig, MediaLibraryServiceProvider, ModelMedia};
use crenspire_permission::{PermissionConfig, PermissionServiceProvider};
use crenspire_settings::SettingsServiceProvider;
use crenspire_sitemap::{SitemapServiceProvider, Urls};
use crenspire_twofactor::{TwoFactorConfig, TwoFactorServiceProvider};
use laravel::foundation::ApplicationBuilder;
use laravel::{Application, inertia, model};

use crate::http::middleware::{HandleInertiaRequests, InsightAccess, mark_insight_access};
use crate::models::User;
use crate::models::access::ROLE_SUPER_ADMIN;
use crate::routes;
use crate::settings::GeneralSettings;

laravel::db::migrations!(fn migrations = "database/migrations");

pub fn configure() -> ApplicationBuilder {
    Application::configure()
        .with_migrations(migrations())
        .with_schema(laravel::db::schema!("database/schema"))
        .with_auth(|auth, _| {
            auth.session::<model::Users<User>>();
        })
        .with_providers(|providers| {
            providers.add(PermissionServiceProvider);
            providers.add(TwoFactorServiceProvider::<User>::new());
            providers.add(ImpersonateServiceProvider::<User>::new());
            providers.add(ActivityLogServiceProvider::new().track::<User>());
            providers.add(MediaLibraryServiceProvider);
            providers.add(SettingsServiceProvider::new().group::<GeneralSettings>());
            providers.add(ApiTokenServiceProvider);
            providers.add(HoneypotServiceProvider);
            // Insight's gate is synchronous, so a middleware checks the insight.view permission
            // first and marks the request.
            providers.add(
                InsightServiceProvider::new()
                    .allow(|request: &laravel::http::Request| request.extension::<InsightAccess>().is_some()),
            );
            providers.add(BackupServiceProvider::new());
            // The debug toolbar at the bottom of each page, on while APP_DEBUG is true outside
            // production.
            providers.add(DebugbarServiceProvider::new());
            providers.add(SitemapServiceProvider::new().source(Urls::new(["/", "/login", "/register"])));
        })
        .with_config(|config, _| {
            // The debugbar's toolbar reads its data from /_debugbar.
            config
                .section_mut::<InsightConfig>()
                .ignore_paths
                .push("/_debugbar/*".to_owned());

            config.section_mut::<PermissionConfig>().super_admin_role = Some(ROLE_SUPER_ADMIN.to_owned());

            // The starter kit registers the two-factor routes itself, with Inertia pages.
            let two_factor = config.section_mut::<TwoFactorConfig>();
            two_factor.routes = false;
            two_factor.home = "/dashboard".to_owned();

            config.section_mut::<MediaConfig>().define::<User>(
                ModelMedia::new()
                    .collection(
                        Collection::new("avatar")
                            .single_file()
                            .accepts_mime_types(["image/jpeg", "image/png", "image/gif", "image/webp"])
                            .max_file_size(2 * 1024 * 1024),
                    )
                    .conversion(Conversion::new("thumb").crop(256, 256).non_queued()),
            );
        })
        .with_services(|app| {
            app.instance(TokenGuard::<User>::new());
        })
        .with_routing(|routing, _| {
            routing
                .web(routes::web::routes)
                .api(routes::api::routes)
                .channels(routes::channels::routes)
                .health("/up");
        })
        .with_middleware(|middleware, _| {
            middleware.web(|web| {
                web.append(inertia::middleware(HandleInertiaRequests))
                    .append(ShareWithInertia)
                    .append(RecordCauser::<User>::new())
                    .append(mark_insight_access)
                    .append(RecordUser::<User>::new());
            });
        })
}

pub fn create() -> Application {
    configure().create()
}
