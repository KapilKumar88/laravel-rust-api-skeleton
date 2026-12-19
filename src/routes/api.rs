use laravel::auth::Authenticate;
use laravel::http::middleware::Throttle;
use laravel::prelude::*;
use serde_json::json;

use crate::http::guards::ApiTokens;
use crate::http::handlers::{profile, registrations, tokens};
use crate::routes::{password, tasks};

pub fn routes(route: &mut Router) {
    route.get("/version", async || Json(json!({ "laravel": laravel::VERSION })));

    route.prefix("/v1").group(|route| {
        route.middleware(Throttle::per_minute(60)).group(|route| {
            route.post("/register", registrations::store);
            route.post("/login", tokens::store);
            password::routes(route);
        });

        // Throttle after authenticating, so the limit counts by user rather than IP...
        route
            .middleware(Authenticate::via::<ApiTokens>())
            .middleware(Throttle::per_minute(60))
            .group(|route| {
                route.get("/user", profile::show);
                route.get("/logout", tokens::destroy);
                tasks::routes(route);
            });
    });
}
