use axum::{
    http::{HeaderValue, header::CONTENT_TYPE},
    response::{Html, IntoResponse},
};

pub struct HtmlBuilder(String);

pub mod widgets {
    pub mod dialog;
    pub mod entries_table;
    pub mod footer;
    pub mod head;
    pub mod header;
    pub mod login_form;
    pub mod main;
    pub mod main_dialogues;
    pub mod register_form;
    pub mod scripts;
    pub mod settings_dialogs;
    pub mod settings_main;
    pub mod weights_graph;
}

impl HtmlBuilder {
    /// Returns a empty HTMLBuilder (no allocations happen here!)
    pub fn new() -> Self {
        Self(String::new())
    }

    pub fn with_capacity(capacity: usize) -> Self {
        Self(String::with_capacity(capacity))
    }
}

impl From<HtmlBuilder> for Html<String> {
    fn from(value: HtmlBuilder) -> Self {
        Html(value.0)
    }
}

impl IntoResponse for HtmlBuilder {
    fn into_response(self) -> axum::response::Response {
        let mut response = axum::response::Response::new(axum::body::Body::new(self.0));
        response
            .headers_mut()
            .insert(CONTENT_TYPE, HeaderValue::from_static("text/html"));
        response
    }
}

impl std::fmt::Write for HtmlBuilder {
    fn write_str(&mut self, s: &str) -> std::fmt::Result {
        self.0.write_str(s)
    }
}
