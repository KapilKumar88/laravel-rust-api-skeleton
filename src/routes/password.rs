use laravel::http::middleware::Throttle;
use laravel::prelude::*;

use crate::http::handlers::{password_reset_links, password_resets};

/// Password reset routes, under `/api/v1`, open to guests.
pub fn routes(route: &mut Router) {
    route.get("/forgot-password", password_reset_links::store);
    route
        .post("/reset-password", password_resets::store)
        .middleware(Throttle::per_minute(5).bucket("password-reset"));
}
