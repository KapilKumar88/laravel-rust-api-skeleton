//! Serves the files in `docs/api`, built into the binary.

use laravel::prelude::*;
use laravel::view::Html;

pub async fn index() -> Html {
    Html::raw(include_str!("../../../docs/api/index.html"))
}

pub async fn openapi() -> Response {
    include_str!("../../../docs/api/openapi.yaml").with_header("content-type", "application/yaml; charset=utf-8")
}

pub async fn postman() -> Response {
    include_str!("../../../docs/api/postman_collection.json").with_header("content-type", "application/json")
}
