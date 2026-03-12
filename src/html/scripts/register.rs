use crate::html::HtmlBuilder;
use std::fmt::Write;

impl HtmlBuilder {
    pub fn register_script(mut self) -> Result<Self, std::fmt::Error> {
        self.write_str(r#"<script src="/assets/js/register.js" defer></script>"#)?;
        Ok(self)
    }
}
