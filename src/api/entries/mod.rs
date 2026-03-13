use axum::extract::{Path, State};
use reqwest::StatusCode;
use uuid::Uuid;

use crate::{AppState, Result, auth::User};

pub async fn delete_entry(
    user: User,
    State(app_state): State<AppState>,
    Path(entry_id): Path<Uuid>,
) -> Result<StatusCode> {
    let mut db_conn = app_state.db_pool.acquire().await?;

    let res = sqlx::query!(
        "DELETE FROM weights WHERE id = $1 AND user_id = $2",
        entry_id,
        user.id
    )
    .execute(&mut *db_conn)
    .await?;

    if res.rows_affected() == 0 {
        Ok(StatusCode::NOT_FOUND)
    } else {
        Ok(StatusCode::NO_CONTENT)
    }
}
