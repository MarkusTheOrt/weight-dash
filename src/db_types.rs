use chrono::{DateTime, Utc};
use uuid::Uuid;

#[derive(sqlx::FromRow)]
pub struct ApiKey {
    pub id: Uuid,
    pub user_id: Uuid,
    pub prefix: String,
    pub created_at: DateTime<Utc>,
    pub expires_at: Option<DateTime<Utc>>,
    pub last_used: Option<DateTime<Utc>>,
}

#[derive(sqlx::FromRow)]
pub struct Weights {
    pub id: Uuid,
    pub user_id: Uuid,
    pub weight: f32,
    pub created_at: DateTime<Utc>,
    pub image_id: Uuid,
    pub href: String,
    pub total_rows: i64,
}
