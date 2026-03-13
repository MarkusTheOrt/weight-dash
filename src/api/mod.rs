use axum::{
    Json,
    extract::{Path, State},
};
use chrono::Utc;
use rand::Rng;
use reqwest::StatusCode;
use uuid::Uuid;

use crate::{AppState, Result, auth::User};

pub mod entries;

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

pub async fn delete_api_key(
    user: User,
    State(app_state): State<AppState>,
    Path(id): Path<Uuid>,
) -> Result<StatusCode> {
    let mut db_conn = app_state.db_pool.acquire().await?;

    let rows = sqlx::query!(
        "DELETE FROM api_keys WHERE id = $1 AND user_id = $2",
        id,
        user.id
    )
    .execute(&mut *db_conn)
    .await?;

    if rows.rows_affected() == 0 {
        Ok(StatusCode::NOT_FOUND)
    } else {
        Ok(StatusCode::NO_CONTENT)
    }
}
