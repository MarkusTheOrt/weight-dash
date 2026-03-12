use axum::{Json, extract::State};
use chrono::Utc;
use rand::Rng;

use crate::{AppState, Result, auth::User};

#[derive(serde::Serialize, serde::Deserialize)]
pub struct GenerateApiKeyBody {
    expiry: Option<u32>,
}

pub async fn generate_api_key(
    user: User,
    State(app_state): State<AppState>,
    Json(body): Json<GenerateApiKeyBody>,
) -> Result<Json<String>> {
    let mut buffer = [0u8; 32];
    rand::rng().fill_bytes(&mut buffer);
    let new_key = format!("wdash_ak_{}", hex::encode(buffer));
    let prefix = &new_key[0..17];
    let expiry = body
        .expiry
        .map(|f| Utc::now() + chrono::Duration::days(f as i64));
    let digest = sha256::digest(&new_key);
    let mut db_conn = app_state.db_pool.acquire().await?;
    sqlx::query!(
        "INSERT INTO api_keys (user_id, key_hash, prefix, expires_at) VALUES ($1, $2, $3, $4)",
        user.id,
        digest,
        prefix,
        expiry
    )
    .execute(&mut *db_conn)
    .await?;

    Ok(Json(new_key))
}
