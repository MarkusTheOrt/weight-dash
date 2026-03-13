use crate::{db_types::ApiKey, html::HtmlBuilder};
use std::fmt::Write;

impl HtmlBuilder {
    pub fn settings_main(mut self, api_keys: &[ApiKey]) -> Result<Self, std::fmt::Error> {
        let mut keys_string = String::with_capacity(512);
        for key in api_keys {
            write!(
                &mut keys_string,
                r#"<tr><td>{}</td><td>{}</td><td>{}</td><td>{}</td>
<td><button class="square" data-action="delete-key" data-key-prefix="{}" data-key-id="{}"><svg xmlns="http://www.w3.org/2000/svg" viewBox="0 0 640 640"><!--!Font Awesome Free v7.2.0 by @fontawesome - https://fontawesome.com License - https://fontawesome.com/license/free Copyright 2026 Fonticons, Inc.--><path fill="currentColor" d="M262.2 48C248.9 48 236.9 56.3 232.2 68.8L216 112L120 112C106.7 112 96 122.7 96 136C96 149.3 106.7 160 120 160L520 160C533.3 160 544 149.3 544 136C544 122.7 533.3 112 520 112L424 112L407.8 68.8C403.1 56.3 391.2 48 377.8 48L262.2 48zM128 208L128 512C128 547.3 156.7 576 192 576L448 576C483.3 576 512 547.3 512 512L512 208L464 208L464 512C464 520.8 456.8 528 448 528L192 528C183.2 528 176 520.8 176 512L176 208L128 208zM288 280C288 266.7 277.3 256 264 256C250.7 256 240 266.7 240 280L240 456C240 469.3 250.7 480 264 480C277.3 480 288 469.3 288 456L288 280zM400 280C400 266.7 389.3 256 376 256C362.7 256 352 266.7 352 280L352 456C352 469.3 362.7 480 376 480C389.3 480 400 469.3 400 456L400 280z"/></svg></button></td>
</tr>"#,
                key.prefix,
                key.created_at.format("%d.%m.%Y"),
                key.last_used
                    .map(|d| d.format("%d.%m.%Y").to_string())
                    .as_deref()
                    .unwrap_or("Niemals"),
                key.expires_at
                    .map(|d| d.format("%d.%m.%Y").to_string())
                    .as_deref()
                    .unwrap_or("Niemals"),
                key.prefix,
                key.id,
            )?;
        }
        write!(
            &mut self,
            r#"<h1>Einstellungen</h1><div class="setting">
<h3>Api Keys</h3>
    <table>
    <thead>
        <tr>
        <th>Schl&uuml;ssel</th>
        <th>Erstellt am</th>
        <th>Zuletzt benutzt</th>
        <th>L&auml;uft ab am</th>
        <th></th>
        </tr>
    </thead>
    <tbody>
        {keys_string}
        <tr>
        <td colspan="5"><button id="gen-new-key">Neuen API Key generieren</button></td>
        </tr>
    </tbody>
    </table>
</div>"#,
        )?;
        Ok(self)
    }
}
