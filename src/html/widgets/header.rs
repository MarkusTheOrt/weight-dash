use crate::html::HtmlBuilder;
use std::fmt::Write;

pub enum Navigation {
    None,
    All,
}

impl HtmlBuilder {
    pub fn header(mut self, nav: Navigation) -> Result<Self, std::fmt::Error> {
        write!(
            &mut self,
            r#"<header><div class="content-width row">
<a href="/"><h1>WDash</h1></a>"#
        )?;
        match nav {
            Navigation::None => (),
            Navigation::All => write!(
                &mut self,
                r#"
<nav><ul><li><a href="/">Eintr&auml;ge</a></li>
<li><a href="/settings">Einstellungen</a></li></ul></nav></div></header>"#
            )?,
        };

        self.write_str("</div></header>")?;
        Ok(self)
    }
}
