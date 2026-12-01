//! Renders the [`Model`] with GPUI and carries out its effects. Motion is
//! Kit Base `TransitionState` (CSS-like transitions that start from the
//! current value) for every `transition:` of bar.css, and time-sampled
//! loops for its keyframes. GPUI has no scale transform, so a scale is
//! drawn as a size change around the same origin.

use std::f32::consts::{PI, TAU};
use std::time::{Duration, Instant};

use futures::StreamExt as _;
use futures::channel::mpsc::{UnboundedReceiver, unbounded};
use futures::channel::oneshot;
use gpui_kit::base::animation::Lerp;
use gpui_kit::base::{Easing, LinearStop, ReducedMotion, Transition, TransitionState};
use gpui_kit::prelude::FluentBuilder as _;
use gpui_kit::{
    AnyElement, App, BoxShadow, ClipboardItem, Context, DispatchPhase, Div, FontWeight, Hsla,
    InteractiveElement as _, IntoElement, LineCap, MouseButton, MouseDownEvent, MouseMoveEvent,
    MouseUpEvent, ParentElement as _, PathBuilder, PathStyle, Pixels, Render, ScrollHandle,
    SharedString, StatefulInteractiveElement as _, StrokeOptions, Styled, Task, TextRun, Window,
    canvas, div, font, point, px,
};

use crate::io;
use crate::model::*;
use crate::protocol::{Edge, In, Out, VERSION};

#[cfg(target_os = "macos")]
use crate::native::{self, Panel};

const FRAME_MS: f32 = 1000.0 / 60.0; // Flow's smoothing step: 0.85 kept per 60 Hz frame
const WAVE_GAIN: f32 = 5.0; // §5.3 dictation gain
const BARS: usize = 10;
const SPINNER_PERIOD: f32 = 1.1; // §5.5
/// While pressed or dragging: the release can happen off the window, and
/// Esc has no event of its own.
const HOVER_POLL_NEAR: Duration = Duration::from_millis(16);
/// Without the pointer monitor, far from the pill: a cursor at 2000 px/s
/// still gets a 16 ms sample before it crosses the last 200 px.
const HOVER_POLL_FAR: Duration = Duration::from_millis(50);
const NEAR: f32 = 200.0;
/// With the pointer monitor waking the hit test on every move, a slow
/// safety poll in case it stays silent.
const HOVER_POLL_IDLE: Duration = Duration::from_millis(500);
/// The cards shape at most this much text; Copy keeps all of it.
const PREVIEW_CHARS: usize = 1000;
/// The paste card scrolls, so it shows far more: about 25 minutes of speech.
const PASTE_CHARS: usize = 10_000;
/// Flow's scrolling card body: `max-height: 180px` of 20 px lines, with a
/// 6 px scrollbar whose thumb is `--vast-700`, radius 3
/// (`.re/flow-desktop/pretty/renderer/status/index.css:802-805`).
const PASTE_LINES: f32 = 9.0;
const SCROLLBAR: f32 = 6.0;
/// The text's width in the 400 px card with 12 px padding; less the
/// scrollbar and a 6 px gap when it scrolls.
const PASTE_WRAP: f32 = 376.0;
const PASTE_WRAP_SCROLL: f32 = PASTE_WRAP - 2.0 * SCROLLBAR;

/// A change to the native window, run between GPUI updates (never inside
/// one): AppKit calls GPUI's resize callback synchronously from `setFrame`,
/// and GPUI drops it while the app is borrowed, keeping the old viewport.
#[cfg(target_os = "macos")]
enum NativeOp {
    Stage(Edge),
    Full,
    Show(bool),
}

/// What a [`NativeOp`] did, applied to the model inside the next update.
#[cfg(target_os = "macos")]
enum Placed {
    Stage((f32, f32)),
    Full((f32, f32), Insets, (f32, f32)),
    Shown(bool),
}

/// A tooltip's text runs; `true` is a bold key.
type TipText = Vec<(String, bool)>;

// ---- interpolation ------------------------------------------------------------

fn mix(a: f32, b: f32, t: f32) -> f32 {
    a + (b - a) * t
}

/// CSS interpolates colours premultiplied.
fn mix_color(a: Rgba, b: Rgba, t: f32) -> Rgba {
    let alpha = mix(a[3], b[3], t);
    if alpha <= 0.0 {
        return [0.0; 4];
    }
    let ch = |i: usize| mix(a[i] * a[3], b[i] * b[3], t) / alpha;
    [ch(0), ch(1), ch(2), alpha]
}

fn hsla(c: Rgba) -> Hsla {
    gpui_kit::Rgba {
        r: c[0],
        g: c[1],
        b: c[2],
        a: c[3],
    }
    .into()
}

#[derive(Clone, Copy, Debug, PartialEq)]
struct L(Look);

impl Lerp for L {
    fn lerp(&self, to: &Self, t: f32) -> Self {
        let (a, b) = (&self.0, &to.0);
        let m = |x: f32, y: f32| mix(x, y, t);
        L(Look {
            len: m(a.len, b.len),
            thick: m(a.thick, b.thick),
            pad_main: m(a.pad_main, b.pad_main),
            pad_cross: m(a.pad_cross, b.pad_cross),
            gap: m(a.gap, b.gap),
            radius: m(a.radius, b.radius),
            border_w: m(a.border_w, b.border_w),
            bg: mix_color(a.bg, b.bg, t),
            border: mix_color(a.border, b.border, t),
            btn: m(a.btn, b.btn),
            wave_len: m(a.wave_len, b.wave_len),
            wave_thick: m(a.wave_thick, b.wave_thick),
            wave_pad_main: m(a.wave_pad_main, b.wave_pad_main),
            wave_pad_cross: m(a.wave_pad_cross, b.wave_pad_cross),
            wave_gap: m(a.wave_gap, b.wave_gap),
            wave_opacity: m(a.wave_opacity, b.wave_opacity),
        })
    }
}

/// The morph box: size, radius, and the `scale(1.015)` / `translateY(-1px)`
/// of §7.1 (drawn as a size change around the transform origin).
#[derive(Clone, Copy, Debug, PartialEq)]
struct MorphBox {
    w: f32,
    h: f32,
    radius: f32,
    scale: f32,
    lift: f32,
}

impl Lerp for MorphBox {
    fn lerp(&self, to: &Self, t: f32) -> Self {
        MorphBox {
            w: mix(self.w, to.w, t),
            h: mix(self.h, to.h, t),
            radius: mix(self.radius, to.radius, t),
            scale: mix(self.scale, to.scale, t),
            lift: mix(self.lift, to.lift, t),
        }
    }
}

#[derive(Clone, Copy, Debug, PartialEq)]
struct Colors(Rgba, Rgba);

impl Lerp for Colors {
    fn lerp(&self, to: &Self, t: f32) -> Self {
        Colors(mix_color(self.0, to.0, t), mix_color(self.1, to.1, t))
    }
}

#[derive(Clone, Copy, Debug, PartialEq)]
struct P(f32, f32);

impl Lerp for P {
    fn lerp(&self, to: &Self, t: f32) -> Self {
        P(mix(self.0, to.0, t), mix(self.1, to.1, t))
    }
}

fn css(duration_ms: u64, easing: Easing) -> Transition {
    // bar.css keeps its transitions under reduced motion; only the ripple
    // and the tooltip glide stop (ux-spec §5 fix).
    Transition::new(Duration::from_millis(duration_ms))
        .easing(easing)
        .reduced_motion(ReducedMotion::Continue)
}

fn instant() -> Transition {
    Transition::new(Duration::ZERO)
}

/// §3.2: the one 100 ms transition of the pill, its buttons and wave.
fn pill_transition() -> Transition {
    Transition::new(PILL_DUR)
        .easing(Easing::CubicBezier {
            x1: 0.05,
            y1: 0.6,
            x2: 0.4,
            y2: 0.95,
        })
        .reduced_motion(ReducedMotion::Continue)
}

/// §3.1 root spring, as Flow's `linear()` stops (no overshoot).
fn morph_ease() -> Easing {
    let s = LinearStop::new;
    let a = LinearStop::at;
    Easing::linear_stops([
        s(0.0),
        s(0.005),
        a(0.019, 0.018),
        a(0.079, 0.039),
        a(0.476, 0.135),
        a(0.663, 0.191),
        a(0.738, 0.22),
        a(0.8, 0.251),
        a(0.852, 0.284),
        a(0.894, 0.32),
        a(0.928, 0.36),
        a(0.953, 0.405),
        a(0.972, 0.456),
        a(0.985, 0.516),
        a(0.997, 0.673),
        s(1.0),
    ])
    .expect("valid stops")
}

/// §5.1: bulge `max(0, 1 - d²/48)` around the centre.
fn bulge(i: usize) -> f32 {
    let d = ((BARS - 1) as f32 / 2.0 - i as f32).abs();
    (1.0 - d * d / 48.0).max(0.0)
}

/// §5.1: `animation-delay` 0.1 s × [0,1,2,3,4,-5,-4,-3,-2,-1].
fn bar_delay(i: usize) -> f32 {
    0.1 * if i < BARS.div_ceil(2) {
        i as f32
    } else {
        i as f32 - BARS as f32
    }
}

/// §3.3 `wave` keyframes, `ease-in-out` between stops, 1 s period.
fn wave_keyframe(progress: f32) -> f32 {
    const STOPS: [(f32, f32); 6] = [
        (0.0, 1.0),
        (0.2, 1.2),
        (0.4, 1.5),
        (0.8, 1.1),
        (0.9, 1.3),
        (1.0, 1.0),
    ];
    let p = progress.rem_euclid(1.0);
    for pair in STOPS.windows(2) {
        let ((x0, y0), (x1, y1)) = (pair[0], pair[1]);
        if p <= x1 {
            return mix(y0, y1, Easing::EaseInOut.sample((p - x0) / (x1 - x0)));
        }
    }
    1.0
}

/// The multiplier on a bar's 2 px at `t` seconds into the ripple, or `None`
/// while a positive delay still holds the keyframes back (no transform then).
fn bar_scale(i: usize, t: f32, audio_scale: f32, ripple: bool) -> Option<f32> {
    let base = audio_scale * bulge(i);
    if !ripple {
        return Some(base);
    }
    let local = t - bar_delay(i);
    (local >= 0.0).then(|| base * wave_keyframe(local))
}

// ---- the view -------------------------------------------------------------------

pub struct Pill {
    pub model: Model,
    #[cfg(target_os = "macos")]
    panel: Option<Panel>,
    /// A backdrop for headless captures (the live window is transparent).
    pub backdrop: Option<Rgba>,
    accepting: bool,
    /// The pointer monitor is on, so moves wake the hit test.
    watching: bool,
    #[cfg(target_os = "macos")]
    native_ops: std::collections::VecDeque<NativeOp>,
    flushing: bool,
    motion_checked: Option<Instant>,
    tick_at: Option<Instant>,
    tick_task: Option<Task<()>>,

    look: TransitionState<L>,
    pill_opacity: TransitionState<f32>,
    morph: TransitionState<MorphBox>,
    morph_colors: TransitionState<Colors>,
    morph_fade: TransitionState<f32>,
    content_opacity: TransitionState<f32>,
    tip_pos: TransitionState<P>,
    tip_opacity: TransitionState<f32>,
    tip_shown: bool,
    tip_xy: (f32, f32),
    /// The last tip's text runs and size, kept while it fades out.
    last_tip: Option<(TipText, (f32, f32))>,
    overlay: TransitionState<f32>,
    zone_fade: TransitionState<f32>,
    zones: [TransitionState<f32>; 3],
    ghost: TransitionState<P>,

    level: f32,
    last_frame: Option<Instant>,
    pub wave_epoch: Option<Instant>,
    pub spinner_epoch: Option<Instant>,
    measured_gen: u64,
    paste_scroll: ScrollHandle,
    /// The paste text's line count; above [`PASTE_LINES`] it scrolls.
    paste_lines: f32,
}

impl Pill {
    pub fn new(model: Model) -> Self {
        Self {
            model,
            #[cfg(target_os = "macos")]
            panel: None,
            backdrop: None,
            accepting: false,
            watching: false,
            #[cfg(target_os = "macos")]
            native_ops: Default::default(),
            flushing: false,
            motion_checked: None,
            tick_at: None,
            tick_task: None,
            look: TransitionState::default(),
            pill_opacity: TransitionState::default(),
            morph: TransitionState::default(),
            morph_colors: TransitionState::default(),
            morph_fade: TransitionState::default(),
            content_opacity: TransitionState::default(),
            tip_pos: TransitionState::default(),
            tip_opacity: TransitionState::default(),
            tip_shown: false,
            tip_xy: (0.0, 0.0),
            last_tip: None,
            overlay: TransitionState::default(),
            zone_fade: TransitionState::default(),
            zones: Default::default(),
            ghost: TransitionState::default(),
            level: 0.0,
            last_frame: None,
            wave_epoch: None,
            spinner_epoch: None,
            measured_gen: u64::MAX,
            paste_scroll: ScrollHandle::new(),
            paste_lines: 0.0,
        }
    }

    /// Sets the level as if it had been smoothed already (captures).
    #[cfg(feature = "capture")]
    pub fn set_level(&mut self, level: f32) {
        self.level = level;
        self.model.level_target = level;
    }

    /// The live sidecar: native window rules, the input stream, shutdown
    /// and the hit test.
    pub fn start(
        &mut self,
        rx: UnboundedReceiver<In>,
        closed: oneshot::Receiver<()>,
        window: &mut Window,
        cx: &mut Context<Self>,
    ) {
        let (wake_tx, mut wake_rx) = unbounded::<()>();
        #[cfg(target_os = "macos")]
        {
            self.panel = Panel::of(window, wake_tx);
            match &self.panel {
                Some(panel) => panel.configure(),
                None => io::log("error", "no NSWindow behind the GPUI window"),
            }
            cx.set_reduce_motion(native::reduce_motion());
        }
        #[cfg(not(target_os = "macos"))]
        drop(wake_tx);
        let _ = window;

        // The input source ended (EOF, a read error, a panic in the reader):
        // quit now, whatever input is still queued.
        cx.spawn(async move |_, cx| {
            let _ = closed.await;
            io::log("info", "input closed, quitting");
            cx.update(|cx| cx.quit());
        })
        .detach();

        cx.spawn(async move |this, cx| {
            let mut rx = rx;
            while let Some(msg) = rx.next().await {
                let alive = this.update(cx, |pill, cx| {
                    let now = cx.background_executor().now();
                    pill.model.handle(now, msg);
                    pill.after_model(cx);
                });
                if alive.is_err() {
                    return;
                }
            }
            cx.update(|cx| cx.quit());
        })
        .detach();

        cx.spawn(async move |this, cx| {
            let mut wake_open = true;
            loop {
                let Ok(wait) = this.update(cx, |pill, cx| pill.poll(cx)) else {
                    break;
                };
                let timer = cx
                    .background_executor()
                    .timer(wait.unwrap_or(HOVER_POLL_IDLE));
                if !wake_open {
                    timer.await;
                } else if wait.is_some() {
                    let woken = futures::future::select(timer, wake_rx.next()).await;
                    if let futures::future::Either::Right((None, _)) = woken {
                        wake_open = false;
                    }
                } else {
                    // Hidden or idle: sleep until a pointer move or a show.
                    drop(timer);
                    wake_open = wake_rx.next().await.is_some();
                }
            }
        })
        .detach();

        io::emit(&Out::Ready { version: VERSION });
        self.after_model(cx);
    }

    /// One hit-test pass of the hover loop. Returns the time to the next one,
    /// or `None` to sleep until a pointer move or a show wakes it.
    fn poll(&mut self, cx: &mut Context<Self>) -> Option<Duration> {
        #[cfg(target_os = "macos")]
        {
            native::pointer_seen();
            // Hidden: no polling at all.
            let cursor = self.hit_test(true, cx)?;
            let now = cx.background_executor().now();
            if self
                .motion_checked
                .is_none_or(|t| now.saturating_duration_since(t) >= Duration::from_secs(1))
            {
                self.motion_checked = Some(now);
                cx.set_reduce_motion(native::reduce_motion());
            }
            if self.model.armed || self.model.drag != DragPhase::Idle {
                return Some(HOVER_POLL_NEAR);
            }
            if self.watching {
                return Some(HOVER_POLL_IDLE);
            }
            let near = self.model.hot_rect().inflate(NEAR, NEAR).contains(cursor);
            Some(if near {
                HOVER_POLL_NEAR
            } else {
                HOVER_POLL_FAR
            })
        }
        #[cfg(not(target_os = "macos"))]
        {
            let _ = cx;
            None
        }
    }

    /// Compares the cursor with the catch rects (research/pill-gpui-spec.md,
    /// "Click-through"): toggles click-through and updates hover. AppKit sends
    /// no mouse events to an ignoring window, so this is where hover comes
    /// from. `poll` also ends a press whose release never came to the window,
    /// and catches Esc during a drag.
    fn hit_test(&mut self, poll: bool, cx: &mut Context<Self>) -> Option<(f32, f32)> {
        #[cfg(target_os = "macos")]
        {
            let panel = self.panel.as_ref()?;
            if !self.model.enabled {
                return None;
            }
            let now = cx.background_executor().now();
            if poll && self.model.drag == DragPhase::Dragging && native::take_escape() {
                self.model.escape(now);
            }
            let before = self.signature();
            let cursor = panel.frame.cursor_local();
            let button_down = !poll || native::left_button_down();
            let accept = self.model.pointer_at(now, Some(cursor), button_down);
            if accept != self.accepting {
                self.accepting = accept;
                panel.frame.set_ignores_mouse(!accept);
            }
            self.drain(cx);
            // Repaint only on a change, so a resting pill costs no frames.
            if self.signature() != before {
                cx.notify();
            }
            Some(cursor)
        }
        #[cfg(not(target_os = "macos"))]
        {
            let _ = (poll, cx);
            None
        }
    }

    /// What a repaint depends on outside the transitions.
    fn signature(&self) -> impl PartialEq + use<> {
        let m = &self.model;
        (
            m.state(),
            m.target,
            m.tip,
            m.toast_hovered,
            m.drag,
            m.drop_edge,
            m.armed,
            m.hint,
            m.stage,
            m.show_content,
            m.copied,
        )
    }

    /// Carries out the model's effects, tests the catch rects again (they or
    /// the frame may have changed) and repaints.
    fn after_model(&mut self, cx: &mut Context<Self>) {
        self.drain(cx);
        self.hit_test(false, cx);
        cx.notify();
    }

    /// Carries out the model's effects, then re-arms its next timer.
    fn drain(&mut self, cx: &mut Context<Self>) {
        loop {
            let effects = self.model.take_effects();
            if effects.is_empty() {
                break;
            }
            for effect in effects {
                self.run_effect(effect, cx);
            }
        }
        self.schedule_tick(cx);
    }

    fn run_effect(&mut self, effect: Effect, cx: &mut Context<Self>) {
        match effect {
            Effect::Send(out) => io::emit(&out),
            Effect::Copy(text) => cx.write_to_clipboard(ClipboardItem::new_string(text)),
            Effect::Quit => cx.quit(),
            #[cfg(target_os = "macos")]
            Effect::Stage => self.queue_native(NativeOp::Stage(self.model.edge), cx),
            #[cfg(target_os = "macos")]
            Effect::FullDisplay => self.queue_native(NativeOp::Full, cx),
            #[cfg(target_os = "macos")]
            Effect::Show(visible) => self.queue_native(NativeOp::Show(visible), cx),
            #[cfg(target_os = "macos")]
            Effect::EscMonitor(on) => {
                if let Some(panel) = &mut self.panel {
                    panel.escape_monitor(on);
                }
            }
            #[cfg(not(target_os = "macos"))]
            Effect::Stage | Effect::FullDisplay | Effect::EscMonitor(_) | Effect::Show(_) => {}
        }
    }

    /// Queues a window change and runs the queue in order, each op between
    /// GPUI updates.
    #[cfg(target_os = "macos")]
    fn queue_native(&mut self, op: NativeOp, cx: &mut Context<Self>) {
        if self.panel.is_none() {
            return;
        }
        self.native_ops.push_back(op);
        if self.flushing {
            return;
        }
        self.flushing = true;
        cx.spawn(async move |this, cx| {
            loop {
                let next = this.update(cx, |pill, _| {
                    let frame = pill.panel.as_ref().map(|p| p.frame.clone());
                    let next = frame.zip(pill.native_ops.pop_front());
                    pill.flushing = next.is_some();
                    next
                });
                let Ok(Some((frame, op))) = next else { break };
                // Outside the update, so GPUI takes the resize at once.
                let placed = match op {
                    NativeOp::Stage(edge) => Placed::Stage(frame.place_stage(edge)),
                    NativeOp::Full => {
                        let (size, insets) = frame.place_full();
                        Placed::Full(size, insets, frame.cursor_local())
                    }
                    NativeOp::Show(visible) => {
                        frame.set_visible(visible);
                        Placed::Shown(visible)
                    }
                };
                if this.update(cx, |pill, cx| pill.placed(placed, cx)).is_err() {
                    break;
                }
            }
        })
        .detach();
    }

    /// Applies a finished window change; the hit test then runs at once on
    /// the new frame instead of at the next poll.
    #[cfg(target_os = "macos")]
    fn placed(&mut self, placed: Placed, cx: &mut Context<Self>) {
        let now = cx.background_executor().now();
        match placed {
            Placed::Stage(size) => self.model.on_stage(size),
            Placed::Full(size, insets, cursor) => {
                self.model.on_full_display(now, size, insets, Some(cursor))
            }
            Placed::Shown(visible) => {
                if let Some(panel) = &mut self.panel {
                    // No pointer monitor and no polling while hidden.
                    self.watching = panel.watch_pointer(visible);
                    if visible {
                        panel.wake();
                    } else if self.accepting {
                        self.accepting = false;
                        panel.frame.set_ignores_mouse(true);
                    }
                }
            }
        }
        self.after_model(cx);
    }

    fn schedule_tick(&mut self, cx: &mut Context<Self>) {
        let Some(at) = self.model.next_deadline() else {
            self.tick_at = None;
            self.tick_task = None;
            return;
        };
        if self.tick_at == Some(at) {
            return;
        }
        self.tick_at = Some(at);
        let delay = at.saturating_duration_since(cx.background_executor().now());
        self.tick_task = Some(cx.spawn(async move |this, cx| {
            cx.background_executor().timer(delay).await;
            let _ = this.update(cx, |pill, cx| {
                pill.tick_at = None;
                let now = cx.background_executor().now();
                pill.model.tick(now);
                pill.after_model(cx);
            });
        }));
    }

    fn mouse_down(&mut self, e: &MouseDownEvent, cx: &mut Context<Self>) {
        if e.button != MouseButton::Left {
            return;
        }
        let now = cx.background_executor().now();
        self.model.pointer = Some(pos(e.position));
        self.model.mouse_down(now, pos(e.position));
        self.after_model(cx);
    }

    fn mouse_move(&mut self, e: &MouseMoveEvent, cx: &mut Context<Self>) {
        if self.model.armed || self.model.drag == DragPhase::Dragging {
            let now = cx.background_executor().now();
            self.model.mouse_move(now, pos(e.position));
            self.after_model(cx);
        } else {
            // Moves over the window: the pointer monitor only sees the others.
            self.hit_test(false, cx);
        }
    }

    fn mouse_up(&mut self, e: &MouseUpEvent, cx: &mut Context<Self>) {
        if e.button != MouseButton::Left {
            return;
        }
        let now = cx.background_executor().now();
        self.model.mouse_up(now, Some(pos(e.position)));
        self.after_model(cx);
    }

    // ---- measurement --------------------------------------------------------

    /// The offscreen measurement of Bar.tsx, done with the text system.
    fn measure_toast(&mut self, window: &mut Window) {
        if self.measured_gen == self.model.toast_gen && self.model.toast_size.is_some() {
            return;
        }
        let Some(toast) = self.model.toast.clone() else {
            return;
        };
        self.measured_gen = self.model.toast_gen;
        let size = match &toast {
            ToastKind::Notice { title, body } => {
                let (title, body) = (preview(title), preview(body));
                // `width: max-content` up to 440 with 16 px sides; the body wraps at 380.
                let title_w = text_width(window, title, 14.0, FontWeight::MEDIUM);
                let title_lines = text_lines(window, title, 14.0, FontWeight::MEDIUM, 408.0);
                let mut w = title_w.min(408.0);
                let mut h = 24.0 + 20.0 * title_lines;
                if !body.is_empty() {
                    w = w.max(text_width(window, body, 12.0, FontWeight::NORMAL).min(380.0));
                    h += 4.0 + 18.0 * text_lines(window, body, 12.0, FontWeight::NORMAL, 380.0);
                }
                ((w + 32.0).ceil(), h)
            }
            ToastKind::Paste { text } => {
                // 400 wide with 12 px padding: head 20, text up to 9 lines, Copy 28.
                let text = paste_text(text);
                let lines = |wrap| text_lines(window, text, 14.0, FontWeight::NORMAL, wrap);
                let mut n = lines(PASTE_WRAP);
                if n > PASTE_LINES {
                    n = lines(PASTE_WRAP_SCROLL);
                }
                self.paste_lines = n;
                // A new card starts at the top; Copy re-measures the same one.
                if !self.model.copied {
                    self.paste_scroll.set_offset(point(px(0.0), px(0.0)));
                }
                (
                    400.0,
                    12.0 + 20.0 + 12.0 + 20.0 * n.min(PASTE_LINES) + 12.0 + 28.0 + 12.0,
                )
            }
        };
        let label = self.copy_label();
        self.model.copy_button_width =
            text_width(window, &label, 13.0, FontWeight::SEMIBOLD) + 24.0;
        self.model.toast_size = Some(size);
    }

    fn copy_label(&self) -> String {
        let s = &self.model.strings;
        if self.model.copied {
            format!("{} ✓", s.t("overlay.pasteRecoveryCopied"))
        } else {
            s.t("overlay.pasteRecoveryCopy")
        }
    }

    // ---- render pieces --------------------------------------------------------

    fn render_pill(
        &mut self,
        now: Instant,
        window: &mut Window,
        cx: &mut App,
    ) -> Option<AnyElement> {
        let model = &self.model;
        let target = L(model.look());
        let look = self
            .look
            .sample(target, pill_transition(), window, cx)
            .value
            .0;
        // The hover area hides at once while a toast is up and fades back in 300 ms.
        let shown = if model.toast_active() { 0.0 } else { 1.0 };
        let fade = if shown == 0.0 {
            instant()
        } else {
            css(300, Easing::EaseOut)
        };
        let opacity = self.pill_opacity.sample(shown, fade, window, cx).value;
        if !model.enabled || model.island_hidden() || opacity <= 0.0 {
            return None;
        }
        let side = model.edge.is_side();
        let rect = model.pill_rect_for(look.len, look.thick);
        let state = model.state();

        // §5.3 level smoothing, time-based like Flow's ticker (dt clamped to 1..200 ms).
        let target_level = model.level_target;
        if target_level > 0.0 || self.level > 0.0 {
            let dt = self.last_frame.map_or(FRAME_MS, |t| {
                ((now - t).as_secs_f32() * 1000.0).clamp(1.0, 200.0)
            });
            let keep = 0.85f32.powf(dt / FRAME_MS);
            let next = keep * self.level + (1.0 - keep) * target_level;
            self.level = if target_level == 0.0 && next < 0.005 {
                0.0
            } else {
                next
            };
            self.last_frame = Some(now);
            window.request_animation_frame();
        } else {
            self.last_frame = None;
        }
        let audio_scale = (WAVE_GAIN * self.level).max(1.0);

        let ripple_on = model.wave_live();
        if ripple_on {
            self.wave_epoch.get_or_insert(now);
        } else {
            self.wave_epoch = None;
        }
        let ripple = ripple_on && !cx.reduce_motion();
        if ripple_on {
            window.request_animation_frame();
        }
        let wave_t = self.wave_epoch.map_or(0.0, |e| (now - e).as_secs_f32());

        let processing = state == BarState::Processing;
        if processing {
            self.spinner_epoch.get_or_insert(now);
            window.request_animation_frame();
        } else {
            self.spinner_epoch = None;
        }
        let spin_t = self.spinner_epoch.map_or(0.0, |e| (now - e).as_secs_f32());

        let bar_color = if model.mic_active {
            WHITE
        } else {
            alpha(WHITE, 0.4)
        };
        let bars_visible = state != BarState::Resting;

        let (px_main, px_cross) = (look.pad_main, look.pad_cross);
        let mut pill = div()
            .absolute()
            .left(px(rect.x))
            .top(px(rect.y))
            .w(px(rect.w))
            .h(px(rect.h))
            .flex()
            .items_center()
            .justify_center()
            .gap(px(look.gap))
            .rounded(px(look.radius))
            .bg(hsla(look.bg))
            .border_color(hsla(look.border))
            .opacity(opacity);
        pill = border_width(pill, look.border_w);
        pill = if side {
            pill.flex_col().px(px(px_cross)).py(px(px_main))
        } else {
            pill.flex_row().px(px(px_main)).py(px(px_cross))
        };

        let wave = {
            let (w, h) = if side {
                (look.wave_thick, look.wave_len)
            } else {
                (look.wave_len, look.wave_thick)
            };
            let mut el = div()
                .flex()
                .flex_none()
                .items_center()
                .justify_center()
                .w(px(w))
                .h(px(h))
                .opacity(look.wave_opacity)
                .gap(px(look.wave_gap));
            el = if side {
                el.flex_col()
                    .px(px(look.wave_pad_cross))
                    .py(px(look.wave_pad_main))
            } else {
                el.flex_row()
                    .px(px(look.wave_pad_main))
                    .py(px(look.wave_pad_cross))
            };
            if state == BarState::Ready {
                el.child(icon(16.0, paint_mic))
            } else {
                el.children((0..BARS).map(|i| {
                    let scale = if ripple_on {
                        bar_scale(i, wave_t, audio_scale, ripple)
                    } else {
                        None
                    };
                    let long = 2.0 * scale.unwrap_or(1.0);
                    let (bw, bh) = if side { (long, 2.0) } else { (2.0, long) };
                    div()
                        .flex_none()
                        .w(px(bw))
                        .h(px(bh))
                        .rounded(px(0.5))
                        .bg(hsla(bar_color))
                        .opacity(if bars_visible { 1.0 } else { 0.0 })
                }))
            }
        };

        let button = |stop: bool| {
            let size = look.btn;
            div()
                .flex_none()
                .w(px(size))
                .h(px(size))
                .rounded_full()
                .overflow_hidden()
                .flex()
                .items_center()
                .justify_center()
                .bg(hsla(if stop { hex(0xfcfcfb) } else { hex(0x4d4a42) }))
                .child(if stop {
                    div()
                        .flex_none()
                        .size(px(6.0))
                        .rounded(px(1.2))
                        .bg(hsla(hex(0x1a1a1a)))
                        .into_any_element()
                } else {
                    icon(12.0, |b, w| {
                        paint_cross(b, w, 3.0, 9.0, 1.5, hsla(hex(0xfcfcfb)))
                    })
                    .into_any_element()
                })
        };

        pill = pill.child(button(false)).child(wave);
        if processing {
            pill = pill.child(icon(16.0, move |b, w| paint_spinner(b, w, spin_t)));
        }
        pill = pill.child(button(true));
        Some(pill.into_any_element())
    }

    fn render_toast(
        &mut self,
        now: Instant,
        window: &mut Window,
        cx: &mut App,
    ) -> Option<AnyElement> {
        let model = &self.model;
        let toast = model.toast.clone();
        let stage = model.stage;
        let rest = MorphBox {
            w: 30.0,
            h: 6.0,
            radius: 6.0,
            scale: 1.0,
            lift: 0.0,
        };
        let target = match (stage, model.toast_size, &toast) {
            (Stage::Entering | Stage::Visible | Stage::Exiting, Some((w, h)), Some(t)) => {
                let radius = match t {
                    ToastKind::Notice { body, .. } if body.is_empty() => 20.0,
                    _ => 24.0,
                };
                MorphBox {
                    w: w + 2.0,
                    h: h + 2.0,
                    radius,
                    scale: if stage == Stage::Visible { 1.0 } else { 1.015 },
                    lift: if stage == Stage::Entering { 1.0 } else { 0.0 },
                }
            }
            _ => rest,
        };
        let morph = self
            .morph
            .sample(target, css(420, morph_ease()), window, cx)
            .value;
        let collapsing = stage == Stage::Collapsing;
        let colors_target = if collapsing {
            Colors(RESTING_BG, RESTING_BORDER)
        } else {
            Colors(BLACK, CHROME_BORDER)
        };
        let colors = self
            .morph_colors
            .sample(colors_target, css(220, Easing::Ease), window, cx)
            .value;
        let fade = self
            .morph_fade
            .sample(
                if collapsing { 0.0 } else { 1.0 },
                css(300, Easing::Ease),
                window,
                cx,
            )
            .value;
        let content = self
            .content_opacity
            .sample(
                if model.show_content { 1.0 } else { 0.0 },
                css(220, Easing::EaseOut),
                window,
                cx,
            )
            .value;
        let toast = toast?;
        if !model.enabled {
            return None;
        }
        let (w, h) = (morph.w * morph.scale, morph.h * morph.scale);
        let mut rect = model.card_rect_for(w, h);
        rect.y -= morph.lift;

        let paste_ring = model.paste_left(now);
        if model.paste_running() {
            window.request_animation_frame();
        }
        let (cw, ch) = model.toast_size.unwrap_or((w, h));
        let body = match &toast {
            ToastKind::Notice { title, body } => {
                let mut col = div()
                    .flex()
                    .flex_col()
                    .gap(px(4.0))
                    .px(px(16.0))
                    .py(px(12.0))
                    .child(
                        div()
                            .text_size(px(14.0))
                            .line_height(px(20.0))
                            .font_weight(FontWeight::MEDIUM)
                            .text_color(hsla(WHITE))
                            .child(SharedString::from(preview(title).to_string())),
                    );
                if !body.is_empty() {
                    col = col.child(
                        div()
                            .max_w(px(380.0))
                            .text_size(px(12.0))
                            .line_height(px(18.0))
                            .text_color(hsla(MUTED_TEXT))
                            .child(SharedString::from(preview(body).to_string())),
                    );
                }
                col
            }
            ToastKind::Paste { text } => {
                let copy_hover = model.target == Target::CardCopy;
                let strings = &model.strings;
                div()
                    .flex()
                    .flex_col()
                    .gap(px(12.0))
                    .p(px(12.0))
                    .w(px(400.0))
                    .child(
                        div()
                            .flex()
                            .flex_row()
                            .items_center()
                            .justify_between()
                            .gap(px(12.0))
                            .child(
                                div()
                                    .text_size(px(12.0))
                                    .line_height(px(20.0))
                                    .text_color(hsla(alpha(WHITE, 0.4)))
                                    .child(SharedString::from(
                                        strings.t("overlay.pasteRecoveryHint"),
                                    )),
                            )
                            .child(icon(20.0, move |b, w| paint_close_ring(b, w, paste_ring))),
                    )
                    .child(self.paste_body(text, ch))
                    .child(
                        div().flex().flex_row().justify_end().child(
                            div()
                                .h(px(28.0))
                                .px(px(12.0))
                                .flex()
                                .items_center()
                                .rounded(px(8.0))
                                .bg(hsla(if copy_hover {
                                    HOVER_BORDER
                                } else {
                                    hex(0x71716e)
                                }))
                                .text_size(px(13.0))
                                .font_weight(FontWeight::SEMIBOLD)
                                .text_color(hsla(hex(0xeeebe3)))
                                .child(SharedString::from(self.copy_label())),
                        ),
                    )
            }
        };
        let shadow = BoxShadow {
            color: hsla(alpha(DIM, 0.05 * fade)),
            offset: point(px(0.0), px(1.0)),
            blur_radius: px(2.0),
            spread_radius: px(0.0),
            inset: false,
        };
        let mut card = div()
            .absolute()
            .left(px(rect.x))
            .top(px(rect.y))
            .w(px(rect.w))
            .h(px(rect.h))
            .rounded(px(morph.radius))
            .overflow_hidden()
            .bg(hsla(colors.0))
            .border_color(hsla(colors.1))
            .shadow(vec![shadow])
            .opacity(fade)
            .child(
                div()
                    .absolute()
                    .left_0()
                    .top_0()
                    .w(px(cw))
                    .h(px(ch))
                    .opacity(content)
                    .child(body),
            );
        card = border_width(card, 1.0);
        Some(card.into_any_element())
    }

    /// The paste card's text: a fixed height (the card's height less head,
    /// Copy row, gaps and padding) that scrolls, so Copy always stays inside.
    fn paste_body(&self, text: &str, card_h: f32) -> Div {
        let h = card_h - 96.0;
        let scrolls = self.paste_lines > PASTE_LINES;
        let wrap = if scrolls {
            PASTE_WRAP_SCROLL
        } else {
            PASTE_WRAP
        };
        // Full width, so a wheel over the scrollbar scrolls too; the text wraps narrower.
        let scroll = div()
            .id("paste-text")
            .w(px(PASTE_WRAP))
            .h(px(h))
            .overflow_y_scroll()
            .track_scroll(&self.paste_scroll)
            .child(
                div()
                    .w(px(wrap))
                    .text_size(px(14.0))
                    .line_height(px(20.0))
                    .text_color(hsla(MUTED_TEXT))
                    .child(SharedString::from(paste_text(text).to_string())),
            );
        let body = div().relative().h(px(h)).child(scroll);
        if !scrolls {
            return body;
        }
        let scrolled = -f32::from(self.paste_scroll.offset().y);
        let (top, len) = thumb(h, 20.0 * self.paste_lines, scrolled);
        body.child(
            div()
                .absolute()
                .right_0()
                .top(px(top))
                .w(px(SCROLLBAR))
                .h(px(len))
                .rounded(px(SCROLLBAR / 2.0))
                .bg(hsla(HOVER_BORDER)),
        )
    }

    fn render_tip(&mut self, window: &mut Window, cx: &mut App) -> Option<AnyElement> {
        let model = &self.model;
        let visible = model.enabled && model.tip.is_some() && !model.island_hidden();
        if let (true, Some(tip)) = (visible, model.tip) {
            let parts = self.tip_parts(tip);
            let text_w: f32 = parts
                .iter()
                .map(|(s, bold)| {
                    let weight = if *bold {
                        FontWeight::BOLD
                    } else {
                        FontWeight::NORMAL
                    };
                    text_width(window, s, 14.0, weight)
                })
                .sum::<f32>()
                + 4.0 * (parts.len().saturating_sub(1)) as f32;
            let (w, h) = ((text_w + 30.0).ceil(), 34.0);
            let (anchor, gap) = model.tip_anchor(tip);
            let (cx_, cy_) = anchor.center();
            let at = match model.edge {
                Edge::Bottom => (cx_ - w / 2.0, anchor.y - gap - h),
                Edge::Left => (anchor.x + anchor.w + gap, cy_ - h / 2.0),
                Edge::Right => (anchor.x - gap - w, cy_ - h / 2.0),
            };
            self.last_tip = Some((parts, (w, h)));
            let glide = if self.tip_shown && !cx.reduce_motion() {
                css(180, Easing::Ease)
            } else {
                instant()
            };
            let P(x, y) = self.tip_pos.sample(P(at.0, at.1), glide, window, cx).value;
            self.tip_xy = (x, y);
        }
        self.tip_shown = visible;
        let opacity = self
            .tip_opacity
            .sample(
                if visible { 1.0 } else { 0.0 },
                css(120, Easing::Ease),
                window,
                cx,
            )
            .value;
        if opacity <= 0.0 {
            return None;
        }
        let (parts, (w, h)) = self.last_tip.clone()?;
        let (x, y) = self.tip_xy;
        let tip = div()
            .absolute()
            .left(px(x))
            .top(px(y))
            .w(px(w))
            .h(px(h))
            .flex()
            .flex_row()
            .items_center()
            .justify_center()
            .gap(px(4.0))
            .rounded(px(34.0))
            .bg(hsla(BLACK))
            .border_color(hsla(CHROME_BORDER))
            .text_size(px(14.0))
            .line_height(px(20.0))
            .text_color(hsla(WHITE))
            .whitespace_nowrap()
            .opacity(opacity)
            .children(parts.into_iter().map(|(s, bold)| {
                div()
                    .when(bold, |d| d.font_weight(FontWeight::BOLD))
                    .child(SharedString::from(s))
            }));
        Some(border_width(tip, 1.0).into_any_element())
    }

    /// §8 texts: "Dictate" + the hotkey in bold; "Press <fn> to finish and paste".
    fn tip_parts(&self, tip: Tip) -> TipText {
        let s = &self.model.strings;
        let key = self.model.hotkey.clone();
        let mut parts = match tip {
            Tip::Dictate => vec![(s.t("overlay.dictate"), false), (key, true)],
            Tip::FinishHint => {
                let (a, k, b) = s.split_key("overlay.pressToFinish", &key);
                vec![(a, false), (k, true), (b, false)]
            }
            Tip::Cancel => vec![(s.t("overlay.cancel"), false)],
            Tip::Stop => vec![(s.t("overlay.finishAndPaste"), false)],
            Tip::Move => vec![(s.t("overlay.moveHint"), false)],
        };
        parts.retain(|(text, _)| !text.is_empty());
        parts
    }

    fn render_drag(&mut self, window: &mut Window, cx: &mut App) -> Vec<AnyElement> {
        let model = &self.model;
        let dragging = model.drag == DragPhase::Dragging && model.full;
        let returning = model.drag == DragPhase::Returning;
        // §3.3: in 120 ms ease-in to 0.6, out 200 ms ease-out.
        let overlay_policy = if dragging {
            css(120, Easing::EaseIn)
        } else {
            css(200, Easing::EaseOut)
        };
        let overlay = self
            .overlay
            .sample(if dragging { 0.6 } else { 0.0 }, overlay_policy, window, cx)
            .value;
        let zone_policy = if dragging {
            instant()
        } else {
            css(200, Easing::EaseOut)
        };
        let zone_fade = self
            .zone_fade
            .sample(if dragging { 1.0 } else { 0.0 }, zone_policy, window, cx)
            .value;
        let mut layers = Vec::new();
        let highlights: Vec<f32> = Edge::ALL
            .iter()
            .zip(self.zones.iter())
            .map(|(edge, state)| {
                let on = dragging && model.drop_edge == *edge;
                state
                    .sample(
                        if on { 1.0 } else { 0.0 },
                        css(150, Easing::Ease),
                        window,
                        cx,
                    )
                    .value
            })
            .collect();
        let ghost_target = match model.drag {
            DragPhase::Returning => {
                let (x, y) = model.anchor(model.drop_edge);
                P(x, y)
            }
            _ => P(model.ghost.0, model.ghost.1),
        };
        let ghost_policy = if returning {
            css(
                300,
                Easing::CubicBezier {
                    x1: 0.2,
                    y1: 0.9,
                    x2: 0.3,
                    y2: 1.0,
                },
            )
        } else {
            instant()
        };
        let P(gx, gy) = self
            .ghost
            .sample(ghost_target, ghost_policy, window, cx)
            .value;

        if model.drag == DragPhase::Idle {
            return layers;
        }
        if model.full {
            layers.push(
                div()
                    .absolute()
                    .size_full()
                    .bg(hsla(alpha(DIM, overlay)))
                    .into_any_element(),
            );
            for (edge, hi) in Edge::ALL.iter().zip(highlights) {
                // §6.2: 40% white, 80% and scale 1.08 when nearest.
                let zone = model.zone_rect(*edge);
                let s = mix(1.0, 1.08, hi);
                let r = Rect::new(
                    zone.center().0 - zone.w * s / 2.0,
                    zone.center().1 - zone.h * s / 2.0,
                    zone.w * s,
                    zone.h * s,
                );
                layers.push(
                    div()
                        .absolute()
                        .left(px(r.x))
                        .top(px(r.y))
                        .w(px(r.w))
                        .h(px(r.h))
                        .rounded_full()
                        .bg(hsla(alpha(WHITE, mix(0.4, 0.8, hi))))
                        .opacity(zone_fade)
                        .into_any_element(),
                );
            }
        }
        let logo = div().relative().size(px(16.0)).children(
            [
                (2.0, 6.0, 4.0),
                (5.5, 3.0, 10.0),
                (9.0, 5.0, 6.0),
                (12.5, 7.0, 2.0),
            ]
            .map(|(x, y, h)| {
                div()
                    .absolute()
                    .left(px(x))
                    .top(px(y))
                    .w(px(2.0))
                    .h(px(h))
                    .rounded(px(1.0))
                    .bg(hsla(hex(0xf5f5f5)))
            }),
        );
        let ghost = div()
            .absolute()
            .left(px(gx - 15.0))
            .top(px(gy - 15.0))
            .size(px(30.0))
            .rounded_full()
            .bg(hsla(BLACK))
            .border_color(hsla(CHROME_BORDER))
            .shadow(vec![BoxShadow {
                color: hsla(alpha(BLACK, 0.4)),
                offset: point(px(0.0), px(2.0)),
                blur_radius: px(12.0),
                spread_radius: px(0.0),
                inset: false,
            }])
            .flex()
            .items_center()
            .justify_center()
            .child(logo);
        layers.push(border_width(ghost, 1.0).into_any_element());
        layers
    }

    fn render_hint(&self, now: Instant, window: &mut Window) -> Option<AnyElement> {
        let model = &self.model;
        if !(model.hint && model.hint_ready && model.full) {
            return None;
        }
        // ux-spec §3: 0 -> 0.8 in 0.3 s ease-in, out from 5.7 s over 0.3 s.
        let t = model.hint_shown_at.map_or(0.0, |s| (now - s).as_secs_f32());
        let opacity = if t < 0.3 {
            0.8 * Easing::EaseIn.sample(t / 0.3)
        } else if t < 5.7 {
            0.8
        } else {
            0.8 * (1.0 - Easing::EaseOut.sample(((t - 5.7) / 0.3).min(1.0)))
        };
        window.request_animation_frame();
        let hole = model.pill_rect().center();
        Some(
            canvas(
                |_, _, _| {},
                move |bounds, _, window, _| {
                    let o = bounds.origin;
                    let (w, h) = (f32::from(bounds.size.width), f32::from(bounds.size.height));
                    let mut b = PathBuilder::fill();
                    b.add_polygon(
                        &[
                            point(px(0.0), px(0.0)),
                            point(px(w), px(0.0)),
                            point(px(w), px(h)),
                            point(px(0.0), px(h)),
                        ]
                        .map(|p| p + o),
                        true,
                    );
                    let circle: Vec<_> = (0..96)
                        .map(|i| {
                            let a = i as f32 / 96.0 * TAU;
                            o + point(px(hole.0 + 180.0 * a.cos()), px(hole.1 + 180.0 * a.sin()))
                        })
                        .collect();
                    b.add_polygon(&circle, true);
                    if let Ok(path) = b.build() {
                        window.paint_path(path, hsla(alpha(DIM, opacity)));
                    }
                },
            )
            .absolute()
            .size_full()
            .into_any_element(),
        )
    }
}

impl Render for Pill {
    fn render(&mut self, window: &mut Window, cx: &mut Context<Self>) -> impl IntoElement {
        let now = cx.background_executor().now();
        let vp = window.viewport_size();
        self.model.viewport = (f32::from(vp.width), f32::from(vp.height));
        self.measure_toast(window);

        let this = cx.entity().downgrade();
        let listeners = canvas(
            |_, _, _| {},
            move |_, _, window, _| {
                let t = this.clone();
                window.on_mouse_event(move |e: &MouseDownEvent, phase, _, cx| {
                    if phase == DispatchPhase::Bubble {
                        let _ = t.update(cx, |pill, cx| pill.mouse_down(e, cx));
                    }
                });
                let t = this.clone();
                window.on_mouse_event(move |e: &MouseMoveEvent, phase, _, cx| {
                    if phase == DispatchPhase::Bubble {
                        let _ = t.update(cx, |pill, cx| pill.mouse_move(e, cx));
                    }
                });
                let t = this.clone();
                window.on_mouse_event(move |e: &MouseUpEvent, phase, _, cx| {
                    if phase == DispatchPhase::Bubble {
                        let _ = t.update(cx, |pill, cx| pill.mouse_up(e, cx));
                    }
                });
            },
        )
        .absolute()
        .size_full();

        let hint = self.render_hint(now, window);
        let drag = self.render_drag(window, cx);
        let pill = self.render_pill(now, window, cx);
        let toast = self.render_toast(now, window, cx);
        let tip = self.render_tip(window, cx);

        let mut root = div()
            .size_full()
            .relative()
            .font_family(".SystemUIFont")
            .child(listeners);
        if let Some(bg) = self.backdrop {
            root = root.bg(hsla(bg));
        }
        root.children(hint)
            .children(drag)
            .children(pill)
            .children(toast)
            .children(tip)
    }
}

// ---- helpers --------------------------------------------------------------------

/// The part of a card's text that is shaped and drawn: a transcript of any
/// length costs at most [`PREVIEW_CHARS`] of layout. Copy uses the full text.
fn preview(text: &str) -> &str {
    clip(text, PREVIEW_CHARS)
}

/// The paste card's text: bounded too, but longer, as it scrolls.
fn paste_text(text: &str) -> &str {
    clip(text, PASTE_CHARS)
}

fn clip(text: &str, chars: usize) -> &str {
    text.char_indices()
        .nth(chars)
        .map_or(text, |(at, _)| &text[..at])
}

/// A scrollbar thumb's top and length on a `track` showing `content` scrolled
/// by `scrolled`, all in px; at least 24 px long so it stays easy to see.
fn thumb(track: f32, content: f32, scrolled: f32) -> (f32, f32) {
    let len = (track * track / content.max(track)).max(24.0).min(track);
    let max = content - track;
    let at = if max > 0.0 {
        (scrolled / max).clamp(0.0, 1.0)
    } else {
        0.0
    };
    (at * (track - len), len)
}

fn pos(p: gpui_kit::Point<Pixels>) -> (f32, f32) {
    (f32::from(p.x), f32::from(p.y))
}

fn border_width<E: Styled>(mut el: E, w: f32) -> E {
    let b = &mut el.style().border_widths;
    let w = Some(px(w).into());
    (b.top, b.right, b.bottom, b.left) = (w, w, w, w);
    el
}

fn run(text: &str, weight: FontWeight) -> TextRun {
    TextRun {
        len: text.len(),
        font: gpui_kit::Font {
            weight,
            ..font(".SystemUIFont")
        },
        color: hsla(WHITE),
        background_color: None,
        underline: None,
        strikethrough: None,
    }
}

fn text_width(window: &Window, text: &str, size: f32, weight: FontWeight) -> f32 {
    let line = text.replace('\n', " ");
    let shaped =
        window
            .text_system()
            .shape_line(line.clone().into(), px(size), &[run(&line, weight)], None);
    f32::from(shaped.width)
}

fn text_lines(window: &Window, text: &str, size: f32, weight: FontWeight, wrap: f32) -> f32 {
    window
        .text_system()
        .shape_text(
            text.to_string().into(),
            px(size),
            &[run(text, weight)],
            Some(px(wrap)),
            None,
        )
        .map(|lines| {
            lines
                .iter()
                .map(|l| 1 + l.wrap_boundaries().len())
                .sum::<usize>() as f32
        })
        .unwrap_or(1.0)
        .max(1.0)
}

/// A square canvas of `size` points painted by `paint`.
fn icon(size: f32, paint: impl FnOnce(gpui_kit::Bounds<Pixels>, &mut Window) + 'static) -> Div {
    div().flex_none().size(px(size)).child(
        canvas(
            |_, _, _| {},
            move |bounds, _, window, _| paint(bounds, window),
        )
        .size_full(),
    )
}

fn stroke(width: f32) -> PathBuilder {
    PathBuilder::stroke(px(width)).with_style(PathStyle::Stroke(StrokeOptions {
        line_width: width,
        line_cap: LineCap::Round,
        ..Default::default()
    }))
}

fn at(b: gpui_kit::Bounds<Pixels>, x: f32, y: f32) -> gpui_kit::Point<Pixels> {
    b.origin + point(px(x), px(y))
}

/// Two strokes from (lo,lo) to (hi,hi) and across, as the 12 px cancel X.
fn paint_cross(
    b: gpui_kit::Bounds<Pixels>,
    window: &mut Window,
    lo: f32,
    hi: f32,
    width: f32,
    color: Hsla,
) {
    let mut p = stroke(width);
    p.move_to(at(b, lo, lo));
    p.line_to(at(b, hi, hi));
    p.move_to(at(b, hi, lo));
    p.line_to(at(b, lo, hi));
    if let Ok(path) = p.build() {
        window.paint_path(path, color);
    }
}

/// The 16 px mic glyph of the ready pill.
fn paint_mic(b: gpui_kit::Bounds<Pixels>, window: &mut Window) {
    let mut p = stroke(1.6);
    // The capsule: x 5.5..10.5, y 1.5..10, radius 2.5.
    let cap: Vec<_> = (0..=16)
        .map(|i| {
            let a = PI + PI * i as f32 / 16.0;
            at(b, 8.0 + 2.5 * a.cos(), 4.0 + 2.5 * a.sin())
        })
        .chain((0..=16).map(|i| {
            let a = PI * i as f32 / 16.0;
            at(b, 8.0 + 2.5 * a.cos(), 7.5 + 2.5 * a.sin())
        }))
        .collect();
    p.add_polygon(&cap, true);
    // The stand: a half circle under it, then the stem.
    let arc: Vec<_> = (0..=20)
        .map(|i| {
            let a = PI - PI * i as f32 / 20.0;
            at(b, 8.0 + 4.5 * a.cos(), 7.5 + 4.5 * a.sin())
        })
        .collect();
    p.add_polygon(&arc, false);
    p.move_to(at(b, 8.0, 12.0));
    p.line_to(at(b, 8.0, 14.5));
    if let Ok(path) = p.build() {
        window.paint_path(path, hsla(WHITE));
    }
}

/// §5.5: 8 bars of 2 x 5, 6 px out, fading 0.88 -> 0.15 over 1.1 s, bar 7 leading.
fn paint_spinner(b: gpui_kit::Bounds<Pixels>, window: &mut Window, t: f32) {
    for i in 0..8 {
        let angle = i as f32 * PI / 4.0;
        let progress = ((t + (7 - i) as f32 * 0.1375) / SPINNER_PERIOD).rem_euclid(1.0);
        let a = mix(0.88, 0.15, progress);
        let (s, c) = angle.sin_cos();
        // A 2 x 5 stadium (`rotate(45i deg) translate(0, -6px)`): caps of
        // radius 1 at y = ±1.5, moved 6 px up, then turned clockwise.
        let pts: Vec<_> = (0..=8)
            .map(|k| (PI + PI * k as f32 / 8.0, -1.5))
            .chain((0..=8).map(|k| (PI * k as f32 / 8.0, 1.5)))
            .map(|(ang, cap)| {
                let (x, y) = (ang.cos(), cap + ang.sin() - 6.0);
                (8.0 + x * c - y * s, 8.0 + x * s + y * c)
            })
            .map(|(x, y)| at(b, x, y))
            .collect();
        let mut p = PathBuilder::fill();
        p.add_polygon(&pts, true);
        if let Ok(path) = p.build() {
            window.paint_path(path, hsla(alpha(hex(0xa394c7), a)));
        }
    }
}

/// The paste card's close X inside its 8 s countdown ring (r 8.5, from 12 o'clock).
fn paint_close_ring(b: gpui_kit::Bounds<Pixels>, window: &mut Window, left: f32) {
    paint_cross(b, window, 7.0, 13.0, 1.5, hsla(alpha(WHITE, 0.7)));
    if left <= 0.0 {
        return;
    }
    let steps = (64.0 * left).ceil().max(2.0) as usize;
    let pts: Vec<_> = (0..=steps)
        .map(|i| {
            let a = -PI / 2.0 + TAU * left * i as f32 / steps as f32;
            at(b, 10.0 + 8.5 * a.cos(), 10.0 + 8.5 * a.sin())
        })
        .collect();
    let mut p = PathBuilder::stroke(px(1.5));
    p.add_polygon(&pts, left >= 1.0);
    if let Ok(path) = p.build() {
        window.paint_path(path, hsla(alpha(WHITE, 0.35)));
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn scrollbar_thumb_spans_the_track() {
        // 9 of 18 lines shown: half the track, from the top to the bottom.
        assert_eq!(thumb(180.0, 360.0, 0.0), (0.0, 90.0));
        assert_eq!(thumb(180.0, 360.0, 180.0), (90.0, 90.0));
        assert_eq!(thumb(180.0, 360.0, 999.0), (90.0, 90.0));
        // Very long text keeps a 24 px thumb; text that fits fills the track.
        assert_eq!(thumb(180.0, 18_000.0, 0.0).1, 24.0);
        assert_eq!(thumb(180.0, 100.0, 0.0), (0.0, 180.0));
    }

    #[test]
    fn bulge_matches_flow_values() {
        let v: Vec<f32> = (0..BARS)
            .map(|i| (bulge(i) * 1000.0).round() / 1000.0)
            .collect();
        assert_eq!(
            v,
            [
                0.578, 0.745, 0.87, 0.953, 0.995, 0.995, 0.953, 0.87, 0.745, 0.578
            ]
        );
    }

    #[test]
    fn ripple_delays_and_keyframes() {
        assert_eq!(bar_delay(4), 0.4);
        assert!((bar_delay(5) + 0.5).abs() < 1e-6);
        assert_eq!(wave_keyframe(0.0), 1.0);
        assert!((wave_keyframe(0.4) - 1.5).abs() < 1e-6);
        assert!((wave_keyframe(0.9) - 1.3).abs() < 1e-6);
        // A positive delay holds the bar flat until it starts.
        assert_eq!(bar_scale(3, 0.1, 1.0, true), None);
        assert!(bar_scale(7, 0.0, 1.0, true).is_some());
        assert_eq!(bar_scale(4, 0.0, 2.0, false), Some(2.0 * bulge(4)));
    }

    #[test]
    fn morph_curve_has_no_overshoot() {
        let e = morph_ease();
        let mut last = 0.0;
        for i in 0..=100 {
            let v = e.sample(i as f32 / 100.0);
            assert!(v >= last && v <= 1.0);
            last = v;
        }
        assert_eq!(last, 1.0);
    }

    #[test]
    fn previews_are_bounded_on_a_char_boundary() {
        assert_eq!(preview("salom"), "salom");
        let long = "oʻ".repeat(PREVIEW_CHARS);
        assert_eq!(preview(&long).chars().count(), PREVIEW_CHARS);
    }

    #[test]
    fn colours_mix_premultiplied() {
        let mid = mix_color(RESTING_BORDER, CHROME_BORDER, 0.5);
        assert!((mid[3] - 0.75).abs() < 1e-6);
        let expected = (0.5 + 0x30 as f32 / 255.0) / 2.0 / 0.75;
        assert!((mid[0] - expected).abs() < 1e-5);
    }
}
