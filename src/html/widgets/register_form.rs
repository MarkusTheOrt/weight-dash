use uuid::Uuid;

use crate::html::HtmlBuilder;
use std::fmt::Write;

impl HtmlBuilder {
    pub fn register_form(mut self) -> Result<Self, std::fmt::Error> {
        write!(
            &mut self,
            r#"<main><div class="content-width centered-content col flex-max stretch">
<h1 class="register">Register</h1>
<form id="register" method="post" action="passkey/register">
    <input type="hidden" name="tag" value="{}"/>
    <input type="text" name="key_name" required placeholder="Passkey Name"/>
    <button>Register with Passkey</button>
    <span class="hidden" id="flash_message"></span>
</form></div>
</main>"#,
            Uuid::new_v4()
        )?;
        Ok(self)
    }
}
