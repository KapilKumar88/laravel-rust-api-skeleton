use laravel::testing::prelude::*;

#[laravel::test]
async fn the_api_documentation_is_public(app: Application) {
    app.get("/docs")
        .await
        .assert_ok()
        .assert_see_html("data-url=\"/docs/openapi.yaml\"");

    app.get("/docs/openapi.yaml")
        .await
        .assert_ok()
        .assert_see("openapi: 3.0.3");

    app.get("/docs/postman_collection.json")
        .await
        .assert_ok()
        .assert_json(json!({ "info": { "name": "Task API" } }));
}
