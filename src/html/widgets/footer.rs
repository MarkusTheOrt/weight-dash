use chrono::{Datelike, Utc};

use crate::html::HtmlBuilder;
use std::fmt::Write;

impl HtmlBuilder {
    pub fn footer(mut self) -> Result<Self, std::fmt::Error> {
        write!(
            &mut self,
            r#"<footer>&copy; {} Markus Ort - All Rights Reserved.</footer></body></html>"#,
            Utc::now().year()
        )?;
        Ok(self)
    }
}
