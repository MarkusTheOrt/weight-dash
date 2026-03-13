use crate::html::HtmlBuilder;
use std::fmt::Write;

impl HtmlBuilder {
    pub fn gen_api_key_dialog(mut self) -> Result<Self, std::fmt::Error> {
        write!(
            &mut self,
            r#"<h2>Neuen API Schl&uuml;ssel generieren</h2>
<form id="new-key-form" method="post" action="generate_api_key">
<div><label>Ablaufzeit</label>
<select id="expiry-select" name="expiry" value="1"><option selected value="1">24 Stunden</option><option value="7">7 Tage</option>
<option value="30">30 Tage</option><option value="365">1 Jahr</option>
<option value="0">Niemals</option></select></div><button>Generieren</button></form>"#
        )?;
        Ok(self)
    }

    pub fn new_key_generated_dialog(mut self) -> Result<Self, std::fmt::Error> {
        write!(
            &mut self,
            r#"<h2>Neuer Schl&uuml;ssel</h2>
<input type="text" id="newly-generated-key" value="" disabled/><button id="finish-key-gen">Fertig</button>"#
        )?;
        Ok(self)
    }

    pub fn remove_key_dialog(mut self) -> Result<Self, std::fmt::Error> {
        write!(
            &mut self,
            r#"<h2>Schl&uuml;ssel L&ouml;schen</h2>
<p id="key-describe"></p>
<div class="row space-between gap-1">
<button class="destructive" id="delete-key-sure">L&ouml;schen</button>
<button id="close">Abbrechen</button></div>"#
        )?;
        Ok(self)
    }
}
