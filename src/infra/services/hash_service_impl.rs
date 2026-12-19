use crate::shared::ports::HashService;
use sha2::{Digest, Sha256};

/// Реализация сервиса для хэширвоания
pub struct HashServiceImpl;

impl HashService for HashServiceImpl {
    fn hash(&self, val: &str) -> String {
        let mut hasher = Sha256::new();
        hasher.update(val.as_bytes());
        hex::encode(hasher.finalize())
    }
}
