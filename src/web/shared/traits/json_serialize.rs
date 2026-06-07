use serde::Serialize;
use serde_json::json;

pub trait JsonSerialize {
    fn serialize(&self) -> String;
}

impl<T: Serialize> JsonSerialize for T {
    fn serialize(&self) -> String {
        json!(self).to_string()
    }
}
