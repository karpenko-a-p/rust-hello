use serde::Serialize;

#[derive(Serialize)]
pub struct ErrorDto<T> {
    message: String,
    payload: Option<T>,
}

impl<T> ErrorDto<T> {
    pub fn new(message: String, payload: Option<T>) -> Self {
        ErrorDto { message, payload }
    }
}

impl ErrorDto<()> {
    pub fn from_message(message: String) -> Self {
        ErrorDto::new(message, None)
    }
}
