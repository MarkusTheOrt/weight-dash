use crate::html::HtmlBuilder;
use std::fmt::Write;

impl HtmlBuilder {
    pub fn remove_entry_dialogue(mut self) -> Result<Self, std::fmt::Error> {
        write!(
            &mut self,
            r#"<h2>Eintrag vom <span class="date"></span> L&ouml;schen?</h2>
<div class="row flex-1 gap-1 space-between">
<button id="confirm-deletion" class="destructive">L&ouml;schen</button>
<button id="cancel-deletion">Abbrechen</button></div>"#
        )?;
        Ok(self)
    }
}
