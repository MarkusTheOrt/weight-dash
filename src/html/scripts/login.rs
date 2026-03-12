use crate::html::HtmlBuilder;
use std::fmt::Write;

impl HtmlBuilder {
    pub fn login_script(mut self) -> Result<Self, std::fmt::Error> {
        self.write_str(r#"<script src="/assets/js/login.js" defer></script>"#)?;
        Ok(self)
    }
}
