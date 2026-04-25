use axum::Json;
use serde::Serialize;
use serde_json::json;

pub trait ToRes {
    fn to_res(&self) -> Json<serde_json::Value>;
}

impl<T: Serialize> ToRes for T {
    fn to_res(&self) -> Json<serde_json::Value> {
        Json(json!(self))
    }
}
