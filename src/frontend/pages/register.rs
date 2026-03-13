use axum::{
    extract::Path,
    response::{Html, Redirect},
};

use crate::{
    auth::User,
    html::{HtmlBuilder, widgets::header::Navigation},
};

pub async fn register(
    user: Option<User>,
    Path(ott): Path<String>,
) -> Result<Result<Html<String>, Redirect>, crate::Error> {
    if !std::env::var("REGISTER_TOKEN").is_ok_and(|f| f == ott) {
        return Err(crate::Error::Unauthorized);
    }
    if user.is_some() {
        return Ok(Err(Redirect::temporary("/")));
    }
    Ok(Ok(HtmlBuilder::with_capacity(4096)
        .head(Some("Register"))?
        .header(Navigation::None)?
        .register_form()?
        .scripts(&["login"])?
        .footer()?
        .into()))
}
