use serde::Deserialize;

#[derive(Debug, Deserialize)]
#[serde(rename_all = "camelCase")]
struct NativeMessagesFile {
    native: NativeMessages,
}

#[derive(Debug, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct NativeMessages {
    pub tray_show: String,
    pub tray_quit: String,
}

pub fn messages() -> Result<NativeMessages, serde_json::Error> {
    let locale: NativeMessagesFile =
        serde_json::from_str(include_str!("../../src/locales/tr.json"))?;
    Ok(locale.native)
}

#[cfg(test)]
mod tests {
    use super::messages;

    #[test]
    fn native_tray_messages_are_loaded_from_the_shared_locale() {
        let messages = messages().expect("parse Turkish locale");

        assert!(!messages.tray_show.is_empty());
        assert!(!messages.tray_quit.is_empty());
    }
}
