use laravel::http::{Next, middleware};
use laravel::model::create;
use laravel::prelude::*;
use serde_json::json;

use crate::models::ErrorLog;

/// Records server errors and answers with a reference ID in place of the details.
#[middleware]
pub async fn log_errors(request: Request, next: Next) -> Response {
    let function = format!("{} {}", request.method(), request.path());
    let response = next.run(request).await;

    if !response.status().is_server_error() {
        return response;
    }

    let Some(message) = response.error().map(ToString::to_string) else {
        return response;
    };

    let error_id = laravel::str::uuid7().to_string();
    let logged = create!(ErrorLog {
        error_id: &error_id,
        class: "api",
        function: &function,
        message: &message,
    })
    .await;

    if let Err(failure) = logged {
        tracing::error!(%error_id, %function, %message, %failure, "Could not record the error");
    }

    response.with_body(Json(json!({
        "success": false,
        "message": "Internal server error.",
        "error_id": error_id,
    })))
}
