use laravel::http::Method;
use laravel::prelude::*;

use crate::http::handlers::tasks;

/// Task routes, under `/api/v1`, for authenticated users.
pub fn routes(route: &mut Router) {
    route.get("/task", tasks::index);
    route.post("/task", tasks::store);
    route.get("/task/{id}", tasks::show);
    route.on(&[Method::PUT, Method::PATCH], "/task/{id}", tasks::update);
    route.delete("/task/{id}", tasks::destroy);
}
