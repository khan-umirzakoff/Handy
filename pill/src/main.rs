//! `shivir-pill`: Shivir's recording pill as a native GPUI sidecar.
//!
//! - no arguments: the sidecar, driven by NDJSON on stdin (see README.md);
//! - `--demo`: a scripted loop of states with no parent, for watching it live;
//! - `--capture <dir>`: every state rendered headlessly to PNG (feature `capture`).

mod i18n;
mod io;
mod mark;
mod model;
#[cfg(target_os = "macos")]
mod native;
mod protocol;
mod view;

#[cfg(feature = "capture")]
mod capture;

use std::{thread, time::Duration};

use futures::channel::mpsc::{UnboundedSender, unbounded};
use futures::channel::oneshot;
use gpui_kit::{
    AppContext as _, Bounds, WindowBackgroundAppearance, WindowBounds, WindowKind, WindowOptions,
    WindowingRequest, point, px, size,
};

use crate::model::{Model, STAGE_BOTTOM};
use crate::protocol::{Edge, In, Style, Theme};
use crate::view::Pill;

fn main() {
    let args: Vec<String> = std::env::args().collect();
    if let Some(ix) = args.iter().position(|a| a == "--capture") {
        let dir = args.get(ix + 1).map_or("shots", String::as_str);
        #[cfg(feature = "capture")]
        return capture::run(std::path::Path::new(dir));
        #[cfg(not(feature = "capture"))]
        panic!("--capture {dir} needs the `capture` feature (on by default)");
    }
    let (tx, rx) = unbounded();
    // Dropped when the input source ends, which quits the app.
    let (closed_tx, closed_rx) = oneshot::channel();
    if args.iter().any(|a| a == "--demo") {
        spawn_demo(tx, closed_tx);
    } else {
        io::spawn_stdin_reader(tx, closed_tx);
    }

    // `Headless` is macOS's Accessory policy: no Dock icon, no menu bar. The
    // window still draws.
    native::never_activate_from_launch();
    gpui_kit::application()
        .with_windowing(WindowingRequest::Headless)
        .run(move |cx| {
            native::never_activate();
            let options = WindowOptions {
                window_bounds: Some(WindowBounds::Windowed(Bounds {
                    origin: point(px(0.0), px(0.0)),
                    size: size(px(STAGE_BOTTOM.0), px(STAGE_BOTTOM.1)),
                })),
                titlebar: None,
                focus: false,
                show: false,
                kind: WindowKind::PopUp,
                is_movable: false,
                is_resizable: false,
                is_minimizable: false,
                window_background: WindowBackgroundAppearance::Transparent,
                // Keep the display's full rate (60/120 Hz) while inactive and in
                // Low Power Mode; `None` disables each limit (gpui-pre 0.3.14
                // platform.rs:2727-2737). The pill is always inactive.
                inactive_frame_interval: None,
                low_power_frame_interval: None,
                ..Default::default()
            };
            let opened = cx.open_window(options, |window, cx| {
                cx.new(|cx| {
                    let mut pill = Pill::new(Model::new());
                    pill.start(rx, closed_rx, window, cx);
                    pill
                })
            });
            if let Err(e) = opened {
                io::log("error", format!("cannot open the pill window: {e}"));
                cx.quit();
            }
        });
}

/// A scripted loop with no parent (`--demo`).
fn spawn_demo(tx: UnboundedSender<In>, closed: oneshot::Sender<()>) {
    thread::spawn(move || {
        let _closed = closed;
        let send = |msg: In| tx.unbounded_send(msg).is_ok();
        let state = |s: &str| In::State { state: s.into() };
        let wait = |ms: u64| thread::sleep(Duration::from_millis(ms));
        let talk = |send: &dyn Fn(In) -> bool, ms: u64| {
            for i in 0..ms / 150 {
                let level = 0.25 + 0.35 * ((i as f32) * 0.9).sin().abs();
                if !send(In::Level {
                    level,
                    speech: i % 9 != 8,
                }) {
                    return;
                }
                wait(150);
            }
        };
        send(In::Hello {
            version: protocol::VERSION,
            edge: Edge::Bottom,
            style: Style::Minimal,
            theme: Theme::System,
            locale: "uz".into(),
            hotkey: "fn".into(),
            onboarded: true,
        });
        for edge in [Edge::Bottom, Edge::Left, Edge::Right].into_iter().cycle() {
            send(In::Edge { edge });
            send(state("resting"));
            wait(1500);
            send(state("recording-ptt"));
            talk(&send, 2400);
            send(state("recording-toggle"));
            talk(&send, 2400);
            send(state("processing"));
            wait(1500);
            send(state("error"));
            wait(600);
            send(In::Notice {
                code: "NoMicrophone".into(),
                detail: None,
            });
            send(state("notice"));
            wait(4000);
            send(state("resting"));
            wait(800);
            send(In::PasteRecovery {
                text: "Ertaga soat oʻnda uchrashamiz, hujjatlarni oʻzim olib boraman.".into(),
            });
            send(state("paste-recovery"));
            wait(9000);
            send(state("resting"));
            wait(800);
            if !send(In::MoveHint) {
                return;
            }
            wait(6500);
        }
    });
}
