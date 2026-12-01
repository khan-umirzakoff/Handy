//! `--capture <dir>`: renders every state offscreen (Metal headless renderer,
//! 2x) to PNG. No window is ever shown. Same path as the Hub prototype's
//! capture and gpui-kit's `tests/rendering.rs`.

use std::path::Path;
use std::sync::Arc;
use std::time::{Duration, Instant};

use gpui_kit::test::TestWindowExt as _;
use gpui_kit::{
    AppContext as _, Bounds, HeadlessAppContext, WindowBounds, WindowOptions, point, px, size,
};

use crate::model::{Insets, Model, Rgba, hex, stage_size};
use crate::protocol::{Edge, In, Style, Theme};
use crate::view::Pill;

const DISPLAY: (f32, f32) = (1440.0, 900.0);
const SETTLE: Duration = Duration::from_secs(1);
const INSETS: Insets = Insets {
    top: 33.0,
    bottom: 0.0,
    left: 0.0,
    right: 0.0,
};
const BACKDROPS: [(&str, Rgba); 2] = [("light", hex(0xe9e8e4)), ("dark", hex(0x2a2a2d))];

type Setup = fn(&mut Pill, Instant, Instant);

/// (file name, needs the whole display, setup at model time `t0` for a frame at `now`).
const SHOTS: [(&str, bool, Setup); 12] = [
    ("01-resting", false, |_, _, _| {}),
    ("02-ready", false, |p, t0, _| {
        let c = p.model.pill_rect().center();
        p.model.pointer_at(t0, Some(c), false);
        p.model.tick(t0 + ms(200));
    }),
    ("03-ptt", false, |p, t0, now| {
        state(p, t0, "recording-ptt");
        p.model.handle(
            t0,
            In::Level {
                level: 0.55,
                speech: true,
            },
        );
        p.set_level(0.55);
        p.wave_epoch = Some(now - ms(370));
    }),
    ("04-popo", false, |p, t0, now| {
        state(p, t0, "recording-toggle");
        p.model.handle(
            t0,
            In::Level {
                level: 0.4,
                speech: true,
            },
        );
        p.set_level(0.4);
        p.wave_epoch = Some(now - ms(620));
        let (_, stop) = p.model.button_rects();
        p.model.pointer_at(t0, Some(stop.center()), false);
        p.model.tick(t0 + ms(100));
    }),
    ("05-processing", false, |p, t0, now| {
        state(p, t0, "processing");
        p.spinner_epoch = Some(now - ms(300));
    }),
    ("06-error", false, |p, t0, _| state(p, t0, "error")),
    ("07-notice", false, |p, t0, _| {
        p.model.handle(
            t0,
            In::Notice {
                code: "NoMicrophone".into(),
                detail: None,
            },
        );
    }),
    ("08-paste-card", false, |p, t0, _| {
        p.model.handle(t0, In::PasteRecovery {
            text: "Ertaga soat oʻnda uchrashamiz, hujjatlarni oʻzim olib boraman. Savollar boʻlsa, bemalol yozing.".into(),
        });
    }),
    ("09-drag", true, |p, t0, _| {
        let c = p.model.pill_rect().center();
        p.model.mouse_down(t0, c);
        p.model.mouse_move(t0, (c.0 + 40.0, c.1 - 40.0));
        p.model.tick(t0 + ms(40));
        p.model
            .on_full_display(t0, DISPLAY, INSETS, Some((150.0, 380.0)));
    }),
    ("10-move-hint", true, |p, t0, now| {
        p.model.handle(t0, In::MoveHint);
        p.model.tick(t0 + ms(40));
        p.model
            .on_full_display(now - ms(1000), DISPLAY, INSETS, None);
    }),
    ("11-paste-long", false, |p, t0, _| {
        p.model.handle(t0, In::PasteRecovery { text: LONG.into() });
    }),
    ("12-paste-copied", false, |p, t0, _| {
        p.model.handle(t0, In::PasteRecovery { text: LONG.into() });
        p.model.copied = true;
    }),
];

/// The owner's dictation that overflowed the card (2026-12-01), twice.
const LONG: &str = "endi bular faqat yuix boʻyicha analiz qilishyaptimi agarda yuix boʻyicha boʻladigan boʻlsa tavsiyalar boʻladigan boʻlsa qaysi birini olishim qaysi birini qoʻyishligimni tanlab beraman yuay boʻyicha esa alohida maslahatlar berishadimi yoki boʻlmasa yuay ham yuix ham bitta boʻlib har bitta kartaga aralash beriladimi. Endi bular faqat yuix boʻyicha analiz qilishyaptimi agarda yuix boʻyicha boʻladigan boʻlsa tavsiyalar boʻladigan boʻlsa qaysi birini olishim qaysi birini qoʻyishligimni tanlab beraman yuay boʻyicha esa alohida maslahatlar berishadimi yoki boʻlmasa yuay ham yuix ham bitta boʻlib har bitta kartaga aralash beriladimi.";

fn ms(n: u64) -> Duration {
    Duration::from_millis(n)
}

fn state(p: &mut Pill, t: Instant, s: &str) {
    p.model.handle(t, In::State { state: s.into() });
}

pub fn run(dir: &Path) {
    std::fs::create_dir_all(dir).expect("create the output dir");
    let mut cx = HeadlessAppContext::with_platform(
        gpui_kit::platform::current_platform(true).text_system(),
        Arc::new(()),
        gpui_kit::platform::current_headless_renderer,
    );
    for (name, full, setup) in SHOTS {
        for edge in [Edge::Bottom, Edge::Left] {
            for (theme, backdrop) in BACKDROPS {
                let window_size = if full {
                    DISPLAY
                } else {
                    stage_size(edge, DISPLAY.1 - INSETS.top)
                };
                let (handle, view) = cx
                    .update(|cx| {
                        let now = cx.background_executor().now();
                        let options = WindowOptions {
                            window_bounds: Some(WindowBounds::Windowed(Bounds {
                                origin: point(px(0.0), px(0.0)),
                                size: size(px(window_size.0), px(window_size.1)),
                            })),
                            focus: false,
                            show: false,
                            ..Default::default()
                        };
                        let mut built = None;
                        let handle = cx.open_window(options, |_, cx| {
                            let pill = cx.new(|_| {
                                let mut pill = Pill::new(scene_model(edge, window_size));
                                pill.backdrop = Some(backdrop);
                                // Model time starts 2 s before the first frame; the
                                // capture frame comes two settles later, so the
                                // paste countdown has run about 3.5 s.
                                let t0 = now.checked_sub(Duration::from_secs(2)).unwrap_or(now);
                                setup(&mut pill, t0, now);
                                pill
                            });
                            built = Some(pill.clone());
                            pill
                        });
                        handle.map(|h| (h, built))
                    })
                    .expect("open a headless window");
                // The first frame measures the toast, whose stage timers then
                // run; the simulated clock then lets each transition finish.
                for frame in 0..3 {
                    cx.run_until_parked();
                    cx.update_window(handle.into(), |_, window, cx| window.render_frame(cx))
                        .unwrap();
                    if frame == 0
                        && let Some(view) = &view
                    {
                        cx.update(|cx| view.update(cx, |pill, _| settle_toast(&mut pill.model)));
                    }
                    cx.advance_clock(SETTLE);
                }
                let image = cx
                    .capture_screenshot(handle.into())
                    .expect("Metal headless renderer");
                let file = format!("{name}-{}-{theme}.png", edge_name(edge));
                let path = dir.join(&file);
                image.save(&path).expect("write the png");
                println!("{} {}x{}", path.display(), image.width(), image.height());
                cx.update_window(handle.into(), |_, window, _| window.remove_window())
                    .unwrap();
            }
        }
    }
}

/// Runs a measured toast through preparing and entering to visible.
fn settle_toast(model: &mut Model) {
    if model.toast.is_none() {
        return;
    }
    let mut t = model.next_deadline();
    for _ in 0..4 {
        let Some(at) = t else { break };
        model.tick(at);
        t = model
            .next_deadline()
            .filter(|_| model.stage != crate::model::Stage::Visible);
    }
}

fn scene_model(edge: Edge, viewport: (f32, f32)) -> Model {
    let mut m = Model::new();
    let t = Instant::now();
    m.handle(
        t,
        In::Hello {
            version: 1,
            edge,
            style: Style::Minimal,
            theme: Theme::System,
            locale: "uz".into(),
            hotkey: "fn".into(),
            onboarded: true,
        },
    );
    m.take_effects();
    m.on_stage(viewport);
    m
}

fn edge_name(edge: Edge) -> &'static str {
    match edge {
        Edge::Bottom => "bottom",
        Edge::Left => "left",
        Edge::Right => "right",
    }
}
