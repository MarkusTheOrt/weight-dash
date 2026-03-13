use crate::html::HtmlBuilder;
use std::fmt::Write;

impl HtmlBuilder {
    pub fn dialog<F>(mut self, id: &str, content: F) -> Result<Self, std::fmt::Error>
    where
        F: FnOnce(HtmlBuilder) -> Result<HtmlBuilder, std::fmt::Error>,
    {
        write!(
            &mut self,
            r#"<dialog id="{id}"><div class="dialog-content col stretch">"#
        )?;
        let mut s = content(self)?;
        s.write_str("</div></dialog>")?;
        Ok(s)
    }
}
