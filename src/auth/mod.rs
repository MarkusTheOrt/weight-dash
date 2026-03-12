use axum::extract::FromRequestParts;
use axum_extra::headers::{Cookie, HeaderMapExt};
use uuid::Uuid;

use crate::AppState;

#[derive(sqlx::FromRow)]
pub struct User {
    pub id: Uuid,
    pub username: String,
}

impl FromRequestParts<AppState> for User {
    type Rejection = crate::Error;

    async fn from_request_parts(
        parts: &mut axum::http::request::Parts,
        state: &AppState,
    ) -> Result<Self, Self::Rejection> {
        let Some(cookies) = parts.headers.typed_get::<Cookie>() else {
            return Err(crate::Error::Unauthorized);
        };

        let Some(cookie) = cookies.get("session") else {
            return Err(crate::Error::Unauthorized);
        };

        let mut db_conn = state.db_pool.acquire().await?;

        let user = sqlx::query_as!(
            User,
            "SELECT u.id, u.username FROM sessions s JOIN users u ON u.id = s.user_id WHERE expires_at > now() AND token = $1",
            cookie
        )
        .fetch_one(&mut *db_conn).await?;
        Ok(user)
    }
}

impl FromRequestParts<AppState> for Option<User> {
    type Rejection = crate::Error;

    async fn from_request_parts(
        parts: &mut axum::http::request::Parts,
        state: &AppState,
    ) -> Result<Self, Self::Rejection> {
        Ok(User::from_request_parts(parts, state).await.ok())
    }
}
