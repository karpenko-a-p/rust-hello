use axum::Json;
use serde::Serialize;
use serde_json::json;

pub trait ToJsonRes {
    fn to_json_res(&self) -> Json<serde_json::Value>;
}

impl<T: Serialize> ToJsonRes for T {
    fn to_json_res(&self) -> Json<serde_json::Value> {
        Json(json!(self))
    }
}
