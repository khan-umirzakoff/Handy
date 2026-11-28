//! The macOS window rules GPUI does not offer, through AppKit directly.
//! Everything here runs on the main thread (GPUI's foreground executor).

use std::ptr::NonNull;
use std::sync::atomic::{AtomicBool, Ordering};

use futures::channel::mpsc::UnboundedSender;

use objc2::rc::Retained;
use objc2::runtime::{AnyObject, Bool, Sel};
use objc2::sel;
use objc2_app_kit::{
    NSEvent, NSEventMask, NSScreen, NSView, NSWindow, NSWindowCollectionBehavior,
    NSWindowStyleMask, NSWorkspace,
};
use objc2_foundation::{MainThreadMarker, NSPoint, NSRect, NSSize};
use raw_window_handle::{HasWindowHandle, RawWindowHandle};

use crate::model::{Insets, stage_size};
use crate::protocol::Edge;

/// `NSStatusWindowLevel`: above normal and floating windows, like the old panel.
const STATUS_WINDOW_LEVEL: isize = 25;
const KEY_ESCAPE: u16 = 53;

static ESCAPE_PRESSED: AtomicBool = AtomicBool::new(false);
/// A pointer move was seen and the hit test has not run since.
static POINTER_MOVED: AtomicBool = AtomicBool::new(false);

/// The pill's window. Move or show it only outside a GPUI update: AppKit
/// calls GPUI's resize callback synchronously, and GPUI drops that update
/// while the app is borrowed, leaving the old viewport.
#[derive(Clone)]
pub struct Frame {
    window: Retained<NSWindow>,
    mtm: MainThreadMarker,
}

pub struct Panel {
    pub frame: Frame,
    escape_monitor: Option<Retained<AnyObject>>,
    pointer_monitor: Option<Retained<AnyObject>>,
    wake: UnboundedSender<()>,
}

impl Panel {
    /// The NSPanel behind a GPUI `WindowKind::PopUp` window.
    /// `wake` is signalled on pointer moves while [`Self::watch_pointer`] is on.
    pub fn of(window: &gpui_kit::Window, wake: UnboundedSender<()>) -> Option<Panel> {
        let mtm = MainThreadMarker::new()?;
        let RawWindowHandle::AppKit(handle) = HasWindowHandle::window_handle(window).ok()?.as_raw()
        else {
            return None;
        };
        // SAFETY: GPUI hands out its live GPUIView, an NSView, on the main thread.
        let view = unsafe { &*handle.ns_view.as_ptr().cast::<NSView>() };
        let window = view.window()?;
        Some(Panel {
            frame: Frame { window, mtm },
            escape_monitor: None,
            pointer_monitor: None,
            wake,
        })
    }

    /// The pill's window rules (research/pill-gpui-spec.md, "Never take focus").
    pub fn configure(&self) {
        let w = &self.frame.window;
        never_key(w);
        // GPUI makes an untitled PopUp `Titled | FullSizeContentView`; the
        // pill has no frame at all. NonactivatingPanel stays from creation.
        w.setStyleMask(NSWindowStyleMask::Borderless | NSWindowStyleMask::NonactivatingPanel);
        w.setLevel(STATUS_WINDOW_LEVEL);
        w.setCollectionBehavior(
            NSWindowCollectionBehavior::CanJoinAllSpaces
                | NSWindowCollectionBehavior::FullScreenAuxiliary
                | NSWindowCollectionBehavior::Stationary
                | NSWindowCollectionBehavior::IgnoresCycle,
        );
        w.setHasShadow(false);
        w.setOpaque(false);
        // An accessory app never deactivates, but a panel would hide if it did.
        w.setHidesOnDeactivate(false);
        w.setIgnoresMouseEvents(true);
    }

    /// Wakes the hit test on every pointer move AppKit sends elsewhere (a
    /// window that ignores the mouse gets no events), so a quick approach is
    /// caught before its click. Mouse monitors need no permission. Returns
    /// whether the monitor is on.
    pub fn watch_pointer(&mut self, on: bool) -> bool {
        if let Some(monitor) = self.pointer_monitor.take() {
            // SAFETY: the monitor came from addGlobalMonitorForEventsMatchingMask.
            unsafe { NSEvent::removeMonitor(&monitor) };
        }
        if on {
            let wake = self.wake.clone();
            let handler = block2::RcBlock::new(move |_: NonNull<NSEvent>| {
                if !POINTER_MOVED.swap(true, Ordering::AcqRel) {
                    let _ = wake.unbounded_send(());
                }
            });
            self.pointer_monitor = NSEvent::addGlobalMonitorForEventsMatchingMask_handler(
                NSEventMask::MouseMoved | NSEventMask::LeftMouseDragged,
                &handler,
            );
        }
        self.pointer_monitor.is_some()
    }

    /// Runs the hit test now (a show, a placement).
    pub fn wake(&self) {
        let _ = self.wake.unbounded_send(());
    }
}

impl Frame {
    /// The screen under the cursor: (frame, visible frame) in Cocoa points.
    fn cursor_screen(&self) -> Option<(NSRect, NSRect)> {
        let mouse = NSEvent::mouseLocation();
        let screens = NSScreen::screens(self.mtm);
        let hit = screens.iter().find(|s| {
            let f = s.frame();
            mouse.x >= f.origin.x
                && mouse.x < f.origin.x + f.size.width
                && mouse.y >= f.origin.y
                && mouse.y <= f.origin.y + f.size.height
        });
        let screen = hit.or_else(|| screens.iter().next())?;
        Some((screen.frame(), screen.visibleFrame()))
    }

    fn set_frame(&self, x: f64, y: f64, w: f64, h: f64) {
        let rect = NSRect::new(NSPoint::new(x, y), NSSize::new(w, h));
        self.window.setFrame_display(rect, true);
    }

    /// The stage for `edge` in the work area (Dock and menu bar subtracted)
    /// of the display under the cursor. Returns its size.
    pub fn place_stage(&self, edge: Edge) -> (f32, f32) {
        let Some((_, work)) = self.cursor_screen() else {
            return stage_size(edge, 1144.0);
        };
        let (w, h) = stage_size(edge, work.size.height as f32);
        let (w, h) = (w as f64, h as f64);
        let mid_y = work.origin.y + (work.size.height - h) / 2.0;
        let (x, y) = match edge {
            Edge::Bottom => (work.origin.x + (work.size.width - w) / 2.0, work.origin.y),
            Edge::Left => (work.origin.x, mid_y),
            Edge::Right => (work.origin.x + work.size.width - w, mid_y),
        };
        self.set_frame(x, y, w, h);
        (w as f32, h as f32)
    }

    /// The whole display under the cursor, and its work-area insets.
    pub fn place_full(&self) -> ((f32, f32), Insets) {
        let Some((f, v)) = self.cursor_screen() else {
            return ((0.0, 0.0), Insets::default());
        };
        self.set_frame(f.origin.x, f.origin.y, f.size.width, f.size.height);
        let top = (f.origin.y + f.size.height) - (v.origin.y + v.size.height);
        let right = (f.origin.x + f.size.width) - (v.origin.x + v.size.width);
        let insets = Insets {
            top: top.max(0.0) as f32,
            bottom: (v.origin.y - f.origin.y).max(0.0) as f32,
            left: (v.origin.x - f.origin.x).max(0.0) as f32,
            right: right.max(0.0) as f32,
        };
        ((f.size.width as f32, f.size.height as f32), insets)
    }

    /// The cursor in window coordinates (points, origin top-left).
    pub fn cursor_local(&self) -> (f32, f32) {
        let mouse = NSEvent::mouseLocation();
        let f = self.window.frame();
        (
            (mouse.x - f.origin.x) as f32,
            (f.origin.y + f.size.height - mouse.y) as f32,
        )
    }

    pub fn set_ignores_mouse(&self, ignore: bool) {
        self.window.setIgnoresMouseEvents(ignore);
    }

    pub fn set_visible(&self, visible: bool) {
        if visible {
            self.window.orderFrontRegardless();
        } else {
            self.window.orderOut(None);
        }
    }
}

impl Panel {
    /// A key monitor for Esc that exists only while a drag runs. Global key
    /// monitors need the app's input-monitoring trust; `escape_down` covers
    /// the case where that is missing.
    pub fn escape_monitor(&mut self, on: bool) {
        if let Some(monitor) = self.escape_monitor.take() {
            // SAFETY: the monitor came from addGlobalMonitorForEventsMatchingMask.
            unsafe { NSEvent::removeMonitor(&monitor) };
        }
        ESCAPE_PRESSED.store(false, Ordering::Relaxed);
        if on {
            let handler = block2::RcBlock::new(|event: NonNull<NSEvent>| {
                // SAFETY: AppKit passes a live key-down event.
                if unsafe { event.as_ref() }.keyCode() == KEY_ESCAPE {
                    ESCAPE_PRESSED.store(true, Ordering::Relaxed);
                }
            });
            self.escape_monitor = NSEvent::addGlobalMonitorForEventsMatchingMask_handler(
                NSEventMask::KeyDown,
                &handler,
            );
        }
    }
}

impl Drop for Panel {
    fn drop(&mut self) {
        self.escape_monitor(false);
        self.watch_pointer(false);
    }
}

/// The hit test ran: the next pointer move wakes it again.
pub fn pointer_seen() {
    POINTER_MOVED.store(false, Ordering::Release);
}

/// Whether Esc was pressed since the drag began (monitor), or is down now.
pub fn take_escape() -> bool {
    ESCAPE_PRESSED.swap(false, Ordering::Relaxed) || escape_down()
}

fn escape_down() -> bool {
    #[link(name = "CoreGraphics", kind = "framework")]
    unsafe extern "C" {
        fn CGEventSourceKeyState(state: i32, key: u16) -> bool;
    }
    // kCGEventSourceStateCombinedSessionState
    unsafe { CGEventSourceKeyState(0, KEY_ESCAPE) }
}

pub fn left_button_down() -> bool {
    NSEvent::pressedMouseButtons() & 1 != 0
}

pub fn reduce_motion() -> bool {
    NSWorkspace::sharedWorkspace().accessibilityDisplayShouldReduceMotion()
}

extern "C" fn no(_: &AnyObject, _: Sel) -> Bool {
    Bool::NO
}

/// Makes the pill background-only before macOS decides whether to activate it: GPUI's
/// `Headless` start sets the Accessory policy before its run loop, and `finishLaunching` then
/// activates the app for a moment. Call before `Application::run`. The observer runs inside
/// `finishLaunching`, once GPUI's own NSApplication exists; creating NSApp here would replace
/// GPUI's subclass.
pub fn never_activate_from_launch() {
    use block2::RcBlock;
    use objc2_foundation::{NSNotification, NSNotificationCenter};
    let block = RcBlock::new(|_: std::ptr::NonNull<NSNotification>| never_activate());
    // SAFETY: a main-queue-free observer on the default centre; the block only calls AppKit
    // from the main thread, where finishLaunching posts the notification.
    let token = unsafe {
        NSNotificationCenter::defaultCenter().addObserverForName_object_queue_usingBlock(
            Some(objc2_app_kit::NSApplicationWillFinishLaunchingNotification),
            None,
            None,
            &block,
        )
    };
    // The observer lives as long as the process.
    std::mem::forget(token);
}

/// Makes the pill background-only. GPUI's `Headless` start is the Accessory policy, which macOS
/// still activates at launch, and the activation landed on Shivir (the pill's responsible app),
/// taking focus from the app the user types in. A background-only app is never activated, and
/// its non-activating panel still draws and takes clicks.
pub fn never_activate() {
    if let Some(mtm) = MainThreadMarker::new() {
        let app = objc2_app_kit::NSApplication::sharedApplication(mtm);
        app.setActivationPolicy(objc2_app_kit::NSApplicationActivationPolicy::Prohibited);
    }
}

/// GPUI's panel class answers YES to key and main (gpui-pre-macos 0.3.14 window.rs:414). The pill
/// process has no other window, so those two methods answer NO in place, once. Changing the
/// instance's class instead (isa-swizzle) broke AppKit's KVO bookkeeping on the window and
/// aborted in GPUI's `dealloc_window` at launch.
fn never_key(window: &NSWindow) {
    static DONE: AtomicBool = AtomicBool::new(false);
    if DONE.swap(true, Ordering::AcqRel) {
        return;
    }
    // Step over KVO's dynamic subclass to GPUI's own class.
    let mut class = window.class();
    while class
        .name()
        .to_str()
        .is_ok_and(|name| name.starts_with("NSKVONotifying_"))
    {
        match class.superclass() {
            Some(superclass) => class = superclass,
            None => break,
        }
    }
    eprintln!("never-key: {:?}", class.name());
    for selector in [sel!(canBecomeKeyWindow), sel!(canBecomeMainWindow)] {
        if let Some(method) = class.instance_method(selector) {
            // SAFETY: both selectors take no arguments and return BOOL, as `no` does.
            unsafe {
                method.set_implementation(std::mem::transmute::<
                    extern "C" fn(&AnyObject, Sel) -> Bool,
                    objc2::runtime::Imp,
                >(no));
            }
        }
    }
}
