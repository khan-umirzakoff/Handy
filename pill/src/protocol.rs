//! Version 1 of the NDJSON protocol between the desktop app and the pill
//! (research/pill-gpui-spec.md, "IPC protocol"). One JSON object per line,
//! the type in field `t`. Unknown types are ignored, never fatal.

use serde::{Deserialize, Deserializer, Serialize};

pub const VERSION: u32 = 1;

#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, Serialize)]
#[serde(rename_all = "lowercase")]
pub enum Edge {
    #[default]
    Bottom,
    Left,
    Right,
}

impl Edge {
    pub const ALL: [Edge; 3] = [Edge::Bottom, Edge::Left, Edge::Right];

    pub fn is_side(self) -> bool {
        self != Edge::Bottom
    }

    /// Like the webview's `edgeOf`: anything that is not a side is the bottom.
    pub fn parse(value: &str) -> Edge {
        match value {
            "left" => Edge::Left,
            "right" => Edge::Right,
            _ => Edge::Bottom,
        }
    }
}

impl<'de> Deserialize<'de> for Edge {
    fn deserialize<D: Deserializer<'de>>(d: D) -> Result<Self, D::Error> {
        Ok(Edge::parse(&String::deserialize(d)?))
    }
}

#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, Deserialize)]
#[serde(rename_all = "lowercase")]
pub enum Style {
    #[default]
    Minimal,
    Live,
    None,
}

#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, Deserialize)]
#[serde(rename_all = "lowercase")]
pub enum Theme {
    #[default]
    System,
    Light,
    Dark,
}

#[derive(Clone, Debug, PartialEq, Deserialize)]
#[serde(tag = "t", rename_all = "snake_case")]
pub enum In {
    Hello {
        #[serde(default)]
        version: u32,
        #[serde(default)]
        edge: Edge,
        #[serde(default)]
        style: Style,
        #[serde(default)]
        theme: Theme,
        #[serde(default)]
        locale: String,
        #[serde(default)]
        hotkey: String,
        #[serde(default = "yes")]
        onboarded: bool,
    },
    /// `resting`, `recording-ptt`, `recording-toggle`, `streaming`,
    /// `transcribing`, `processing`, `error`, `paste-recovery`, `notice`.
    State {
        state: String,
    },
    Level {
        level: f32,
        #[serde(default)]
        speech: bool,
    },
    RecordingReady,
    StreamPhase {
        phase: String,
    },
    Notice {
        code: String,
        #[serde(default)]
        detail: Option<String>,
    },
    PasteRecovery {
        text: String,
    },
    Edge {
        edge: Edge,
    },
    Settings {
        #[serde(default)]
        style: Option<Style>,
        #[serde(default)]
        theme: Option<Theme>,
        #[serde(default)]
        locale: Option<String>,
        #[serde(default)]
        hotkey: Option<String>,
    },
    MoveHint,
    Hide,
    Show,
    Quit,
    #[serde(other)]
    Unknown,
}

fn yes() -> bool {
    true
}

#[derive(Clone, Debug, PartialEq, Serialize)]
#[serde(tag = "t", rename_all = "snake_case")]
pub enum Out {
    Ready { version: u32 },
    ToggleDictation,
    Cancel,
    DismissCard,
    DismissNotice,
    EdgeChanged { edge: Edge },
    HintSeen,
    Log { level: &'static str, msg: String },
}

/// Parses one stdin line. `Ok(None)` for a blank line; an error for bad JSON
/// or a known type with bad fields (the caller logs and goes on).
/// Bytes, not `str`: invalid UTF-8 is a bad line to skip, not the end of input.
pub fn parse_line(line: &[u8]) -> Result<Option<In>, serde_json::Error> {
    if line.trim_ascii().is_empty() {
        return Ok(None);
    }
    serde_json::from_slice(line).map(Some)
}

pub fn encode(out: &Out) -> String {
    let mut line = serde_json::to_string(out).expect("Out always serializes");
    line.push('\n');
    line
}

#[cfg(test)]
mod tests {
    use super::*;

    fn parse(line: &str) -> In {
        parse_line(line.as_bytes()).unwrap().unwrap()
    }

    #[test]
    fn hello_with_every_field() {
        let msg = parse(
            r#"{"t":"hello","version":1,"edge":"left","style":"live","theme":"dark","locale":"uz","hotkey":"fn","onboarded":false}"#,
        );
        assert_eq!(
            msg,
            In::Hello {
                version: 1,
                edge: Edge::Left,
                style: Style::Live,
                theme: Theme::Dark,
                locale: "uz".into(),
                hotkey: "fn".into(),
                onboarded: false,
            }
        );
    }

    #[test]
    fn hello_defaults_missing_fields() {
        let In::Hello {
            edge,
            style,
            onboarded,
            ..
        } = parse(r#"{"t":"hello"}"#)
        else {
            panic!("not hello");
        };
        assert_eq!(
            (edge, style, onboarded),
            (Edge::Bottom, Style::Minimal, true)
        );
    }

    #[test]
    fn unknown_edges_fall_back_to_bottom() {
        assert_eq!(
            parse(r#"{"t":"edge","edge":"top"}"#),
            In::Edge { edge: Edge::Bottom }
        );
        assert_eq!(
            parse(r#"{"t":"edge","edge":"right"}"#),
            In::Edge { edge: Edge::Right }
        );
    }

    #[test]
    fn every_parent_message_parses() {
        for line in [
            r#"{"t":"state","state":"recording-ptt"}"#,
            r#"{"t":"level","level":0.4,"speech":true}"#,
            r#"{"t":"recording_ready"}"#,
            r#"{"t":"stream_phase","phase":"working"}"#,
            r#"{"t":"notice","code":"PasteFailed"}"#,
            r#"{"t":"notice","code":"ModelLoadFailed","detail":"tiny"}"#,
            r#"{"t":"paste_recovery","text":"salom"}"#,
            r#"{"t":"settings","locale":"ru"}"#,
            r#"{"t":"move_hint"}"#,
            r#"{"t":"hide"}"#,
            r#"{"t":"show"}"#,
            r#"{"t":"quit"}"#,
        ] {
            assert_ne!(parse(line), In::Unknown, "{line}");
        }
    }

    #[test]
    fn unknown_types_are_not_errors() {
        assert_eq!(parse(r#"{"t":"future_thing","x":1}"#), In::Unknown);
    }

    #[test]
    fn bad_lines_are_errors_and_blank_lines_are_skipped() {
        assert!(parse_line(b"{not json").is_err());
        assert!(parse_line(br#"{"t":"level"}"#).is_err());
        assert!(parse_line(br#"{"no_type":1}"#).is_err());
        assert!(parse_line(b"{\"t\":\"paste_recovery\",\"text\":\"\xff\"}").is_err());
        assert_eq!(parse_line(b"   ").unwrap(), None);
    }

    #[test]
    fn outgoing_messages_are_one_line_each() {
        assert_eq!(
            encode(&Out::Ready { version: VERSION }),
            "{\"t\":\"ready\",\"version\":1}\n"
        );
        assert_eq!(
            encode(&Out::ToggleDictation),
            "{\"t\":\"toggle_dictation\"}\n"
        );
        assert_eq!(
            encode(&Out::EdgeChanged { edge: Edge::Right }),
            "{\"t\":\"edge_changed\",\"edge\":\"right\"}\n"
        );
        assert_eq!(encode(&Out::HintSeen), "{\"t\":\"hint_seen\"}\n");
    }
}
