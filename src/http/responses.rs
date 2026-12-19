//! The `{ success, message, data, meta }` envelope that handlers respond with.

use laravel::prelude::*;
use serde::Serialize;
use serde_json::{Value, json};

pub fn message(message: &str) -> Json<Value> {
    Json(json!({ "success": true, "message": message }))
}

pub fn data(message: &str, data: impl Serialize) -> Json<Value> {
    Json(json!({ "success": true, "message": message, "data": data }))
}

pub fn paginated(message: &str, data: impl Serialize, meta: impl Serialize) -> Json<Value> {
    Json(json!({ "success": true, "message": message, "data": data, "meta": meta }))
}

pub fn failure(message: &str) -> Json<Value> {
    Json(json!({ "success": false, "message": message }))
}
