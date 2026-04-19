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
