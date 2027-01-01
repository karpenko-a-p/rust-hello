/// Сервис для хеширования
#[cfg_attr(test, mockall::automock)]
pub trait HashService: Send + Sync {
    /// Хеширование строки
    fn hash(&self, val: &str) -> String;
}
