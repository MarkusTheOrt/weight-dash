use axum::{
    http::StatusCode,
    response::{IntoResponse, Response},
};

pub type Result<A = (), B = Error> = core::result::Result<A, B>;

#[derive(Debug)]
pub enum Error {
    Fmt(std::fmt::Error),
    Db(sqlx::Error),
    Io(std::io::Error),
    Migrate(sqlx::migrate::MigrateError),
    Unauthorized,
    NotFound,
    Webauthn(webauthn_rs::prelude::WebauthnError),
}

impl std::error::Error for Error {
    fn source(&self) -> Option<&(dyn std::error::Error + 'static)> {
        match self {
            Self::Fmt(e) => Some(e),
            Self::Db(e) => Some(e),
            Self::Io(e) => Some(e),
            Self::Migrate(e) => Some(e),
            Self::Unauthorized => None,
            Self::NotFound => None,
            Self::Webauthn(e) => Some(e),
        }
    }
}

impl std::fmt::Display for Error {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        match self {
            Self::Fmt(e) => write!(f, "{e}"),
            Self::Db(e) => write!(f, "{e}"),
            Self::Io(e) => write!(f, "{e}"),
            Self::Migrate(e) => write!(f, "{e}"),
            Self::Unauthorized => write!(f, "Unauthorized"),
            Self::NotFound => write!(f, "Not Found"),
            Self::Webauthn(e) => write!(f, "{e}"),
        }
    }
}

impl IntoResponse for Error {
    fn into_response(self) -> axum::response::Response {
        let mut res = Response::new(axum::body::Body::empty());
        *res.status_mut() = match self {
            Self::Unauthorized => StatusCode::UNAUTHORIZED,
            Self::NotFound => StatusCode::NOT_FOUND,
            Self::Webauthn(_) => StatusCode::BAD_REQUEST,
            Self::Db(sqlx::Error::RowNotFound) => StatusCode::NOT_FOUND,
            _ => StatusCode::INTERNAL_SERVER_ERROR,
        };
        res
    }
}

impl From<std::fmt::Error> for Error {
    fn from(value: std::fmt::Error) -> Self {
        Self::Fmt(value)
    }
}

impl From<sqlx::Error> for Error {
    fn from(value: sqlx::Error) -> Self {
        Self::Db(value)
    }
}

impl From<std::io::Error> for Error {
    fn from(value: std::io::Error) -> Self {
        Self::Io(value)
    }
}

impl From<sqlx::migrate::MigrateError> for Error {
    fn from(value: sqlx::migrate::MigrateError) -> Self {
        Self::Migrate(value)
    }
}

impl From<webauthn_rs::prelude::WebauthnError> for Error {
    fn from(value: webauthn_rs::prelude::WebauthnError) -> Self {
        Self::Webauthn(value)
    }
}
