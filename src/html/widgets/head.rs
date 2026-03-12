use crate::html::HtmlBuilder;
use std::fmt::Write;

impl HtmlBuilder {
    pub fn head(mut self, title: Option<&str>) -> Result<Self, std::fmt::Error> {
        write!(
            &mut self,
            r#"<!doctype html><html lang="de"><head>
<meta charset="UTF-8"/>
<meta name="generator" value="WDash-Server"/>
<meta name="viewport" content="width=device-width, initial-scale=1.0">
<title>WDash | {}</title>
<link href="/assets/style.css" rel="stylesheet" media="screen" />
</head><body>"#,
            title.unwrap_or("Home"),
        )?;
        Ok(self)
    }
}
