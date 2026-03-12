use axum::http::HeaderMap;
use axum::{Json, extract::State};
use base64::Engine;
use chrono::Utc;
use rand::Rng;
use reqwest::StatusCode;
use reqwest::header::SET_COOKIE;
use tower_cookies::Cookie;
use tower_cookies::cookie::time::Duration;
use uuid::Uuid;
use webauthn_rs::prelude::CreationChallengeResponse;
use webauthn_rs::prelude::Passkey;
use webauthn_rs::prelude::PublicKeyCredential;
use webauthn_rs::prelude::RegisterPublicKeyCredential;
use webauthn_rs::prelude::RequestChallengeResponse;

use crate::AppState;
use crate::Result;

#[derive(serde::Deserialize)]
pub struct Body {
    username: String,
}

pub async fn start_register(
    State(app_state): State<AppState>,
    Json(body): Json<Body>,
) -> Result<Json<CreationChallengeResponse>> {
    let mut db_conn = app_state.db_pool.acquire().await?;

    let webauthn = &app_state.webauthn;
    let user_id = Uuid::new_v4();
    let (challenge, reg) = webauthn
        .start_passkey_registration(user_id, &body.username, &body.username, None)
        .unwrap();

    sqlx::query!(
        "INSERT INTO users(id, username) VALUES ($1, $2)",
        user_id,
        &body.username
    )
    .execute(db_conn.as_mut())
    .await?;
    async move {
        let mut registers = app_state.reg_states.lock().await;
        registers.insert(body.username.clone(), reg);
    }
    .await;

    Ok(Json(challenge))
}

#[derive(serde::Deserialize, serde::Serialize)]
pub struct RegisterKeyCredBody {
    username: String,
    credential: RegisterPublicKeyCredential,
}

pub async fn finish_register(
    State(app_state): State<AppState>,
    Json(body): Json<RegisterKeyCredBody>,
) -> Result<StatusCode> {
    let reg_state = async {
        let mut reg_states = app_state.reg_states.lock().await;
        reg_states.remove(&body.username)
    }
    .await;

    println!("reg_state: {reg_state:#?}");

    let Some(reg_state) = reg_state else {
        return Err(crate::Error::NotFound);
    };

    let res = app_state
        .webauthn
        .finish_passkey_registration(&body.credential, &reg_state)?;

    let mut db_conn = app_state.db_pool.acquire().await?;
    let user_uuid = sqlx::query_scalar!("SELECT id FROM users WHERE username = $1", &body.username)
        .fetch_one(&mut *db_conn)
        .await?;

    let cred_id = base64::prelude::BASE64_URL_SAFE.encode(res.cred_id());

    sqlx::query!(
        "INSERT INTO passkeys(user_id, name, credential_id, credential) VALUES ($1, $2, $3, $4)",
        user_uuid,
        body.username,
        cred_id,
        serde_json::to_value(&res).unwrap(),
    )
    .execute(&mut *db_conn)
    .await?;

    Ok(StatusCode::OK)
}

pub async fn start_authentication(
    State(app_state): State<AppState>,
    Json(username): Json<String>,
) -> Result<Json<RequestChallengeResponse>> {
    #[derive(sqlx::FromRow)]
    struct QueryData {
        credential: serde_json::Value,
        user_id: Uuid,
    }

    let mut db_conn = app_state.db_pool.acquire().await?;
    let user_id = sqlx::query_as!(QueryData,
        "SELECT p.credential, p.user_id FROM users u JOIN passkeys p ON p.user_id = u.id WHERE username = $1",
        &username
    )
    .fetch_one(&mut *db_conn)
    .await?;

    let pass_key: Passkey = serde_json::from_value(user_id.credential).unwrap();

    let (challenge, pending) = app_state
        .webauthn
        .start_passkey_authentication(&[pass_key])?;

    async move {
        let mut pending_auths = app_state.pending_auths.lock().await;
        pending_auths.insert(username, (user_id.user_id, pending));
    }
    .await;

    Ok(Json(challenge))
}

#[derive(serde::Serialize, serde::Deserialize)]
pub struct LoginKeyCred {
    username: String,
    credential: PublicKeyCredential,
}

pub async fn finish_authentication(
    State(app_state): State<AppState>,
    Json(auth): Json<LoginKeyCred>,
) -> Result<(StatusCode, HeaderMap)> {
    let pending_auth = async {
        let mut pendings = app_state.pending_auths.lock().await;
        pendings.remove(&auth.username)
    }
    .await;

    let Some((user_id, pending_auth)) = pending_auth else {
        return Err(crate::Error::NotFound);
    };

    let _res = app_state
        .webauthn
        .finish_passkey_authentication(&auth.credential, &pending_auth)?;

    let mut session_token = [0u8; 32];
    rand::rng().fill_bytes(&mut session_token);
    let session_token = hex::encode(session_token);
    let expiry_date = Utc::now() + chrono::Duration::days(30);
    let mut db_conn = app_state.db_pool.acquire().await?;
    sqlx::query!(
        "INSERT INTO sessions(user_id, token, expires_at) VALUES ($1, $2, $3)",
        user_id,
        &session_token,
        expiry_date
    )
    .execute(&mut *db_conn)
    .await?;

    _ = sqlx::query!(
        "UPDATE passkeys SET last_used = now() WHERE user_id = $1",
        user_id
    )
    .execute(&mut *db_conn)
    .await;
    let cookie = Cookie::build(("session", session_token))
        .secure(true)
        .http_only(true)
        .same_site(tower_cookies::cookie::SameSite::Strict)
        .max_age(Duration::days(30))
        .path("/")
        .build();
    let mut headers = HeaderMap::new();
    headers.insert(SET_COOKIE, cookie.to_string().parse().unwrap());
    Ok((StatusCode::OK, headers))
}
