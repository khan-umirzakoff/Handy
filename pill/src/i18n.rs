//! The desktop app's own translation files, embedded at build time, and the
//! notice-code mapping of `src/lib/notices.ts`.

use serde_json::Value;

include!(concat!(env!("OUT_DIR"), "/locales.rs"));

pub struct Strings {
    current: Value,
    english: Value,
}

impl Strings {
    /// `uz`, `zh-TW`, `pt-BR`: exact match, then the language, then English.
    pub fn new(locale: &str) -> Self {
        let wanted = locale.replace('_', "-");
        let lang = wanted.split('-').next().unwrap_or("");
        let pick = LOCALES
            .iter()
            .find(|(l, _)| l.eq_ignore_ascii_case(&wanted))
            .or_else(|| LOCALES.iter().find(|(l, _)| l.eq_ignore_ascii_case(lang)))
            .map_or("en", |(l, _)| *l);
        Self {
            current: load(pick),
            english: load("en"),
        }
    }

    fn lookup(&self, key: &str) -> Option<&str> {
        let find = |root| key.split('.').try_fold(root, |v: &Value, part| v.get(part));
        find(&self.current)
            .and_then(Value::as_str)
            .or_else(|| find(&self.english).and_then(Value::as_str))
    }

    /// The string for `key`, or the key itself so a gap shows rather than hides.
    pub fn t(&self, key: &str) -> String {
        self.lookup(key).unwrap_or(key).to_string()
    }

    /// `overlay.pressToFinish` is "Press <key>{{hotkey}}</key> to finish and
    /// paste": the parts before, inside and after the key tag.
    pub fn split_key(&self, key: &str, hotkey: &str) -> (String, String, String) {
        let text = self.t(key).replace("{{hotkey}}", hotkey);
        match (text.find("<key>"), text.find("</key>")) {
            (Some(a), Some(b)) if a < b => (
                text[..a].trim().to_string(),
                text[a + 5..b].to_string(),
                text[b + 6..].trim().to_string(),
            ),
            _ => (text, String::new(), String::new()),
        }
    }

    /// A notice's title and body, as `noticeDisplay` in `src/lib/notices.ts`
    /// maps it; without an explanation the body is the detail.
    pub fn notice(&self, code: &str, detail: Option<&str>) -> (String, String) {
        let (title, explanation) = match code {
            "TranscriptionFailed" => ("errors.transcriptionFailedTitle", None),
            "PasteFailed" => ("errors.pasteFailedTitle", Some("errors.pasteFailed")),
            "NoMicrophone" => ("errors.noInputDeviceTitle", Some("errors.noInputDevice")),
            "MicPermissionDenied" => (
                "errors.micPermissionDeniedTitle",
                Some(if cfg!(target_os = "macos") {
                    "errors.micPermissionDenied.macos"
                } else {
                    "errors.micPermissionDenied.generic"
                }),
            ),
            "RecordingFailed" => ("errors.recordingFailedTitle", None),
            "ModelLoadFailed" => (
                "errors.modelLoadFailedTitle",
                Some("errors.modelLoadFailed"),
            ),
            "PostProcessFailed" => (
                "errors.postProcessFailedTitle",
                Some("errors.postProcessFailed"),
            ),
            "FileTranscriptionFailed" => ("errors.fileTranscriptionFailedTitle", None),
            "FilePostProcessFailed" => (
                "errors.filePostProcessFailedTitle",
                Some("errors.filePostProcessFailed"),
            ),
            // A code newer than this build: show it plainly rather than nothing.
            other => return (other.to_string(), detail.unwrap_or_default().to_string()),
        };
        let body = match explanation {
            Some(key) => self.t(key),
            None => detail.unwrap_or_default().to_string(),
        };
        (self.t(title), body)
    }
}

fn load(lang: &str) -> Value {
    LOCALES
        .iter()
        .find(|(l, _)| *l == lang)
        .and_then(|(_, json)| serde_json::from_str(json).ok())
        .unwrap_or(Value::Null)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn uzbek_strings_with_its_apostrophes() {
        let s = Strings::new("uz");
        assert_eq!(s.t("overlay.dictate"), "Gapiring");
        assert_eq!(s.t("overlay.moveHint"), "Ushlab, istalgan chetga suring");
        assert!(s.t("overlay.finishAndPaste").contains('ʻ'));
    }

    #[test]
    fn region_falls_back_to_language_then_english() {
        assert_eq!(
            Strings::new("ru-RU").t("common.close"),
            Strings::new("ru").t("common.close")
        );
        assert_eq!(Strings::new("xx").t("overlay.cancel"), "Cancel");
        assert_eq!(Strings::new("en").t("overlay.nope"), "overlay.nope");
    }

    #[test]
    fn press_to_finish_splits_around_the_key() {
        let (a, k, b) = Strings::new("en").split_key("overlay.pressToFinish", "fn");
        assert_eq!(
            (a.as_str(), k.as_str(), b.as_str()),
            ("Press", "fn", "to finish and paste")
        );
        let (a, k, b) = Strings::new("uz").split_key("overlay.pressToFinish", "fn");
        assert_eq!(
            (a.as_str(), k.as_str(), b.as_str()),
            ("Tugatish uchun", "fn", "ni bosing")
        );
    }

    #[test]
    fn notices_map_like_the_webview() {
        let s = Strings::new("en");
        assert_eq!(
            s.notice("NoMicrophone", Some("ignored")),
            ("No Microphone Found".into(), s.t("errors.noInputDevice"))
        );
        assert_eq!(
            s.notice("TranscriptionFailed", Some("timeout")),
            ("Transcription Failed".into(), "timeout".into())
        );
        assert_eq!(
            s.notice("Brand New", None),
            ("Brand New".into(), String::new())
        );
    }
}
