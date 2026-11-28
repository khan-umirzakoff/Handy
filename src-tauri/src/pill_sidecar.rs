//! The native recording pill (research/pill-gpui-spec.md): a GPUI sidecar process, `shivir-pill`,
//! that draws the pill instead of the webview overlay. This side spawns it, sends it the overlay's
//! events as newline-delimited JSON on its stdin, and acts on the requests it writes to stdout.
//!
//! Without the binary, or with `SHIVIR_WEB_PILL=1`, the webview overlay stays in charge. If the
//! sidecar keeps dying it is restarted at most `MAX_RESTARTS` times a minute, then the webview
//! overlay takes over for the rest of the session.

use crate::settings;
use serde_json::{json, Value};
use std::io::{BufRead, BufReader, Write};
use std::path::PathBuf;
use std::process::{Child, ChildStdin, Command, Stdio};
use std::sync::atomic::{AtomicBool, Ordering};
use std::sync::Mutex;
use std::time::{Duration, Instant};
use tauri::{AppHandle, Emitter};

/// The protocol version this side speaks (`hello.version`).
const PROTOCOL_VERSION: u32 = 1;
const MAX_RESTARTS: usize = 3;
const RESTART_WINDOW: Duration = Duration::from_secs(60);

static ACTIVE: AtomicBool = AtomicBool::new(false);
static STDIN: Mutex<Option<ChildStdin>> = Mutex::new(None);
static CHILD: Mutex<Option<Child>> = Mutex::new(None);
static RESTARTS: Mutex<Vec<Instant>> = Mutex::new(Vec::new());

/// Whether the native pill is drawing the overlay right now.
pub fn is_active() -> bool {
    ACTIVE.load(Ordering::Acquire)
}

fn env_flag(name: &str) -> bool {
    std::env::var(name).map(|v| is_truthy(&v)).unwrap_or(false)
}

fn is_truthy(value: &str) -> bool {
    !matches!(
        value.trim().to_ascii_lowercase().as_str(),
        "" | "0" | "false" | "no" | "off"
    )
}

/// `SHIVIR_PILL_BIN` in development, else `shivir-pill` next to our own executable (bundled
/// through `bundle.externalBin`).
fn binary_path() -> Option<PathBuf> {
    if env_flag("SHIVIR_WEB_PILL") {
        return None;
    }
    if let Ok(path) = std::env::var("SHIVIR_PILL_BIN") {
        let path = PathBuf::from(path);
        return path.is_file().then_some(path);
    }
    let candidate = std::env::current_exe().ok()?.parent()?.join("shivir-pill");
    candidate.is_file().then_some(candidate)
}

/// Starts the native pill. Returns false when it is unavailable, so the caller creates the
/// webview overlay instead.
pub fn start(app: &AppHandle) -> bool {
    match binary_path() {
        Some(path) => spawn(app, path),
        None => false,
    }
}

fn spawn(app: &AppHandle, path: PathBuf) -> bool {
    let mut child = match Command::new(&path)
        .stdin(Stdio::piped())
        .stdout(Stdio::piped())
        .stderr(Stdio::piped())
        .spawn()
    {
        Ok(child) => child,
        Err(error) => {
            log::warn!("Native pill failed to start ({}): {error}", path.display());
            return false;
        }
    };
    let (Some(stdin), Some(stdout), Some(stderr)) =
        (child.stdin.take(), child.stdout.take(), child.stderr.take())
    else {
        let _ = child.kill();
        return false;
    };
    *STDIN.lock().unwrap_or_else(|e| e.into_inner()) = Some(stdin);
    *CHILD.lock().unwrap_or_else(|e| e.into_inner()) = Some(child);
    ACTIVE.store(true, Ordering::Release);
    log::info!("Native pill started: {}", path.display());

    std::thread::spawn(move || {
        for line in BufReader::new(stderr).lines().map_while(Result::ok) {
            log::info!("pill: {line}");
        }
    });

    let app = app.clone();
    std::thread::spawn(move || {
        for line in BufReader::new(stdout).lines().map_while(Result::ok) {
            match serde_json::from_str::<Value>(&line) {
                Ok(message) => dispatch(&app, &message),
                Err(error) => log::warn!("Native pill sent a bad line ({error}): {line}"),
            }
        }
        on_exit(&app, path);
    });
    true
}

/// The sidecar's stdout closed: it exited or crashed.
fn on_exit(app: &AppHandle, path: PathBuf) {
    ACTIVE.store(false, Ordering::Release);
    *STDIN.lock().unwrap_or_else(|e| e.into_inner()) = None;
    if let Some(mut child) = CHILD.lock().unwrap_or_else(|e| e.into_inner()).take() {
        let status = child.wait();
        log::warn!("Native pill exited: {status:?}");
    }

    let restart = {
        let mut restarts = RESTARTS.lock().unwrap_or_else(|e| e.into_inner());
        restarts.retain(|at| at.elapsed() < RESTART_WINDOW);
        restarts.push(Instant::now());
        restarts.len() <= MAX_RESTARTS
    };
    if restart && spawn(app, path) {
        return;
    }
    log::error!("Native pill keeps failing; the webview overlay takes over");
    let handle = app.clone();
    let _ = app.run_on_main_thread(move || {
        crate::overlay::create_recording_overlay(&handle);
        crate::overlay::show_idle_overlay(&handle);
    });
}

/// Sends one message to the sidecar. A no-op while it is not running.
pub fn send(message: Value) {
    if !is_active() {
        return;
    }
    let mut guard = STDIN.lock().unwrap_or_else(|e| e.into_inner());
    if let Some(stdin) = guard.as_mut() {
        let mut line = message.to_string();
        line.push('\n');
        if let Err(error) = stdin.write_all(line.as_bytes()).and_then(|_| stdin.flush()) {
            log::warn!("Native pill stdin closed: {error}");
        }
    }
}

/// Sends a `settings` message with whatever changed.
pub fn send_settings(fields: Value) {
    send(settings_message(fields));
}

fn settings_message(fields: Value) -> Value {
    let mut message = json!({ "t": "settings" });
    if let (Some(out), Some(fields)) = (message.as_object_mut(), fields.as_object()) {
        out.extend(fields.clone());
    }
    message
}

fn hello(app: &AppHandle) -> Value {
    let s = settings::get_settings(app);
    json!({
        "t": "hello",
        "version": PROTOCOL_VERSION,
        "edge": s.overlay_position,
        "style": s.overlay_style,
        "theme": s.theme,
        "locale": s.app_language,
        "hotkey": s.bindings.get("transcribe").map(|b| b.current_binding.clone()).unwrap_or_default(),
        "onboarded": s.onboarding_completed,
    })
}

fn dispatch(app: &AppHandle, message: &Value) {
    match message.get("t").and_then(Value::as_str) {
        Some("ready") => {
            send(hello(app));
            send(json!({ "t": "state", "state": crate::overlay::current_state_name() }));
        }
        Some("toggle_dictation") => crate::overlay::toggle_overlay_dictation(app.clone()),
        Some("cancel") => crate::utils::cancel_current_operation(app),
        Some("dismiss_card") => crate::overlay::dismiss_overlay_card(app.clone()),
        Some("dismiss_notice") => crate::overlay::dismiss_overlay_notice(app),
        Some("edge_changed") => {
            if let Some(edge) = message.get("edge").and_then(Value::as_str) {
                // Persists the edge and tells the settings window; there is no webview to move.
                let _ = crate::overlay::finish_overlay_drag(app.clone(), edge.to_string());
            }
        }
        // The settings window keeps the first-run hint's "seen" flag; it waits for the same
        // event the webview overlay sends once the hint really showed.
        Some("hint_seen") => {
            let _ = app.emit_to("main", "overlay-move-hint-shown", ());
        }
        Some("log") => log::info!(
            "pill: {}",
            message
                .get("msg")
                .and_then(Value::as_str)
                .unwrap_or_default()
        ),
        other => log::debug!("Native pill sent an unknown message: {other:?}"),
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn settings_message_carries_only_what_changed() {
        assert_eq!(
            settings_message(json!({ "theme": "dark" })),
            json!({ "t": "settings", "theme": "dark" })
        );
        assert_eq!(settings_message(json!(null)), json!({ "t": "settings" }));
    }

    #[test]
    fn flags_read_like_the_rest_of_the_app() {
        for on in ["1", "true", "YES", " on "] {
            assert!(is_truthy(on), "{on}");
        }
        for off in ["", "0", "false", "No", "off"] {
            assert!(!is_truthy(off), "{off}");
        }
    }
}
