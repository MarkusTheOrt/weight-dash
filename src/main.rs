use std::{collections::HashMap, sync::Arc, time::Duration};

use aws_sign_v4::AwsSign;
use axum::{
    extract::{DefaultBodyLimit, Multipart, Path, State},
    http::{HeaderMap, HeaderValue, StatusCode},
    response::{Html, Redirect},
    routing::{delete, get, post},
};
use chrono::Utc;
use reqwest::{Url, header::AUTHORIZATION};
use sqlx::{Connection, PgPool};
use tokio::sync::Mutex;
use tower_http::services::ServeDir;
use uuid::Uuid;
use webauthn_rs::{
    Webauthn, WebauthnBuilder,
    prelude::{PasskeyAuthentication, PasskeyRegistration},
};

use crate::{auth::User, db_types::Weights, error::Result};
use crate::{error::Error, html::widgets::header::Navigation};
use crate::{frontend::pages, html::HtmlBuilder};

mod api;
mod auth;
mod db_types;
mod error;
mod frontend;
mod html;
mod passkey;

#[derive(Clone)]
pub struct AppState {
    pub db_pool: PgPool,
    pub webauthn: Webauthn,
    pub reg_states: Arc<Mutex<HashMap<String, PasskeyRegistration>>>,
    pub pending_auths: Arc<Mutex<HashMap<String, (Uuid, PasskeyAuthentication)>>>,
}
#[cfg(debug_assertions)]
const RP_ID: &str = "localhost";
#[cfg(debug_assertions)]
const RP_ORIGIN: &str = "http://localhost:8123";
#[cfg(not(debug_assertions))]
const RP_ID: &str = "wdash.ort.dev";
#[cfg(not(debug_assertions))]
const RP_ORIGIN: &str = "https://wdash.ort.dev";

#[tokio::main]
async fn main() -> Result {
    _ = dotenvy::dotenv();

    let db_pool = PgPool::connect(&std::env::var("DATABASE_URL").unwrap()).await?;

    let rp_origin: Url = RP_ORIGIN.parse().unwrap();
    sqlx::migrate!().run(&db_pool).await?;
    let webauthn = WebauthnBuilder::new(RP_ID, &rp_origin)
        .unwrap()
        .build()
        .unwrap();

    let router = axum::Router::new()
        .route("/new", post(new_entry))
        .layer(DefaultBodyLimit::max(50 * 1024 * 1024))
        .route("/", get(home))
        .route("/register/{token}", get(frontend::pages::register))
        .route("/settings", get(pages::settings))
        .route("/image/{image_id}", get(image_handler))
        .route("/passkey/start_register/", post(passkey::start_register))
        .route("/passkey/finish_register/", post(passkey::finish_register))
        .route("/keys", post(api::generate_api_key))
        .route("/keys/{key_id}", delete(api::delete_api_key))
        .route("/entries/{entry_id}", delete(api::entries::delete_entry))
        .route("/login", get(frontend::pages::login))
        .route(
            "/passkey/start_authentication/",
            post(passkey::start_authentication),
        )
        .route(
            "/passkey/finish_authentication/",
            post(passkey::finish_authentication),
        )
        .nest_service("/assets/", ServeDir::new("assets/"))
        .fallback(not_found)
        .with_state(AppState {
            db_pool,
            webauthn,
            reg_states: Arc::new(Mutex::new(HashMap::new())),
            pending_auths: Arc::new(Mutex::new(HashMap::new())),
        })
        .into_make_service();
    let tcp_listener = tokio::net::TcpListener::bind("127.0.0.1:8123").await?;

    axum::serve(tcp_listener, router)
        .with_graceful_shutdown(async {
            tokio::signal::ctrl_c().await.unwrap();
        })
        .await?;
    Ok(())
}

pub async fn not_found() -> (StatusCode, &'static str) {
    (StatusCode::NOT_FOUND, "Not Found.")
}

pub async fn home(
    user: Option<User>,
    State(app_state): State<AppState>,
) -> Result<Result<Html<String>, Redirect>> {
    let Some(user) = user else {
        return Ok(Err(Redirect::temporary("/login")));
    };

    let mut db_conn = app_state.db_pool.acquire().await?;

    let weights = sqlx::query_as!(
        Weights,
        "SELECT w.id, w.user_id, w.weight, w.created_at, i.href, i.id as image_id, COUNT(*) over () as \"total_rows!\" \
        FROM weights w JOIN images i ON w.image = i.id \
        WHERE user_id = $1 ORDER BY created_at ASC",
        user.id
    )
    .fetch_all(&mut *db_conn)
    .await?;

    drop(db_conn);

    Ok(Ok(HtmlBuilder::with_capacity(1024)
        .head(None)?
        .header(Navigation::All)?
        .main(|b| b.weights_graph(&weights)?.entries_table(&weights))?
        .dialog("delete-entry", |b| b.remove_entry_dialogue())?
        .scripts(&["main"])?
        .footer()?
        .into()))
}

pub async fn new_entry(
    State(app_state): State<AppState>,
    headers: HeaderMap,
    mut body: Multipart,
) -> Result<StatusCode> {
    let Some(api_key) = headers.get("X-Api-Key") else {
        return Ok(StatusCode::UNAUTHORIZED);
    };
    let mut db_conn = app_state.db_pool.acquire().await?;
    let digest = sha256::digest(api_key.as_bytes());

    let user_id = sqlx::query_scalar!(
        "SELECT user_id FROM api_keys WHERE key_hash = $1 AND (expires_at IS NULL OR expires_at > now())",
        digest
    )
    .fetch_one(&mut *db_conn)
    .await?;

    _ = sqlx::query!(
        "UPDATE api_keys SET last_used = now() WHERE key_hash = $1",
        digest
    )
    .execute(&mut *db_conn)
    .await;
    drop(db_conn);

    let mut weight = None;
    while let Ok(Some(field)) = body.next_field().await {
        if field.name().is_some_and(|f| f == "weight") {
            let new_weight = field.text().await.unwrap().replace(",", ".");
            let w_as_f32: f32 = new_weight.parse().unwrap();
            weight = Some(w_as_f32);
            continue;
        }
        if field.name().is_some_and(|f| f == "image") {
            let client = reqwest::ClientBuilder::new()
                .user_agent("wdash-server@0.1.0")
                .build()
                .unwrap();
            let new_uuid = Uuid::new_v4();
            let url = format!("https://nbg1.your-objectstorage.com/wdash/{new_uuid}.jpg");
            let bytes = field.bytes().await.unwrap().to_vec();
            let hash = sha256::digest(&bytes);
            let mut headers = HeaderMap::new();
            let now = Utc::now();
            headers.insert(
                "X-Amz-Date",
                now.format("%Y%m%dT%H%M%SZ").to_string().parse().unwrap(),
            );
            headers.insert("X-Amz-Content-Sha256", hash.parse().unwrap());
            headers.insert(
                "host",
                HeaderValue::from_static("nbg1.your-objectstorage.com"),
            );
            let access_key = std::env::var("S3_ACCESS_KEY").unwrap();
            let secret_key = std::env::var("S3_SECRET_KEY").unwrap();
            let sig = aws_sign_v4::AwsSign::new(
                "PUT",
                &url,
                &now,
                &headers,
                "nbg1",
                &access_key,
                &secret_key,
                "s3",
                Some(&hash),
            );

            let auth_header = sig.sign();
            drop(sig);
            headers.insert(AUTHORIZATION, auth_header.parse().unwrap());

            client
                .put(&url)
                .headers(headers)
                .body(bytes)
                .send()
                .await
                .unwrap()
                .error_for_status()
                .unwrap();
            let mut db_conn = app_state.db_pool.acquire().await.unwrap();
            let Some(weight) = weight else {
                continue;
            };
            if let Err(why) = db_conn
                .transaction(|txn| {
                    Box::pin(async move {
                        sqlx::query!(
                            "INSERT INTO images(id, href) VALUES ($1, $2)",
                            new_uuid,
                            &url
                        )
                        .execute(&mut **txn)
                        .await?;
                        sqlx::query!(
                            "INSERT INTO weights(weight, image, user_id) VALUES ($1, $2, $3)",
                            weight,
                            new_uuid,
                            user_id
                        )
                        .execute(&mut **txn)
                        .await
                    })
                })
                .await
            {
                println!("DB Err: {why}");
            }

            continue;
        }
    }
    Ok(StatusCode::OK)
}

pub async fn image_handler(
    user: User,
    State(app_state): State<AppState>,
    Path(image_id): Path<Uuid>,
) -> Result<Redirect> {
    _ = user;
    let mut db_conn = app_state.db_pool.acquire().await?;
    let href = match sqlx::query_scalar!("SELECT href FROM images WHERE id = $1", image_id)
        .fetch_one(db_conn.as_mut())
        .await
    {
        Ok(href) => href,
        Err(why) => match why {
            sqlx::Error::RowNotFound => return Err(crate::Error::NotFound),
            v => return Err(v.into()),
        },
    };

    let access_key = std::env::var("S3_ACCESS_KEY").unwrap();
    let secret_key = std::env::var("S3_SECRET_KEY").unwrap();
    let now = Utc::now();
    let mut headers = HeaderMap::new();
    headers.insert(
        "host",
        HeaderValue::from_static("nbg1.your-objectstorage.com"),
    );
    let sign = AwsSign::new(
        "GET",
        &href,
        &now,
        &headers,
        "nbg1",
        &access_key,
        &secret_key,
        "s3",
        None,
    );

    Ok(Redirect::temporary(&sign.presign(Duration::from_secs(600))))
}
