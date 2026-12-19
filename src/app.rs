use laravel::foundation::ApplicationBuilder;
use laravel::{Application, model};

use crate::http::middleware::{force_json, log_errors};
use crate::models::User;
use crate::routes;

laravel::db::migrations!(fn migrations = "database/migrations");

pub fn configure() -> ApplicationBuilder {
    Application::configure()
        .with_migrations(migrations())
        .with_schema(laravel::db::schema!("database/schema"))
        .with_auth(|auth, _| {
            auth.session::<model::Users<User>>();
        })
        .with_routing(|routing, _| {
            routing
                .api(routes::api::routes)
                .routes(routes::docs::routes)
                .channels(routes::channels::routes)
                .health("/up");
        })
        .with_middleware(|middleware, _| {
            middleware.api(|api| {
                api.append(force_json).append(log_errors);
            });
        })
}

pub fn create() -> Application {
    configure().create()
}
