use crate::html::HtmlBuilder;
use std::fmt::Write;

impl HtmlBuilder {
    pub fn main<F>(mut self, content: F) -> Result<Self, std::fmt::Error>
    where
        F: FnOnce(HtmlBuilder) -> Result<HtmlBuilder, std::fmt::Error>,
    {
        self.write_str(r#"<main><div class="content-width flex-max col stretch">"#)?;
        let mut s = content(self)?;
        s.write_str("</div></main>")?;
        Ok(s)
    }
}
