use axum::{
    extract::State,
    response::{Html, Redirect},
};

use crate::{
    AppState,
    auth::User,
    db_types::ApiKey,
    html::{HtmlBuilder, widgets::header::Navigation},
};

pub async fn settings(
    user: Option<User>,
    State(app_state): State<AppState>,
) -> Result<Result<Html<String>, Redirect>, crate::Error> {
    let Some(user) = user else {
        return Ok(Err(Redirect::temporary("/")));
    };

    let mut db_conn = app_state.db_pool.acquire().await?;

    let api_keys = sqlx::query_as!(
        ApiKey,
        "SELECT id, user_id, prefix, expires_at, created_at, last_used FROM api_keys WHERE user_id = $1",
        user.id
    )
    .fetch_all(&mut *db_conn)
    .await?;

    Ok(Ok(HtmlBuilder::with_capacity(4096)
        .head(Some("Einstellungen"))?
        .header(Navigation::All)?
        .main(|c| c.settings_main(&api_keys))?
        .dialog("settings", |b| b.gen_api_key_dialog())?
        .dialog("new-key", |b| b.new_key_generated_dialog())?
        .dialog("remove", |b| b.remove_key_dialog())?
        .scripts(&["settings"])?
        .footer()?
        .into()))
}
