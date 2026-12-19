use laravel::prelude::*;

use crate::http::handlers::docs;

/// The API documentation, open to everyone.
pub fn routes(route: &mut Router) {
    route.get("/docs", docs::index);
    route.get("/docs/openapi.yaml", docs::openapi);
    route.get("/docs/postman_collection.json", docs::postman);
}
