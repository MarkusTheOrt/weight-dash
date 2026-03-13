use axum::response::{Html, Redirect};

use crate::{
    auth::User,
    html::{HtmlBuilder, widgets::header::Navigation},
};

pub async fn login(user: Option<User>) -> Result<Result<Html<String>, Redirect>, crate::Error> {
    if user.is_some() {
        Ok(Err(Redirect::temporary("/")))
    } else {
        Ok(Ok(HtmlBuilder::with_capacity(4096)
            .head(Some("Login"))?
            .header(Navigation::None)?
            .login_form()?
            .scripts(&["login"])?
            .footer()?
            .into()))
    }
}
