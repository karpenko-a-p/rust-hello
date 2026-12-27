use chrono::{DateTime, Utc};
use serde::{Deserialize, Serialize};
use uuid::Uuid;

/// Рефреш токен
#[derive(Deserialize, Serialize, Debug, Clone)]
pub struct RefreshToken {
    pub id: i64,
    pub user_id: i64,
    pub family_id: Uuid,
    pub hash: String,
    pub revoked_at: Option<DateTime<Utc>>,
    pub expires_at: DateTime<Utc>,
    pub created_at: DateTime<Utc>,
}

impl RefreshToken {
    /// Проеврка истек ли срок жизни токена
    pub fn is_expired(&self) -> bool {
        self.expires_at < Utc::now()
    }

    /// Проверка что токен был отозван
    pub fn is_revoked(&self) -> bool {
        self.revoked_at.is_some()
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use chrono::Duration;

    #[test]
    fn is_expired_test() {
        let mut rt = RefreshToken {
            id: 0,
            user_id: 0,
            family_id: Uuid::new_v4(),
            hash: "".to_string(),
            revoked_at: None,
            expires_at: Utc::now(),
            created_at: Utc::now(),
        };

        assert!(rt.is_expired());

        rt.expires_at = Utc::now() + Duration::seconds(1);

        assert!(!rt.is_expired());
    }

    #[test]
    fn is_revoked_test() {
        let mut rt = RefreshToken {
            id: 0,
            user_id: 0,
            family_id: Uuid::new_v4(),
            hash: "".to_string(),
            revoked_at: None,
            expires_at: Utc::now(),
            created_at: Utc::now(),
        };

        assert!(!rt.is_revoked());

        rt.revoked_at = Some(Utc::now());

        assert!(rt.is_revoked());
    }
}
