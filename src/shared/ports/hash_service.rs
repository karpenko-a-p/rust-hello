/// Сервис для хеширования
pub trait HashService: Send + Sync {
    /// Хеширование строки
    fn hash(&self, val: &str) -> String;
}
