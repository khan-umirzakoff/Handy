//! The pill's state machine and geometry, with no GPUI in it, so every timer
//! and transition is testable with explicit instants. It ports
//! `desktop/src/overlay/Bar.tsx`; section numbers (§n) are those of
//! `research/flow-pill-motion.md`, as in Bar.tsx.
//!
//! Coordinates are the window's: logical points, origin top-left. While the
//! window covers the display (drag, move hint) the island keeps its docked
//! spot by stepping in by the work-area insets.

use std::time::{Duration, Instant};

use crate::i18n::Strings;
use crate::protocol::{Edge, In, Out, Style, Theme};

const fn ms(n: u64) -> Duration {
    Duration::from_millis(n)
}

pub const PILL_DUR: Duration = ms(100); // §3.2
pub const HOVER_LOCK: Duration = ms(100); // §4.2
pub const TIP_AFTER_READY: Duration = ms(150);
pub const TIP_ON_TARGET: Duration = ms(50);
const DRAG_THRESHOLD_SQ: f32 = 25.0; // §6.1: 5 px
/// Bar.tsx waits two animation frames before growing the window.
pub const TWO_FRAMES: Duration = ms(33);
pub const DOCK_DELAY: Duration = ms(300); // §6.3 step 7
pub const MOVE_HINT: Duration = ms(6000); // ux-spec §3, Flow `zb`
pub const MORPH: Duration = ms(420); // §7.2
const EXIT_TO_COLLAPSE: Duration = ms(100);
const EXIT_TOTAL: Duration = ms(520);
const REPLACE: Duration = ms(120);
pub const PASTE_CARD: Duration = ms(8000); // void-dictation card
const COPIED_CLOSE: Duration = ms(1200);
pub const READY_HIT_PAD: f32 = 12.0; // §1.1 layer 8
/// Our addition: a click whose dictation never starts must not leave the
/// local hands-free look on screen.
const CLICK_START_TIMEOUT: Duration = ms(1500);

pub const STAGE_BOTTOM: (f32, f32) = (512.0, 614.0); // §1.1 layer 0
pub const STAGE_SIDE_WIDTH: f32 = 490.0;
pub const STAGE_SIDE_MAX_HEIGHT: f32 = 1144.0;

/// The stage for `edge` on a work area `work_height` points tall.
pub fn stage_size(edge: Edge, work_height: f32) -> (f32, f32) {
    match edge {
        Edge::Bottom => STAGE_BOTTOM,
        _ => (STAGE_SIDE_WIDTH, work_height.min(STAGE_SIDE_MAX_HEIGHT)),
    }
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum BarState {
    Resting,
    Ready,
    Ptt,
    Popo,
    Processing,
    Error,
}

/// `fromNative` of Bar.tsx: the card states keep whatever the bar shows.
pub fn from_native(state: &str) -> Option<BarState> {
    Some(match state {
        "resting" => BarState::Resting,
        "recording-ptt" => BarState::Ptt,
        "recording-toggle" | "streaming" => BarState::Popo,
        "transcribing" | "processing" => BarState::Processing,
        "error" => BarState::Error,
        _ => return None,
    })
}

#[derive(Clone, Copy, Debug, Default, PartialEq)]
pub struct Rect {
    pub x: f32,
    pub y: f32,
    pub w: f32,
    pub h: f32,
}

impl Rect {
    pub const fn new(x: f32, y: f32, w: f32, h: f32) -> Self {
        Self { x, y, w, h }
    }
    /// Half-open, like the old `CatchRect::contains`.
    pub fn contains(&self, (px, py): (f32, f32)) -> bool {
        px >= self.x && py >= self.y && px < self.x + self.w && py < self.y + self.h
    }
    pub fn center(&self) -> (f32, f32) {
        (self.x + self.w / 2.0, self.y + self.h / 2.0)
    }
    pub fn inflate(&self, dx: f32, dy: f32) -> Rect {
        Rect::new(
            self.x - dx,
            self.y - dy,
            self.w + 2.0 * dx,
            self.h + 2.0 * dy,
        )
    }
    fn centered(c: (f32, f32), w: f32, h: f32) -> Rect {
        Rect::new(c.0 - w / 2.0, c.1 - h / 2.0, w, h)
    }
}

/// Work-area insets of the display, so the island and zones clear the Dock
/// and the menu bar (Flow's `SetDragOverlay` insets).
#[derive(Clone, Copy, Debug, Default, PartialEq)]
pub struct Insets {
    pub top: f32,
    pub bottom: f32,
    pub left: f32,
    pub right: f32,
}

/// Straight sRGB with alpha, 0..1, interpolated per channel like CSS.
pub type Rgba = [f32; 4];

pub const fn hex(rgb: u32) -> Rgba {
    [
        ((rgb >> 16) & 0xff) as f32 / 255.0,
        ((rgb >> 8) & 0xff) as f32 / 255.0,
        (rgb & 0xff) as f32 / 255.0,
        1.0,
    ]
}
pub const fn alpha(c: Rgba, a: f32) -> Rgba {
    [c[0], c[1], c[2], a]
}

pub const BLACK: Rgba = hex(0x000000);
pub const WHITE: Rgba = hex(0xffffff);
pub const CHROME_BORDER: Rgba = hex(0x30302f); // --vast-900
pub const HOVER_BG: Rgba = hex(0x30302f);
pub const HOVER_BORDER: Rgba = hex(0x5b5b59); // --vast-700
pub const ERROR: Rgba = hex(0xee6a6a); // --destructive-500
pub const DIM: Rgba = hex(0x1a1a1a); // --vast-950
pub const MUTED_TEXT: Rgba = hex(0xb3b2ad);
pub const RESTING_BG: Rgba = alpha(BLACK, 0.5);
pub const RESTING_BORDER: Rgba = alpha(WHITE, 0.5);

/// Everything the one 100 ms pill transition moves (§2.1, `transition: all`).
/// Lengths are along the bar's axis (`len`, the width at the bottom) and
/// across it (`thick`); a side edge transposes them.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Look {
    pub len: f32,
    pub thick: f32,
    pub pad_main: f32,
    pub pad_cross: f32,
    pub gap: f32,
    pub radius: f32,
    pub border_w: f32,
    pub bg: Rgba,
    pub border: Rgba,
    /// The hands-free buttons grow 0 -> 18 (§2.3).
    pub btn: f32,
    pub wave_len: f32,
    pub wave_thick: f32,
    pub wave_pad_main: f32,
    pub wave_pad_cross: f32,
    pub wave_gap: f32,
    pub wave_opacity: f32,
}

/// 10 bars of 2 px, 2 px apart, inside 4 px of padding (§5.1).
const WAVE_LEN: f32 = 10.0 * 2.0 + 9.0 * 2.0 + 8.0;

impl Look {
    pub fn target(state: BarState, edge: Edge, hover: bool) -> Look {
        let chrome = |len: f32| Look {
            len,
            thick: 30.0,
            pad_main: 0.0,
            pad_cross: 0.0,
            gap: 4.0,
            radius: 22.5,
            border_w: 1.0,
            bg: BLACK,
            border: CHROME_BORDER,
            btn: 0.0,
            wave_len: WAVE_LEN,
            wave_thick: 18.0,
            wave_pad_main: 4.0,
            wave_pad_cross: 8.0,
            wave_gap: 2.0,
            wave_opacity: 1.0,
        };
        let mut look = match state {
            BarState::Resting => Look {
                len: 40.0,
                thick: 8.0,
                radius: 6.0,
                bg: RESTING_BG,
                border: RESTING_BORDER,
                wave_len: 13.0,
                wave_thick: 5.0,
                wave_pad_main: 1.0,
                wave_pad_cross: 2.0,
                wave_gap: if edge.is_side() { 0.5 } else { 2.0 },
                wave_opacity: 0.0,
                ..chrome(40.0)
            },
            BarState::Ready => Look {
                wave_len: 16.0,
                wave_thick: 16.0,
                wave_pad_main: 0.0,
                wave_pad_cross: 0.0,
                ..chrome(50.0)
            },
            BarState::Ptt => chrome(73.0),
            BarState::Popo => Look {
                pad_main: 6.0,
                btn: 18.0,
                ..chrome(102.5)
            },
            BarState::Processing => Look {
                pad_main: 12.0,
                pad_cross: 6.0,
                gap: 6.0,
                ..chrome(98.0)
            },
            BarState::Error => Look {
                pad_main: 6.0,
                pad_cross: 6.0,
                gap: 2.0,
                border_w: 1.5,
                border: ERROR,
                ..chrome(91.0)
            },
        };
        if hover && matches!(state, BarState::Ready | BarState::Ptt | BarState::Popo) {
            look.bg = HOVER_BG;
            look.border = HOVER_BORDER;
        }
        look
    }
}

#[derive(Clone, Debug, PartialEq)]
pub enum ToastKind {
    Notice { title: String, body: String },
    Paste { text: String },
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Stage {
    None,
    Preparing,
    Entering,
    Visible,
    Exiting,
    Collapsing,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Tip {
    Dictate,
    FinishHint,
    Cancel,
    Stop,
    Move,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum DragPhase {
    Idle,
    Dragging,
    Returning,
}

/// What the pointer is over.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Target {
    None,
    HotArea,
    Bubble,
    Cancel,
    Stop,
    Card,
    CardClose,
    CardCopy,
}

impl Target {
    fn on_pill(self) -> bool {
        matches!(self, Target::Bubble | Target::Cancel | Target::Stop)
    }
}

#[derive(Clone, Debug, PartialEq)]
enum Timer {
    HoverUnlock,
    ShowTip(Tip),
    ClickStart,
    ToastEnter,
    ToastVisible,
    ToastReplace,
    ToastCollapse,
    ToastTeardown,
    CopiedClose,
    DragGrow,
    DockFinish(Edge),
    HintGrow,
    HintEnd,
}

impl Timer {
    fn is_toast(&self) -> bool {
        matches!(
            self,
            Timer::ToastEnter
                | Timer::ToastVisible
                | Timer::ToastReplace
                | Timer::ToastCollapse
                | Timer::ToastTeardown
                | Timer::CopiedClose
        )
    }
}

/// What the native side must do; the view drains these after every call.
#[derive(Clone, Debug, PartialEq)]
pub enum Effect {
    Send(Out),
    /// Size the window to the stage for the current edge on the display
    /// under the cursor, then call [`Model::on_stage`].
    Stage,
    /// Grow the window to the display under the cursor, then call
    /// [`Model::on_full_display`].
    FullDisplay,
    Copy(String),
    /// A temporary Esc key monitor, only while dragging.
    EscMonitor(bool),
    Show(bool),
    Quit,
}

pub struct Model {
    pub edge: Edge,
    pub style: Style,
    pub theme: Theme,
    pub strings: Strings,
    pub hotkey: String,
    pub onboarded: bool,
    pub enabled: bool,
    native: BarState,
    pub mic_active: bool,
    pub level_target: f32,

    raw_hover: bool,
    hovered: bool,
    hover_locked_until: Option<Instant>,
    pub pointer: Option<(f32, f32)>,
    pub target: Target,
    pub tip: Option<Tip>,

    pub toast: Option<ToastKind>,
    /// Bumped whenever the toast's content changes, so the view re-measures.
    pub toast_gen: u64,
    pending_toast: Option<ToastKind>,
    pub stage: Stage,
    pub show_content: bool,
    /// The content box the view measured (Bar.tsx `box`).
    pub toast_size: Option<(f32, f32)>,
    pub copy_button_width: f32,
    pub copied: bool,
    pub toast_hovered: bool,
    paste_remaining: Duration,
    paste_since: Option<Instant>,

    pub drag: DragPhase,
    pub full: bool,
    pub insets: Insets,
    pub drop_edge: Edge,
    pub ghost: (f32, f32),
    drag_origin: Option<(f32, f32)>,
    pub armed: bool,
    press_target: Target,
    press_dragged: bool,

    pub hint: bool,
    pub hint_ready: bool,
    pub hint_shown_at: Option<Instant>,

    pub viewport: (f32, f32),
    last_state: BarState,
    timers: Vec<(Instant, Timer)>,
    effects: Vec<Effect>,
}

impl Model {
    pub fn new() -> Self {
        Self {
            edge: Edge::Bottom,
            style: Style::Minimal,
            theme: Theme::System,
            strings: Strings::new("en"),
            hotkey: String::new(),
            onboarded: true,
            // Hidden until `hello` says how to show it.
            enabled: false,
            native: BarState::Resting,
            mic_active: false,
            level_target: 0.0,
            raw_hover: false,
            hovered: false,
            hover_locked_until: None,
            pointer: None,
            target: Target::None,
            tip: None,
            toast: None,
            toast_gen: 0,
            pending_toast: None,
            stage: Stage::None,
            show_content: false,
            toast_size: None,
            copy_button_width: 0.0,
            copied: false,
            toast_hovered: false,
            paste_remaining: PASTE_CARD,
            paste_since: None,
            drag: DragPhase::Idle,
            full: false,
            insets: Insets::default(),
            drop_edge: Edge::Bottom,
            ghost: (-100.0, -100.0),
            drag_origin: None,
            armed: false,
            press_target: Target::None,
            press_dragged: false,
            hint: false,
            hint_ready: false,
            hint_shown_at: None,
            viewport: STAGE_BOTTOM,
            last_state: BarState::Resting,
            timers: Vec::new(),
            effects: Vec::new(),
        }
    }

    pub fn take_effects(&mut self) -> Vec<Effect> {
        std::mem::take(&mut self.effects)
    }

    fn send(&mut self, out: Out) {
        self.effects.push(Effect::Send(out));
    }

    // ---- derived state ------------------------------------------------------

    pub fn state(&self) -> BarState {
        if self.native == BarState::Resting && self.hovered {
            BarState::Ready
        } else {
            self.native
        }
    }

    pub fn toast_active(&self) -> bool {
        self.stage != Stage::None
    }

    pub fn wave_live(&self) -> bool {
        self.mic_active && matches!(self.state(), BarState::Ptt | BarState::Popo)
    }

    pub fn look(&self) -> Look {
        Look::target(self.state(), self.edge, self.target.on_pill())
    }

    /// The real bar is hidden while a drag or a growing hint holds the window.
    pub fn island_hidden(&self) -> bool {
        self.drag != DragPhase::Idle || (self.hint && !(self.hint_ready && self.full))
    }

    /// Fraction of the paste card's countdown left (the ring), 1 before it runs.
    pub fn paste_left(&self, now: Instant) -> f32 {
        let left = match self.paste_since {
            Some(since) => self.paste_remaining.saturating_sub(now - since),
            None => self.paste_remaining,
        };
        left.as_secs_f32() / PASTE_CARD.as_secs_f32()
    }

    pub fn paste_running(&self) -> bool {
        self.paste_since.is_some()
    }

    // ---- geometry -----------------------------------------------------------

    fn mid(&self) -> (f32, f32) {
        let (w, h) = self.viewport;
        let i = self.insets;
        (
            w / 2.0 - (i.right - i.left) / 2.0,
            h / 2.0 + (i.top - i.bottom) / 2.0,
        )
    }

    /// The pill of `len` x `thick`: bottom-centred 14 px up (hover-area
    /// margin 8 plus hot-area padding 6), or 6 px in from a side.
    pub fn pill_rect_for(&self, len: f32, thick: f32) -> Rect {
        let (w, h) = self.viewport;
        let (cx, cy) = self.mid();
        let i = self.insets;
        match self.edge {
            Edge::Bottom => Rect::new(cx - len / 2.0, h - i.bottom - 14.0 - thick, len, thick),
            Edge::Left => Rect::new(i.left + 6.0, cy - len / 2.0, thick, len),
            Edge::Right => Rect::new(w - i.right - 6.0 - thick, cy - len / 2.0, thick, len),
        }
    }

    pub fn pill_rect(&self) -> Rect {
        let look = self.look();
        self.pill_rect_for(look.len, look.thick)
    }

    /// The hot area (pill plus its padding), 12 px larger while ready.
    pub fn hot_rect(&self) -> Rect {
        let pill = self.pill_rect();
        let pad = if self.state() == BarState::Ready {
            READY_HIT_PAD
        } else {
            0.0
        };
        let (px, py) = if self.edge.is_side() {
            (6.0, 6.0)
        } else {
            (10.0, 6.0)
        };
        pill.inflate(px + pad, py + pad)
    }

    /// Cancel and stop in the hands-free pill: 18 px, centred 36 px either
    /// side of the middle (`0 6px` padding, 4 px gaps around the 46 px wave).
    pub fn button_rects(&self) -> (Rect, Rect) {
        let (cx, cy) = self.pill_rect().center();
        let (dx, dy) = if self.edge.is_side() {
            (0.0, 36.0)
        } else {
            (36.0, 0.0)
        };
        (
            Rect::centered((cx - dx, cy - dy), 18.0, 18.0),
            Rect::centered((cx + dx, cy + dy), 18.0, 18.0),
        )
    }

    /// The morph box of outer size `w` x `h` in the notification layer: 14 px
    /// up from the bottom, or 14 px in from a side (§1.1 layer 6b).
    pub fn card_rect_for(&self, w: f32, h: f32) -> Rect {
        let (vw, vh) = self.viewport;
        let (cx, cy) = self.mid();
        let i = self.insets;
        match self.edge {
            Edge::Bottom => Rect::new(cx - w / 2.0, vh - i.bottom - 14.0 - h, w, h),
            Edge::Left => Rect::new(i.left + 14.0, cy - h / 2.0, w, h),
            Edge::Right => Rect::new(vw - i.right - 14.0 - w, cy - h / 2.0, w, h),
        }
    }

    /// The open card (content plus its 1 px border), once measured.
    pub fn card_rect(&self) -> Option<Rect> {
        let (w, h) = self.toast_size?;
        self.toast_active()
            .then(|| self.card_rect_for(w + 2.0, h + 2.0))
    }

    /// The paste card's close button and Copy button.
    pub fn card_buttons(&self) -> Option<(Rect, Rect)> {
        let card = self.card_rect()?;
        let (x, y) = (card.x + 13.0, card.y + 13.0);
        let inner_w = card.w - 26.0;
        let close = Rect::new(x + inner_w - 20.0, y, 20.0, 20.0);
        let bw = self.copy_button_width;
        let copy = Rect::new(x + inner_w - bw, card.y + card.h - 13.0 - 28.0, bw, 28.0);
        Some((close, copy))
    }

    /// Where the ghost docks (§6.1 anchors).
    pub fn anchor(&self, edge: Edge) -> (f32, f32) {
        let (w, h) = self.viewport;
        let i = self.insets;
        let mid_y = (h + i.top - i.bottom) / 2.0;
        match edge {
            Edge::Left => (i.left + 18.0, mid_y),
            Edge::Right => (w - i.right - 18.0, mid_y),
            Edge::Bottom => (w / 2.0 - (i.right - i.left) / 2.0, h - i.bottom - 23.0),
        }
    }

    /// Squared distance to each anchor, the smallest wins, ties keep bottom.
    pub fn nearest_edge(&self, (x, y): (f32, f32)) -> Edge {
        let d = |e: Edge| {
            let (ax, ay) = self.anchor(e);
            (ax - x).powi(2) + (ay - y).powi(2)
        };
        Edge::ALL.into_iter().fold(
            Edge::Bottom,
            |best, e| if d(e) < d(best) { e } else { best },
        )
    }

    /// A drop zone at rest size (§6.2): 124 x 86 at the bottom, 86 x 124 on
    /// a side, 10 px in from the work area.
    pub fn zone_rect(&self, edge: Edge) -> Rect {
        let (w, h) = self.viewport;
        let (cx, cy) = self.mid();
        let i = self.insets;
        match edge {
            Edge::Bottom => Rect::new(cx - 62.0, h - i.bottom - 10.0 - 86.0, 124.0, 86.0),
            Edge::Left => Rect::new(i.left + 10.0, cy - 62.0, 86.0, 124.0),
            Edge::Right => Rect::new(w - i.right - 10.0 - 86.0, cy - 62.0, 86.0, 124.0),
        }
    }

    /// The rectangles that take the mouse; elsewhere clicks fall through.
    pub fn catch_rects(&self) -> Vec<Rect> {
        if !self.enabled {
            return Vec::new();
        }
        if self.drag != DragPhase::Idle || self.armed || self.hint {
            return vec![Rect::new(0.0, 0.0, self.viewport.0, self.viewport.1)];
        }
        if self.toast_active() {
            self.card_rect().into_iter().collect()
        } else {
            vec![self.hot_rect()]
        }
    }

    pub fn target_at(&self, p: (f32, f32)) -> Target {
        if !self.enabled || self.drag != DragPhase::Idle {
            return Target::None;
        }
        if self.toast_active() {
            let Some(card) = self.card_rect() else {
                return Target::None;
            };
            if !card.contains(p) {
                return Target::None;
            }
            if matches!(self.toast, Some(ToastKind::Paste { .. }))
                && let Some((close, copy)) = self.card_buttons()
            {
                if close.contains(p) {
                    return Target::CardClose;
                }
                if copy.contains(p) {
                    return Target::CardCopy;
                }
            }
            return Target::Card;
        }
        if self.island_hidden() {
            return Target::None;
        }
        if self.pill_rect().contains(p) {
            if self.state() == BarState::Popo {
                let (cancel, stop) = self.button_rects();
                if cancel.contains(p) {
                    return Target::Cancel;
                }
                if stop.contains(p) {
                    return Target::Stop;
                }
            }
            return Target::Bubble;
        }
        if self.hot_rect().contains(p) {
            return Target::HotArea;
        }
        Target::None
    }

    /// Where the tooltip points: the pill, or a hands-free button.
    pub fn tip_anchor(&self, tip: Tip) -> (Rect, f32) {
        let (cancel, stop) = self.button_rects();
        match tip {
            Tip::Move => (self.pill_rect(), 12.0),
            Tip::Dictate | Tip::FinishHint => (self.pill_rect(), 4.0),
            Tip::Cancel => (cancel, 10.0),
            Tip::Stop => (stop, 10.0),
        }
    }

    // ---- timers ---------------------------------------------------------------

    fn after(&mut self, now: Instant, delay: Duration, timer: Timer) {
        self.timers.push((now + delay, timer));
    }

    fn cancel(&mut self, pred: impl Fn(&Timer) -> bool) {
        self.timers.retain(|(_, t)| !pred(t));
    }

    fn paste_deadline(&self) -> Option<Instant> {
        self.paste_since.map(|since| since + self.paste_remaining)
    }

    pub fn next_deadline(&self) -> Option<Instant> {
        self.timers
            .iter()
            .map(|(at, _)| *at)
            .chain(self.paste_deadline())
            .min()
    }

    /// Fires every timer that is due, earliest first.
    pub fn tick(&mut self, now: Instant) {
        loop {
            let due = self
                .timers
                .iter()
                .enumerate()
                .filter(|(_, (at, _))| *at <= now)
                .min_by_key(|(_, (at, _))| *at)
                .map(|(ix, _)| ix);
            let Some(ix) = due else { break };
            let (at, timer) = self.timers.remove(ix);
            self.fire(now, at, timer);
        }
        if self.paste_deadline().is_some_and(|at| at <= now) {
            self.paste_since = None;
            self.dismiss_toast(now);
        }
    }

    /// Runs `timer`, due `at`. Follow-up timers chain from `at`, as they
    /// would have had it fired on time.
    fn fire(&mut self, now: Instant, at: Instant, timer: Timer) {
        match timer {
            Timer::HoverUnlock => self.apply_hover(at),
            Timer::ShowTip(tip) => self.tip = Some(tip),
            Timer::ClickStart => {
                if self.native == BarState::Popo {
                    self.native = BarState::Resting;
                }
            }
            Timer::ToastEnter => {
                if self.stage == Stage::Preparing {
                    if self.toast_size.is_none() {
                        // Not measured yet: wait another frame.
                        self.after(now.max(at), ms(16), Timer::ToastEnter);
                    } else {
                        self.stage = Stage::Entering;
                        self.after(at, MORPH, Timer::ToastVisible);
                    }
                }
            }
            Timer::ToastVisible => {
                self.stage = Stage::Visible;
                self.show_content = true;
                self.start_paste_countdown(at);
            }
            Timer::ToastReplace => {
                if let Some(next) = self.pending_toast.take() {
                    self.toast = Some(next);
                    self.toast_gen += 1;
                    self.toast_size = None;
                    self.show_content = true;
                    self.start_paste_countdown(at);
                }
            }
            Timer::ToastCollapse => self.stage = Stage::Collapsing,
            Timer::ToastTeardown => {
                self.stage = Stage::None;
                self.toast = None;
                self.toast_size = None;
                self.toast_hovered = false;
            }
            Timer::CopiedClose => self.dismiss_toast(at),
            Timer::DragGrow => {
                if self.drag == DragPhase::Dragging {
                    self.effects.push(Effect::FullDisplay);
                }
            }
            Timer::DockFinish(edge) => self.finish_dock(edge),
            Timer::HintGrow => {
                if self.hint {
                    self.effects.push(Effect::FullDisplay);
                }
            }
            Timer::HintEnd => self.end_hint(at, true, None),
        }
        self.sync_state(at);
    }

    // ---- messages from the parent ------------------------------------------

    pub fn handle(&mut self, now: Instant, msg: In) {
        match msg {
            In::Hello {
                edge,
                style,
                theme,
                locale,
                hotkey,
                onboarded,
                ..
            } => {
                self.edge = edge;
                self.theme = theme;
                self.strings = Strings::new(&locale);
                self.hotkey = hotkey;
                self.onboarded = onboarded;
                // Placed before it shows, so it never flashes at the origin.
                self.place();
                self.set_style(now, style);
            }
            In::State { state } => {
                self.cancel(|t| *t == Timer::ClickStart);
                self.set_enabled(now, self.style != Style::None);
                if let Some(next) = from_native(&state) {
                    self.apply_native(now, next);
                }
                // The window is re-laid on the display under the cursor, which
                // also ends a hint (Bar.tsx: the resize ends it).
                self.end_hint(now, false, None);
                self.place();
            }
            In::Level { level, speech } => {
                if matches!(self.native, BarState::Ptt | BarState::Popo) {
                    self.mic_active = speech;
                    self.level_target = if speech { level.clamp(0.0, 1.0) } else { 0.0 };
                }
            }
            In::RecordingReady | In::Unknown => {}
            In::StreamPhase { phase } => {
                if phase == "working" {
                    self.apply_native(now, BarState::Processing);
                }
            }
            In::Notice { code, detail } => {
                let (title, body) = self.strings.notice(&code, detail.as_deref());
                self.open_toast(now, ToastKind::Notice { title, body });
            }
            In::PasteRecovery { text } => {
                self.copied = false;
                self.open_toast(now, ToastKind::Paste { text });
            }
            In::Edge { edge } => {
                self.edge = edge;
                self.end_hint(now, false, None);
                self.place();
            }
            In::Settings {
                style,
                theme,
                locale,
                hotkey,
            } => {
                if let Some(theme) = theme {
                    self.theme = theme;
                }
                if let Some(locale) = locale {
                    self.strings = Strings::new(&locale);
                }
                if let Some(hotkey) = hotkey {
                    self.hotkey = hotkey;
                }
                if let Some(style) = style {
                    self.set_style(now, style);
                }
            }
            In::MoveHint => self.start_hint(now),
            In::Hide => self.set_enabled(now, false),
            In::Show => {
                self.set_enabled(now, true);
                self.place();
            }
            In::Quit => self.effects.push(Effect::Quit),
        }
        self.sync_state(now);
    }

    fn set_style(&mut self, now: Instant, style: Style) {
        self.style = style;
        self.set_enabled(now, style != Style::None);
    }

    fn set_enabled(&mut self, now: Instant, enabled: bool) {
        if enabled == self.enabled {
            return;
        }
        self.enabled = enabled;
        if !enabled {
            // A hidden bar must never hold the display.
            self.end_hint(now, false, None);
            self.cancel_drag();
            self.hide_tip();
        }
        self.effects.push(Effect::Show(enabled));
    }

    /// Re-lay the stage, unless a drag owns the window.
    fn place(&mut self) {
        if self.drag == DragPhase::Idle {
            self.effects.push(Effect::Stage);
        }
    }

    fn apply_native(&mut self, now: Instant, next: BarState) {
        let was_live = matches!(self.native, BarState::Ptt | BarState::Popo);
        if matches!(next, BarState::Ptt | BarState::Popo) {
            if !was_live {
                self.mic_active = false;
            }
        } else {
            self.mic_active = false;
            self.level_target = 0.0;
        }
        self.native = next;
        // Every session state replaces a card, so a new take never sits under an old one.
        self.close_toast(now);
        if next != BarState::Resting {
            self.end_hint(now, true, None);
        }
    }

    /// Bar.tsx's `useEffect([state])`: only the transition schedules the tip.
    fn sync_state(&mut self, now: Instant) {
        let state = self.state();
        if state == self.last_state {
            return;
        }
        self.last_state = state;
        match state {
            BarState::Ready => self.show_tip_soon(now, Tip::Dictate, TIP_AFTER_READY),
            BarState::Resting | BarState::Processing | BarState::Error => self.hide_tip(),
            BarState::Ptt | BarState::Popo => {}
        }
    }

    // ---- native placement answers -------------------------------------------

    /// The window now holds the stage, `size` points.
    pub fn on_stage(&mut self, size: (f32, f32)) {
        self.viewport = size;
        self.full = false;
        self.insets = Insets::default();
    }

    /// The window now covers the display; `cursor` is in its coordinates.
    pub fn on_full_display(
        &mut self,
        now: Instant,
        size: (f32, f32),
        insets: Insets,
        cursor: Option<(f32, f32)>,
    ) {
        self.viewport = size;
        self.insets = insets;
        self.full = true;
        if self.drag == DragPhase::Dragging {
            if let Some(p) = cursor {
                self.ghost = p;
                self.drop_edge = self.nearest_edge(p);
            }
        } else if self.hint {
            self.hint_ready = true;
            self.hint_shown_at = Some(now);
            self.tip = Some(Tip::Move);
            // The Hub marks the one-time hint seen only once it really showed.
            self.send(Out::HintSeen);
        } else {
            // Ended while the window was growing: shrink back.
            self.effects.push(Effect::Stage);
        }
    }

    // ---- pointer ----------------------------------------------------------------

    /// The 16 ms hit-test sample. Returns whether the window takes the mouse.
    pub fn pointer_at(&mut self, now: Instant, p: Option<(f32, f32)>, button_down: bool) -> bool {
        self.pointer = p;
        if self.armed && !button_down {
            // The release was lost (it happened off the window): end the press
            // here, or the whole-window catch rect keeps swallowing clicks.
            self.mouse_up(now, p);
        } else if self.armed
            && let Some(p) = p
        {
            self.mouse_move(now, p);
        }
        let accept = p.is_some_and(|p| self.catch_rects().iter().any(|r| r.contains(p)));

        // Enter events see the state from before this hover change, as the
        // DOM's mouseenter handlers did.
        let target = p.map_or(Target::None, |p| self.target_at(p));
        if target != self.target {
            let old = std::mem::replace(&mut self.target, target);
            self.on_target_change(now, old, target);
        }
        // The hint catches the whole display, so pointer hover means nothing then.
        if !self.hint {
            let in_hot = !self.toast_active()
                && !self.island_hidden()
                && p.is_some_and(|p| self.hot_rect().contains(p));
            self.set_raw_hover(now, in_hot);
        }
        let on_card = self.toast_active()
            && p.is_some_and(|p| self.card_rect().is_some_and(|r| r.contains(p)));
        if on_card != self.toast_hovered {
            self.set_toast_hovered(now, on_card);
        }
        self.sync_state(now);
        accept
    }

    /// §4.3: the first hover change applies at once; later ones within the
    /// 100 ms lock apply when it ends.
    fn set_raw_hover(&mut self, now: Instant, raw: bool) {
        if raw == self.raw_hover {
            return;
        }
        self.raw_hover = raw;
        self.cancel(|t| *t == Timer::HoverUnlock);
        match self.hover_locked_until {
            Some(until) if until > now => self.timers.push((until, Timer::HoverUnlock)),
            _ => self.apply_hover(now),
        }
    }

    fn apply_hover(&mut self, now: Instant) {
        self.hovered = self.raw_hover;
        self.hover_locked_until = Some(now + HOVER_LOCK);
    }

    fn on_target_change(&mut self, now: Instant, old: Target, new: Target) {
        if new.on_pill() && !old.on_pill() {
            if self.hint {
                self.end_hint(now, true, Some(true));
                return;
            }
            match self.state() {
                BarState::Ready => self.show_tip_soon(now, Tip::Dictate, TIP_ON_TARGET),
                BarState::Popo => self.show_tip_soon(now, Tip::FinishHint, TIP_ON_TARGET),
                _ => {}
            }
        }
        match new {
            Target::Cancel => self.show_tip_soon(now, Tip::Cancel, TIP_ON_TARGET),
            Target::Stop => self.show_tip_soon(now, Tip::Stop, TIP_ON_TARGET),
            Target::None if old != Target::None && !self.hint => self.hide_tip(),
            _ => {}
        }
    }

    /// §8: no delay when a tooltip is already open, so it glides instead.
    fn show_tip_soon(&mut self, now: Instant, tip: Tip, delay: Duration) {
        self.cancel(|t| matches!(t, Timer::ShowTip(_)));
        if self.tip.is_some() {
            self.tip = Some(tip);
        } else {
            self.after(now, delay, Timer::ShowTip(tip));
        }
    }

    fn hide_tip(&mut self) {
        self.cancel(|t| matches!(t, Timer::ShowTip(_)));
        self.tip = None;
    }

    // ---- mouse buttons ------------------------------------------------------

    pub fn mouse_down(&mut self, now: Instant, p: (f32, f32)) {
        let target = self.target_at(p);
        if self.hint && !target.on_pill() {
            self.end_hint(now, true, None);
            self.sync_state(now);
            return;
        }
        self.press_target = target;
        self.press_dragged = false;
        // §6.1: the pill, not its buttons; onboarding must be done first.
        if target == Target::Bubble && self.drag == DragPhase::Idle && self.onboarded {
            self.drag_origin = Some(p);
            self.armed = true;
        }
    }

    pub fn mouse_move(&mut self, now: Instant, p: (f32, f32)) {
        if let (Some((ox, oy)), DragPhase::Idle) = (self.drag_origin, self.drag) {
            if (p.0 - ox).powi(2) + (p.1 - oy).powi(2) > DRAG_THRESHOLD_SQ {
                self.start_drag(now);
            }
            return;
        }
        if self.drag == DragPhase::Dragging && self.full {
            self.ghost = p;
            self.drop_edge = self.nearest_edge(p);
        }
    }

    fn start_drag(&mut self, now: Instant) {
        // The hint already holds the whole display; the drag takes it over.
        self.end_hint(now, false, None);
        self.hide_tip();
        self.press_dragged = true;
        self.drag = DragPhase::Dragging;
        self.drop_edge = self.edge;
        self.after(now, TWO_FRAMES, Timer::DragGrow);
        self.effects.push(Effect::EscMonitor(true));
        self.sync_state(now);
    }

    pub fn mouse_up(&mut self, now: Instant, p: Option<(f32, f32)>) {
        let pressed = std::mem::replace(&mut self.press_target, Target::None);
        self.drag_origin = None;
        self.armed = false;
        if self.drag == DragPhase::Dragging {
            let target = if self.full { self.drop_edge } else { self.edge };
            self.drag = DragPhase::Returning;
            self.drop_edge = target;
            self.cancel(|t| *t == Timer::DragGrow);
            self.after(now, DOCK_DELAY, Timer::DockFinish(target));
            self.effects.push(Effect::EscMonitor(false));
            return;
        }
        if self.press_dragged {
            return;
        }
        if let Some(p) = p {
            let target = self.target_at(p);
            if target == pressed && target != Target::None {
                self.click(now, target);
            }
        }
        self.sync_state(now);
    }

    /// Esc while dragging: back to where it was, no fly-back.
    pub fn escape(&mut self, now: Instant) {
        if self.drag == DragPhase::Dragging {
            self.cancel_drag();
            self.sync_state(now);
        }
    }

    fn cancel_drag(&mut self) {
        let was = self.drag != DragPhase::Idle;
        self.drag_origin = None;
        self.armed = false;
        self.cancel(|t| matches!(t, Timer::DragGrow | Timer::DockFinish(_)));
        if was {
            self.drag = DragPhase::Idle;
            self.effects.push(Effect::EscMonitor(false));
            self.effects.push(Effect::Stage);
        }
    }

    fn finish_dock(&mut self, edge: Edge) {
        self.drag = DragPhase::Idle;
        if edge != self.edge {
            self.edge = edge;
            self.send(Out::EdgeChanged { edge });
        }
        // The bar comes back in its new orientation with its mouse state reset.
        self.raw_hover = false;
        self.hovered = false;
        self.target = Target::None;
        self.effects.push(Effect::Stage);
    }

    fn click(&mut self, now: Instant, target: Target) {
        match target {
            Target::Bubble => {
                self.hide_tip();
                match self.state() {
                    BarState::Ready | BarState::Resting => {
                        self.native = BarState::Popo; // §4.5: local jump, the engine follows
                        self.cancel(|t| *t == Timer::ClickStart);
                        self.after(now, CLICK_START_TIMEOUT, Timer::ClickStart);
                        self.send(Out::ToggleDictation);
                    }
                    BarState::Ptt | BarState::Popo => self.send(Out::ToggleDictation),
                    BarState::Processing | BarState::Error => {}
                }
            }
            Target::Cancel => {
                self.hide_tip();
                self.native = BarState::Resting; // §4.8: shrink at once
                self.mic_active = false;
                self.level_target = 0.0;
                self.send(Out::Cancel);
            }
            Target::Stop => {
                self.hide_tip();
                self.send(Out::ToggleDictation);
            }
            Target::Card => {
                if matches!(self.toast, Some(ToastKind::Notice { .. })) {
                    self.dismiss_toast(now);
                }
            }
            Target::CardClose => self.dismiss_toast(now),
            Target::CardCopy => self.copy(now),
            Target::None | Target::HotArea => {}
        }
    }

    // ---- toasts (§7) ------------------------------------------------------------

    pub fn open_toast(&mut self, now: Instant, next: ToastKind) {
        self.cancel(Timer::is_toast);
        self.hide_tip();
        if self.stage == Stage::Visible {
            // §7.2 step 6: replace in place; the box re-measures and re-morphs.
            self.show_content = false;
            self.paste_since = None;
            self.pending_toast = Some(next);
            self.after(now, REPLACE, Timer::ToastReplace);
            return;
        }
        self.toast = Some(next);
        self.toast_gen += 1;
        self.show_content = false;
        self.toast_size = None;
        self.paste_since = None;
        self.stage = Stage::Preparing;
        self.after(now, TWO_FRAMES, Timer::ToastEnter);
    }

    fn close_toast(&mut self, now: Instant) {
        if matches!(self.stage, Stage::None | Stage::Exiting | Stage::Collapsing) {
            return;
        }
        self.cancel(Timer::is_toast);
        self.pending_toast = None;
        self.paste_since = None;
        self.show_content = false;
        self.stage = Stage::Exiting;
        self.after(now, EXIT_TO_COLLAPSE, Timer::ToastCollapse);
        self.after(now, EXIT_TOTAL, Timer::ToastTeardown);
    }

    fn dismiss_toast(&mut self, now: Instant) {
        let notice = matches!(self.toast, Some(ToastKind::Notice { .. }));
        self.close_toast(now);
        self.send(if notice {
            Out::DismissNotice
        } else {
            Out::DismissCard
        });
    }

    fn copy(&mut self, now: Instant) {
        let Some(ToastKind::Paste { text }) = &self.toast else {
            return;
        };
        if self.copied {
            return;
        }
        self.effects.push(Effect::Copy(text.clone()));
        self.copied = true;
        self.toast_gen += 1;
        // A toast timer, so a newer card or take cancels it.
        self.after(now, COPIED_CLOSE, Timer::CopiedClose);
    }

    fn start_paste_countdown(&mut self, now: Instant) {
        if matches!(self.toast, Some(ToastKind::Paste { .. })) {
            self.paste_remaining = PASTE_CARD;
            self.paste_since = (!self.toast_hovered).then_some(now);
        }
    }

    /// Flow pauses a card's timer on hover and resumes it with what was left (§7.2 step 8).
    fn set_toast_hovered(&mut self, now: Instant, hovered: bool) {
        self.toast_hovered = hovered;
        let paste = matches!(self.toast, Some(ToastKind::Paste { .. }));
        if !paste || self.stage != Stage::Visible || !self.show_content || self.copied {
            return;
        }
        if hovered {
            if let Some(since) = self.paste_since.take() {
                self.paste_remaining = self.paste_remaining.saturating_sub(now - since);
            }
        } else if self.paste_since.is_none() {
            self.paste_since = Some(now);
        }
    }

    // ---- first-run move hint (ux-spec §3) -------------------------------------

    pub fn start_hint(&mut self, now: Instant) {
        if !self.enabled
            || self.hint
            || self.drag != DragPhase::Idle
            || self.drag_origin.is_some()
            || self.native != BarState::Resting
            || self.toast_active()
        {
            return;
        }
        self.hint = true;
        self.hide_tip();
        // Armed before the window grows, so nothing can keep the display caught.
        self.after(now, MOVE_HINT, Timer::HintEnd);
        self.after(now, TWO_FRAMES, Timer::HintGrow);
    }

    fn end_hint(&mut self, now: Instant, collapse: bool, hovered: Option<bool>) {
        if !self.hint {
            return;
        }
        self.hint = false;
        self.hint_ready = false;
        self.hint_shown_at = None;
        self.cancel(|t| matches!(t, Timer::HintEnd | Timer::HintGrow));
        self.hide_tip();
        // Hover meant nothing during the hint. Like Flow, only hovering the
        // pill ends it hovered, and the debounce is skipped so the pill
        // never flashes "ready".
        let on_pill = hovered.unwrap_or_else(|| {
            self.full
                && !self.island_hidden()
                && self.pointer.is_some_and(|p| self.hot_rect().contains(p))
        });
        self.raw_hover = on_pill;
        self.hovered = on_pill;
        self.hover_locked_until = Some(now + HOVER_LOCK);
        self.cancel(|t| *t == Timer::HoverUnlock);
        if collapse && self.drag == DragPhase::Idle {
            self.effects.push(Effect::Stage);
        }
    }
}

impl Default for Model {
    fn default() -> Self {
        Self::new()
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn at(t0: Instant, n: u64) -> Instant {
        t0 + ms(n)
    }

    /// A model docked at the bottom of its stage, effects cleared.
    fn model() -> (Model, Instant) {
        let mut m = Model::new();
        let t0 = Instant::now();
        m.handle(
            t0,
            In::Hello {
                version: 1,
                edge: Edge::Bottom,
                style: Style::Minimal,
                theme: Theme::System,
                locale: "en".into(),
                hotkey: "fn".into(),
                onboarded: true,
            },
        );
        m.on_stage(STAGE_BOTTOM);
        m.take_effects();
        (m, t0)
    }

    fn sent(m: &mut Model) -> Vec<Out> {
        m.take_effects()
            .into_iter()
            .filter_map(|e| match e {
                Effect::Send(o) => Some(o),
                _ => None,
            })
            .collect()
    }

    fn state(m: &mut Model, t: Instant, s: &str) {
        m.handle(t, In::State { state: s.into() });
    }

    fn pill_center(m: &Model) -> (f32, f32) {
        m.pill_rect().center()
    }

    #[test]
    fn resting_pill_sits_14_px_up_at_the_bottom_centre() {
        let (m, _) = model();
        assert_eq!(
            m.pill_rect(),
            Rect::new(236.0, 614.0 - 14.0 - 8.0, 40.0, 8.0)
        );
        assert_eq!(m.hot_rect(), Rect::new(226.0, 586.0, 60.0, 20.0));
        assert_eq!(m.catch_rects(), vec![m.hot_rect()]);
    }

    #[test]
    fn side_pill_is_vertical_and_6_px_in() {
        let (mut m, t0) = model();
        m.handle(t0, In::Edge { edge: Edge::Right });
        m.on_stage(stage_size(Edge::Right, 900.0));
        assert_eq!(m.viewport, (490.0, 900.0));
        assert_eq!(
            m.pill_rect(),
            Rect::new(490.0 - 6.0 - 8.0, 430.0, 8.0, 40.0)
        );
        state(&mut m, t0, "recording-toggle");
        let (cancel, stop) = m.button_rects();
        assert!(cancel.y < stop.y && cancel.x == stop.x);
    }

    #[test]
    fn hover_grows_to_ready_and_pads_the_hit_area() {
        let (mut m, t0) = model();
        assert!(m.pointer_at(t0, Some(pill_center(&m)), false));
        assert_eq!(m.state(), BarState::Ready);
        assert_eq!(m.hot_rect(), m.pill_rect().inflate(22.0, 18.0));
        // The tip follows 150 ms after the state turns ready.
        m.tick(at(t0, 149));
        assert_eq!(m.tip, None);
        m.tick(at(t0, 150));
        assert_eq!(m.tip, Some(Tip::Dictate));
        // Entering the pill from the padded hot area while ready: 50 ms.
        let (mut m, t0) = model();
        let edge = (m.pill_rect().center().0, m.pill_rect().y - 3.0);
        m.pointer_at(t0, Some(edge), false);
        assert_eq!((m.state(), m.target), (BarState::Ready, Target::HotArea));
        m.pointer_at(at(t0, 10), Some(m.pill_rect().center()), false);
        m.tick(at(t0, 60));
        assert_eq!(m.tip, Some(Tip::Dictate));
    }

    #[test]
    fn hover_changes_inside_the_lock_are_coalesced() {
        let (mut m, t0) = model();
        let c = pill_center(&m);
        m.pointer_at(t0, Some(c), false);
        assert_eq!(m.state(), BarState::Ready);
        m.pointer_at(at(t0, 40), Some((0.0, 0.0)), false);
        assert_eq!(m.state(), BarState::Ready, "locked for 100 ms");
        m.tick(at(t0, 100));
        assert_eq!(m.state(), BarState::Resting);
        assert_eq!(m.tip, None);
    }

    #[test]
    fn click_jumps_to_hands_free_and_times_out_without_the_engine() {
        let (mut m, t0) = model();
        let c = pill_center(&m);
        m.pointer_at(t0, Some(c), false);
        m.mouse_down(t0, c);
        assert!(m.armed);
        m.mouse_up(t0, Some(m.pill_rect().center()));
        assert_eq!(m.state(), BarState::Popo);
        assert_eq!(sent(&mut m), vec![Out::ToggleDictation]);
        m.tick(at(t0, 1499));
        assert_eq!(m.state(), BarState::Popo);
        m.tick(at(t0, 1500));
        assert_ne!(m.state(), BarState::Popo);
    }

    #[test]
    fn engine_state_cancels_the_click_timeout() {
        let (mut m, t0) = model();
        let c = pill_center(&m);
        m.pointer_at(t0, Some(c), false);
        m.mouse_down(t0, c);
        m.mouse_up(t0, Some(c));
        state(&mut m, at(t0, 200), "recording-toggle");
        m.tick(at(t0, 2000));
        assert_eq!(m.state(), BarState::Popo);
    }

    #[test]
    fn cancel_and_stop_buttons_in_hands_free() {
        let (mut m, t0) = model();
        state(&mut m, t0, "recording-toggle");
        m.take_effects();
        let (cancel, stop) = m.button_rects();
        m.pointer_at(t0, Some(stop.center()), false);
        assert_eq!(m.target, Target::Stop);
        m.tick(at(t0, 50));
        assert_eq!(m.tip, Some(Tip::Stop));
        // An open tip moves to the next target at once.
        m.pointer_at(at(t0, 60), Some(cancel.center()), false);
        assert_eq!(m.tip, Some(Tip::Cancel));
        m.mouse_down(at(t0, 70), cancel.center());
        assert!(!m.armed, "buttons never start a drag");
        m.mouse_up(at(t0, 80), Some(cancel.center()));
        assert_eq!(sent(&mut m), vec![Out::Cancel]);
        assert_ne!(m.state(), BarState::Popo);
    }

    #[test]
    fn levels_only_count_while_recording() {
        let (mut m, t0) = model();
        m.handle(
            t0,
            In::Level {
                level: 0.7,
                speech: true,
            },
        );
        assert!(!m.mic_active);
        state(&mut m, t0, "recording-ptt");
        m.handle(
            t0,
            In::Level {
                level: 1.4,
                speech: true,
            },
        );
        assert!(m.wave_live());
        assert_eq!(m.level_target, 1.0);
        m.handle(
            t0,
            In::Level {
                level: 0.5,
                speech: false,
            },
        );
        assert_eq!((m.mic_active, m.level_target), (false, 0.0));
        state(&mut m, t0, "processing");
        assert_eq!(m.state(), BarState::Processing);
    }

    #[test]
    fn toast_morph_timeline() {
        let (mut m, t0) = model();
        m.handle(
            t0,
            In::Notice {
                code: "NoMicrophone".into(),
                detail: None,
            },
        );
        assert_eq!(m.stage, Stage::Preparing);
        m.tick(at(t0, 33));
        assert_eq!(m.stage, Stage::Preparing, "waits for a measurement");
        m.toast_size = Some((300.0, 60.0));
        m.tick(at(t0, 49));
        assert_eq!(m.stage, Stage::Entering);
        assert!(!m.show_content);
        m.tick(at(t0, 49 + 420));
        assert_eq!((m.stage, m.show_content), (Stage::Visible, true));
        // Only the card takes the mouse now.
        assert_eq!(m.catch_rects(), vec![m.card_rect().unwrap()]);
        // A click on a notice dismisses it.
        let c = m.card_rect().unwrap().center();
        m.pointer_at(at(t0, 500), Some(c), false);
        m.mouse_down(at(t0, 500), c);
        m.mouse_up(at(t0, 500), Some(c));
        assert_eq!(sent(&mut m), vec![Out::DismissNotice]);
        assert_eq!(m.stage, Stage::Exiting);
        m.tick(at(t0, 600));
        assert_eq!(m.stage, Stage::Collapsing);
        m.tick(at(t0, 1020));
        assert_eq!((m.stage, m.toast.is_none()), (Stage::None, true));
    }

    #[test]
    fn a_visible_toast_is_replaced_in_place() {
        let (mut m, t0) = model();
        m.handle(
            t0,
            In::Notice {
                code: "PasteFailed".into(),
                detail: None,
            },
        );
        m.toast_size = Some((300.0, 60.0));
        m.tick(at(t0, 500));
        assert_eq!(m.stage, Stage::Visible);
        m.handle(
            at(t0, 600),
            In::PasteRecovery {
                text: "salom".into(),
            },
        );
        assert!(!m.show_content);
        m.tick(at(t0, 720));
        assert!(m.show_content);
        assert_eq!(
            m.toast,
            Some(ToastKind::Paste {
                text: "salom".into()
            })
        );
        assert_eq!(m.toast_size, None, "re-measured");
    }

    #[test]
    fn paste_card_counts_down_pauses_on_hover_and_copies() {
        let (mut m, t0) = model();
        m.handle(
            t0,
            In::PasteRecovery {
                text: "matn".into(),
            },
        );
        m.toast_size = Some((400.0, 156.0));
        m.copy_button_width = 120.0;
        m.tick(at(t0, 453));
        assert!(m.paste_running());
        let card = m.card_rect().unwrap();
        // Hover after 1 s of countdown: paused at 7 s left.
        m.pointer_at(at(t0, 1453), Some(card.center()), false);
        assert!(!m.paste_running());
        m.tick(at(t0, 20_000));
        assert_eq!(m.stage, Stage::Visible);
        assert!((m.paste_left(at(t0, 20_000)) - 7.0 / 8.0).abs() < 1e-3);
        m.pointer_at(at(t0, 20_000), Some((0.0, 0.0)), false);
        m.tick(at(t0, 26_999));
        assert_eq!(m.stage, Stage::Visible);
        m.tick(at(t0, 27_000));
        assert_eq!(m.stage, Stage::Exiting);
        assert_eq!(sent(&mut m), vec![Out::DismissCard]);
    }

    #[test]
    fn copy_writes_the_pasteboard_then_closes() {
        let (mut m, t0) = model();
        m.handle(
            t0,
            In::PasteRecovery {
                text: "matn".into(),
            },
        );
        m.toast_size = Some((400.0, 156.0));
        m.copy_button_width = 120.0;
        m.tick(at(t0, 453));
        let (_, copy) = m.card_buttons().unwrap();
        m.pointer_at(at(t0, 500), Some(copy.center()), false);
        assert_eq!(m.target, Target::CardCopy);
        m.mouse_down(at(t0, 500), copy.center());
        m.mouse_up(at(t0, 500), Some(copy.center()));
        assert!(m.copied);
        assert!(m.take_effects().contains(&Effect::Copy("matn".into())));
        m.tick(at(t0, 1700));
        assert_eq!(sent(&mut m), vec![Out::DismissCard]);
    }

    #[test]
    fn a_new_take_closes_the_card() {
        let (mut m, t0) = model();
        m.handle(
            t0,
            In::PasteRecovery {
                text: "matn".into(),
            },
        );
        state(&mut m, at(t0, 10), "paste-recovery");
        assert_eq!(m.stage, Stage::Preparing, "card states keep the card");
        state(&mut m, at(t0, 20), "recording-ptt");
        assert_eq!(m.stage, Stage::Exiting);
    }

    #[test]
    fn drag_grows_snaps_and_docks() {
        let (mut m, t0) = model();
        let c = pill_center(&m);
        m.pointer_at(t0, Some(c), true);
        m.mouse_down(t0, c);
        m.mouse_move(t0, (c.0 + 3.0, c.1 - 3.0));
        assert_eq!(m.drag, DragPhase::Idle, "under 5 px");
        m.mouse_move(t0, (c.0 + 4.0, c.1 - 4.0));
        assert_eq!(m.drag, DragPhase::Dragging);
        assert!(m.island_hidden());
        assert!(m.take_effects().contains(&Effect::EscMonitor(true)));
        m.tick(at(t0, 33));
        assert!(m.take_effects().contains(&Effect::FullDisplay));
        let insets = Insets {
            top: 33.0,
            ..Insets::default()
        };
        m.on_full_display(at(t0, 40), (1440.0, 900.0), insets, Some((700.0, 800.0)));
        assert_eq!(m.drop_edge, Edge::Bottom);
        assert_eq!(m.catch_rects(), vec![Rect::new(0.0, 0.0, 1440.0, 900.0)]);
        m.mouse_move(at(t0, 50), (60.0, 450.0));
        assert_eq!(m.drop_edge, Edge::Left);
        assert_eq!(m.ghost, (60.0, 450.0));
        m.mouse_up(at(t0, 60), Some((60.0, 450.0)));
        assert_eq!(m.drag, DragPhase::Returning);
        assert!(sent(&mut m).is_empty(), "no click after a drag");
        m.tick(at(t0, 359));
        assert_eq!(m.drag, DragPhase::Returning);
        m.tick(at(t0, 360));
        assert_eq!((m.drag, m.edge), (DragPhase::Idle, Edge::Left));
        let effects = m.take_effects();
        assert!(effects.contains(&Effect::Send(Out::EdgeChanged { edge: Edge::Left })));
        assert!(effects.contains(&Effect::Stage));
    }

    #[test]
    fn anchors_and_zones_respect_the_insets() {
        let (mut m, _) = model();
        m.viewport = (1440.0, 900.0);
        m.insets = Insets {
            top: 33.0,
            bottom: 70.0,
            left: 0.0,
            right: 0.0,
        };
        assert_eq!(m.anchor(Edge::Bottom), (720.0, 900.0 - 70.0 - 23.0));
        assert_eq!(m.anchor(Edge::Left), (18.0, (900.0 + 33.0 - 70.0) / 2.0));
        assert_eq!(m.zone_rect(Edge::Bottom).y + 86.0, 900.0 - 70.0 - 10.0);
        assert_eq!(m.zone_rect(Edge::Right).x, 1440.0 - 10.0 - 86.0);
        assert_eq!(m.nearest_edge((720.0, 450.0)), Edge::Bottom);
        assert_eq!(m.nearest_edge((1400.0, 300.0)), Edge::Right);
    }

    #[test]
    fn escape_cancels_a_drag_without_moving() {
        let (mut m, t0) = model();
        let c = pill_center(&m);
        m.mouse_down(t0, c);
        m.mouse_move(t0, (c.0 - 40.0, c.1));
        m.tick(at(t0, 40));
        m.on_full_display(
            at(t0, 40),
            (1440.0, 900.0),
            Insets::default(),
            Some((10.0, 450.0)),
        );
        m.take_effects();
        m.escape(at(t0, 50));
        assert_eq!((m.drag, m.edge), (DragPhase::Idle, Edge::Bottom));
        let effects = m.take_effects();
        assert!(effects.contains(&Effect::Stage) && effects.contains(&Effect::EscMonitor(false)));
        assert!(!effects.iter().any(|e| matches!(e, Effect::Send(_))));
    }

    #[test]
    fn a_lost_release_ends_the_press() {
        let (mut m, t0) = model();
        let c = pill_center(&m);
        m.mouse_down(t0, c);
        assert!(m.armed);
        m.pointer_at(at(t0, 16), Some((5.0, 5.0)), false);
        assert!(!m.armed);
        assert_eq!(m.catch_rects(), vec![m.hot_rect()]);
    }

    #[test]
    fn move_hint_shows_once_grown_and_ends_after_6_s() {
        let (mut m, t0) = model();
        m.handle(t0, In::MoveHint);
        assert!(m.hint && m.island_hidden());
        m.tick(at(t0, 33));
        assert!(m.take_effects().contains(&Effect::FullDisplay));
        m.on_full_display(at(t0, 40), (1440.0, 900.0), Insets::default(), None);
        assert!(!m.island_hidden());
        assert_eq!(m.tip, Some(Tip::Move));
        assert_eq!(sent(&mut m), vec![Out::HintSeen]);
        m.tick(at(t0, 6000));
        assert!(!m.hint);
        assert_eq!(m.tip, None);
        assert!(m.take_effects().contains(&Effect::Stage));
    }

    #[test]
    fn move_hint_ends_on_the_pill_or_a_click_elsewhere() {
        let (mut m, t0) = model();
        m.handle(t0, In::MoveHint);
        m.tick(at(t0, 33));
        m.on_full_display(at(t0, 40), (1440.0, 900.0), Insets::default(), None);
        let c = pill_center(&m);
        m.pointer_at(at(t0, 100), Some(c), false);
        assert!(!m.hint);
        assert_eq!(
            m.state(),
            BarState::Ready,
            "hovering the pill ends it hovered"
        );

        let (mut m, t0) = model();
        m.handle(t0, In::MoveHint);
        m.tick(at(t0, 33));
        m.on_full_display(at(t0, 40), (1440.0, 900.0), Insets::default(), None);
        m.mouse_down(at(t0, 100), (10.0, 10.0));
        assert!(!m.hint);
        assert_eq!(m.state(), BarState::Resting, "never flashes ready");
    }

    #[test]
    fn move_hint_needs_a_resting_bar() {
        let (mut m, t0) = model();
        state(&mut m, t0, "recording-ptt");
        m.handle(t0, In::MoveHint);
        assert!(!m.hint);
        let (mut m, t0) = model();
        m.handle(t0, In::MoveHint);
        state(&mut m, at(t0, 10), "recording-ptt");
        assert!(!m.hint, "a new take ends it");
    }

    #[test]
    fn a_restarted_pill_gets_its_card_back_from_the_replay() {
        // After `ready` the parent replays hello, the state, then the open card.
        for (card_state, card) in [
            (
                "paste-recovery",
                In::PasteRecovery {
                    text: "matn".into(),
                },
            ),
            (
                "notice",
                In::Notice {
                    code: "PasteFailed".into(),
                    detail: None,
                },
            ),
        ] {
            let (mut m, t0) = model();
            state(&mut m, t0, card_state);
            m.handle(t0, card);
            assert_eq!(m.stage, Stage::Preparing, "{card_state}");
            m.toast_size = Some((300.0, 60.0));
            m.tick(at(t0, 500));
            assert_eq!(m.stage, Stage::Visible, "{card_state}");
        }
    }

    #[test]
    fn hidden_until_hello_then_placed_before_shown() {
        let mut m = Model::new();
        assert!(m.catch_rects().is_empty());
        m.handle(
            Instant::now(),
            In::Hello {
                version: 1,
                edge: Edge::Left,
                style: Style::Minimal,
                theme: Theme::Dark,
                locale: "uz".into(),
                hotkey: "fn".into(),
                onboarded: true,
            },
        );
        assert_eq!(m.take_effects(), vec![Effect::Stage, Effect::Show(true)]);
    }

    #[test]
    fn style_none_hides_and_stops_catching() {
        let (mut m, t0) = model();
        m.handle(
            t0,
            In::Settings {
                style: Some(Style::None),
                theme: None,
                locale: None,
                hotkey: None,
            },
        );
        assert!(m.take_effects().contains(&Effect::Show(false)));
        assert!(m.catch_rects().is_empty());
        m.handle(t0, In::Show);
        assert!(m.enabled);
    }
}
