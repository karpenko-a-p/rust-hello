use serde::Serialize;
use serde_json::json;

pub trait ToJsonString {
    fn to_json_string(&self) -> String;
}

impl<T: Serialize> ToJsonString for T {
    fn to_json_string(&self) -> String {
        json!(self).to_string()
    }
}
