use crate::html::HtmlBuilder;
use std::fmt::Write;

impl HtmlBuilder {
    pub fn scripts(mut self, scripts: &[&str]) -> Result<Self, std::fmt::Error> {
        for script in scripts {
            write!(
                &mut self,
                r#"<script src="/assets/js/{script}.js" defer></script>"#
            )?;
        }
        Ok(self)
    }
}
