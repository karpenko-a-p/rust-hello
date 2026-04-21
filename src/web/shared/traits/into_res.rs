use axum::Json;
use serde::Serialize;
use serde_json::json;

pub trait IntoRes {
    fn into_res(&self) -> Json<serde_json::Value>;
}

impl<T: Serialize> IntoRes for T {
    fn into_res(&self) -> Json<serde_json::Value> {
        Json(json!(self))
    }
}
