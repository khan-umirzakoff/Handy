//! macOS Accessibility drag helper.
//!
//! Accessibility has no system "Allow" dialog: the user has to find Shivir in
//! System Settings or add it with "+". This opens Privacy & Security ->
//! Accessibility and floats a small panel just under the Settings window
//! holding Shivir's icon, which the user drags straight into the list. Any
//! stale Shivir row is cleared first (see `forget_stale_grant`). The panel is
//! shown only while Settings is the frontmost app, follows its window, and
//! closes itself once `AXIsProcessTrusted` turns true (then the onboarding
//! window comes back to the front), on its X, or after 10 minutes.
//!
//! Behaviour learned from Wispr Flow's drop panel and the Permiso panel it
//! ships on macOS 26+ (research/permissions-onboarding-ux.md §1.2); the code
//! is our own.

use tauri::AppHandle;

/// Opens Accessibility settings with the drag panel. Errors when the panel
/// can't work (not macOS, or not running from an `.app` bundle, as in
/// `tauri dev`); the caller then falls back to the system prompt.
#[tauri::command]
#[specta::specta]
pub fn show_accessibility_drag_helper(
    app: AppHandle,
    title: String,
    close_label: String,
) -> Result<(), String> {
    #[cfg(target_os = "macos")]
    return macos::show(app, title, close_label);

    #[cfg(not(target_os = "macos"))]
    {
        let _ = (app, title, close_label);
        Err("The Accessibility drag helper is macOS only".into())
    }
}

/// Where the panel sits: centred under the Settings content pane (right of
/// its sidebar), as Flow places its panel, so it never hides list rows. With
/// no room below, the screen clamp lifts it over the window's bottom edge.
/// AppKit coordinates (origin bottom left). Returns the panel's origin.
#[cfg_attr(not(target_os = "macos"), allow(dead_code))]
fn anchor(settings: Rect, visible: Rect, size: (f64, f64)) -> (f64, f64) {
    const SIDEBAR: f64 = 215.0;
    const GAP: f64 = 12.0;
    const MARGIN: f64 = 8.0;
    let sidebar = if settings.w - SIDEBAR >= size.0 {
        SIDEBAR
    } else {
        0.0
    };
    let x = settings.x + sidebar + (settings.w - sidebar - size.0) / 2.0;
    let y = settings.y - GAP - size.1;
    let clamp = |v: f64, lo: f64, hi: f64| v.min(hi).max(lo);
    (
        clamp(
            x,
            visible.x + MARGIN,
            visible.x + visible.w - size.0 - MARGIN,
        ),
        clamp(
            y,
            visible.y + MARGIN,
            visible.y + visible.h - size.1 - MARGIN,
        ),
    )
}

#[cfg_attr(not(target_os = "macos"), allow(dead_code))]
#[derive(Clone, Copy, Debug, PartialEq)]
struct Rect {
    x: f64,
    y: f64,
    w: f64,
    h: f64,
}

#[cfg(target_os = "macos")]
mod macos {
    use std::cell::RefCell;
    use std::time::{Duration, Instant};

    use objc2::rc::Retained;
    use objc2::runtime::{AnyObject, ProtocolObject};
    use objc2::{define_class, msg_send, sel, AnyThread, MainThreadMarker, MainThreadOnly};
    use objc2_app_kit::{
        NSAccessibility, NSAnimatablePropertyContainer, NSAnimationContext,
        NSAppearanceCustomization, NSAppearanceNameAqua, NSAppearanceNameDarkAqua,
        NSBackingStoreType, NSBox, NSBoxType, NSButton, NSColor, NSCursor, NSDragOperation,
        NSDraggingContext, NSDraggingItem, NSDraggingSession, NSDraggingSource, NSEvent,
        NSFloatingWindowLevel, NSFont, NSFontWeightMedium, NSFontWeightSemibold, NSImage,
        NSImageSymbolConfiguration, NSImageView, NSLineBreakMode, NSPanel, NSScreen, NSTextField,
        NSTitlePosition, NSTrackingArea, NSTrackingAreaOptions, NSView, NSVisualEffectBlendingMode,
        NSVisualEffectMaterial, NSVisualEffectState, NSVisualEffectView, NSWindowAnimationBehavior,
        NSWindowCollectionBehavior, NSWindowStyleMask, NSWorkspace,
    };
    use objc2_foundation::{
        ns_string, NSArray, NSBundle, NSDictionary, NSFileManager, NSNumber, NSObjectProtocol,
        NSPoint, NSRect, NSSize, NSString, NSTimer, NSURL,
    };
    use objc2_quartz_core::{
        kCACornerCurveContinuous, kCAMediaTimingFunctionEaseInEaseOut, CABasicAnimation,
        CAMediaTiming, CAMediaTimingFunction,
    };
    use tauri::AppHandle;

    use super::{anchor, Rect};

    const SETTINGS_BUNDLE_ID: &str = "com.apple.systempreferences";
    const SETTINGS_URL: &str =
        "x-apple.systempreferences:com.apple.preference.security?Privacy_Accessibility";
    /// Tracking cadence (Permiso: 0.15 s); the trust check runs every 4th tick.
    const TICK: f64 = 0.15;
    const TRUST_EVERY: u32 = 4;
    /// Flow hides its panel after 10 minutes.
    const TIMEOUT: Duration = Duration::from_secs(600);
    /// No Settings window found this long after opening: place by the screen.
    const FALLBACK_AFTER: Duration = Duration::from_secs(3);

    // Layout, in the flipped content view (origin top left).
    const W: f64 = 440.0;
    const H: f64 = 112.0;
    const RADIUS: f64 = 18.0;
    const CLOSE: NSRect = rect(W - 14.0 - 24.0, 13.0, 24.0, 24.0);
    const CHIP: NSRect = rect(14.0, 48.0, W - 28.0, 50.0);
    const ICON: NSRect = rect(CHIP.origin.x + 10.0, CHIP.origin.y + 9.0, 32.0, 32.0);
    const ARROW: NSRect = rect(ICON.origin.x + 6.0, 14.0, 20.0, 22.0);
    const NAME_X: f64 = ICON.origin.x + 32.0 + 12.0;
    // The title lines up with the app name; the arrow sits over the icon.
    const TITLE_X: f64 = NAME_X;

    const fn rect(x: f64, y: f64, w: f64, h: f64) -> NSRect {
        NSRect::new(NSPoint::new(x, y), NSSize::new(w, h))
    }

    #[link(name = "ApplicationServices", kind = "framework")]
    extern "C" {
        fn AXIsProcessTrusted() -> u8;
    }

    #[link(name = "CoreGraphics", kind = "framework")]
    extern "C" {
        // Returns a +1 CFArrayRef of CFDictionaryRef (toll-free bridged).
        fn CGWindowListCopyWindowInfo(
            option: u32,
            relative_to_window: u32,
        ) -> *mut NSArray<NSDictionary<NSString, AnyObject>>;
        fn CGRectMakeWithDictionaryRepresentation(dict: *const AnyObject, rect: *mut NSRect) -> u8;
    }
    const ON_SCREEN_ONLY: u32 = 1 << 0;
    const EXCLUDE_DESKTOP: u32 = 1 << 4;

    struct Helper {
        app: AppHandle,
        panel: Retained<NSPanel>,
        view: Retained<DragView>,
        timer: Retained<NSTimer>,
        arrow: Retained<NSImageView>,
        chip: Retained<NSBox>,
        tint: Retained<NSBox>,
        bundle_url: Retained<NSURL>,
        icon: Retained<NSImage>,
        started: Instant,
        ticks: u32,
        /// On screen now (hidden while Settings isn't frontmost).
        shown: bool,
        hovered: bool,
    }

    thread_local! {
        static HELPER: RefCell<Option<Helper>> = const { RefCell::new(None) };
    }

    define_class!(
        // SAFETY: NSView has no subclassing requirements; all state lives in
        // `HELPER` on the main thread.
        #[unsafe(super(NSView))]
        #[thread_kind = MainThreadOnly]
        #[name = "ShivirAccessibilityDragView"]
        struct DragView;

        impl DragView {
            #[unsafe(method(isFlipped))]
            fn is_flipped(&self) -> bool {
                true
            }

            // The panel never becomes key, so the first click must start the drag.
            #[unsafe(method(acceptsFirstMouse:))]
            fn accepts_first_mouse(&self, _event: Option<&NSEvent>) -> bool {
                true
            }

            // Subviews are drawing only; every click lands here.
            #[unsafe(method(hitTest:))]
            fn hit_test(&self, _point: NSPoint) -> *mut NSView {
                self as *const Self as *mut NSView
            }

            #[unsafe(method(mouseDown:))]
            fn mouse_down(&self, event: &NSEvent) {
                let p = self.convertPoint_fromView(event.locationInWindow(), None);
                if contains(CLOSE, p) {
                    close();
                } else if contains(CHIP, p) {
                    NSCursor::closedHandCursor().set();
                    self.begin_drag(event);
                }
            }

            #[unsafe(method(mouseEntered:))]
            fn mouse_entered(&self, _event: &NSEvent) {
                // Cursor rects don't fire in a non-key panel; the tracking area does.
                NSCursor::openHandCursor().set();
                set_hovered(true);
            }

            #[unsafe(method(mouseExited:))]
            fn mouse_exited(&self, _event: &NSEvent) {
                NSCursor::arrowCursor().set();
                set_hovered(false);
            }

            #[unsafe(method(viewDidChangeEffectiveAppearance))]
            fn appearance_changed(&self) {
                // try_borrow: AppKit can call back while `tick` holds the helper.
                HELPER.with(|h| {
                    if let Ok(Some(h)) = h.try_borrow().as_deref() {
                        restyle(h);
                    }
                });
            }

            #[unsafe(method(dismiss:))]
            fn dismiss(&self, _sender: Option<&AnyObject>) {
                close();
            }

            #[unsafe(method(tick:))]
            fn tick(&self, _timer: &NSTimer) {
                tick();
            }
        }

        unsafe impl NSObjectProtocol for DragView {}

        unsafe impl NSDraggingSource for DragView {
            #[unsafe(method(draggingSession:sourceOperationMaskForDraggingContext:))]
            fn source_operation_mask(
                &self,
                _session: &NSDraggingSession,
                _context: NSDraggingContext,
            ) -> NSDragOperation {
                // Never Move or Delete: dropping on the Trash must not trash the app.
                NSDragOperation::Copy
            }

            #[unsafe(method(ignoreModifierKeysForDraggingSession:))]
            fn ignore_modifier_keys(&self, _session: &NSDraggingSession) -> bool {
                true
            }
        }
    );

    impl DragView {
        fn new(mtm: MainThreadMarker) -> Retained<Self> {
            let this = Self::alloc(mtm).set_ivars(());
            unsafe { msg_send![super(this), initWithFrame: rect(0.0, 0.0, W, H)] }
        }

        /// Drags the app bundle's file URL, shown as its icon, like a Finder drag.
        fn begin_drag(&self, event: &NSEvent) {
            let Some((url, icon)) =
                HELPER.with_borrow(|h| h.as_ref().map(|h| (h.bundle_url.clone(), h.icon.clone())))
            else {
                return;
            };
            let item = NSDraggingItem::initWithPasteboardWriter(
                NSDraggingItem::alloc(),
                ProtocolObject::from_ref(&*url),
            );
            let contents: &AnyObject = &icon;
            // SAFETY: an NSImage is valid dragging contents.
            unsafe { item.setDraggingFrame_contents(ICON, Some(contents)) };
            let session = self.beginDraggingSessionWithItems_event_source(
                &NSArray::from_retained_slice(&[item]),
                event,
                ProtocolObject::from_ref(self),
            );
            session.setAnimatesToStartingPositionsOnCancelOrFail(true);
        }
    }

    fn contains(r: NSRect, p: NSPoint) -> bool {
        p.x >= r.origin.x
            && p.x <= r.origin.x + r.size.width
            && p.y >= r.origin.y
            && p.y <= r.origin.y + r.size.height
    }

    pub fn show(app: AppHandle, title: String, close_label: String) -> Result<(), String> {
        let bundle = NSBundle::mainBundle().bundleURL();
        let is_app = bundle
            .path()
            .is_some_and(|p| p.to_string().ends_with(".app"));
        if !is_app {
            return Err("Not running from an .app bundle; nothing to drag".into());
        }
        forget_stale_grant();
        let handle = app.clone();
        app.run_on_main_thread(move || {
            if let Err(e) = present(handle, &title, &close_label) {
                log::error!("Accessibility drag helper failed: {e}");
            }
        })
        .map_err(|e| e.to_string())
    }

    /// Drops Shivir's own Accessibility rows before the drag. An ad-hoc
    /// signature changes with every build, so a row left by an older build
    /// shows "on" yet doesn't match this one, and dropping the app onto the
    /// list then adds nothing (seen live on 2026-12-01). Only called while
    /// untrusted, so no working grant is lost.
    fn forget_stale_grant() {
        // SAFETY: plain C call with no arguments.
        if unsafe { AXIsProcessTrusted() } != 0 {
            return;
        }
        let Some(id) = NSBundle::mainBundle().bundleIdentifier() else {
            return;
        };
        match std::process::Command::new("/usr/bin/tccutil")
            .args(["reset", "Accessibility", &id.to_string()])
            .output()
        {
            Ok(out) if out.status.success() => {}
            Ok(out) => log::warn!(
                "tccutil reset Accessibility failed: {}",
                String::from_utf8_lossy(&out.stderr).trim()
            ),
            Err(e) => log::warn!("tccutil reset Accessibility failed: {e}"),
        }
    }

    fn present(app: AppHandle, title: &str, close_label: &str) -> Result<(), String> {
        let mtm = MainThreadMarker::new().ok_or("not on the main thread")?;
        close();

        let bundle_url = NSBundle::mainBundle().bundleURL();
        let path = bundle_url.path().ok_or("the app bundle has no path")?;
        let workspace = NSWorkspace::sharedWorkspace();
        let icon = workspace.iconForFile(&path);
        let name = NSFileManager::defaultManager().displayNameAtPath(&path);

        let panel = NSPanel::initWithContentRect_styleMask_backing_defer(
            NSPanel::alloc(mtm),
            rect(0.0, 0.0, W, H),
            NSWindowStyleMask::Borderless | NSWindowStyleMask::NonactivatingPanel,
            NSBackingStoreType::Buffered,
            false,
        );
        // SAFETY: we own the panel and close it with orderOut, never `close`.
        unsafe { panel.setReleasedWhenClosed(false) };
        panel.setOpaque(false);
        panel.setBackgroundColor(Some(&NSColor::clearColor()));
        panel.setHasShadow(true);
        // Shivir stays in the background while the user works in Settings.
        panel.setHidesOnDeactivate(false);
        panel.setLevel(NSFloatingWindowLevel);
        panel.setCollectionBehavior(
            NSWindowCollectionBehavior::CanJoinAllSpaces
                | NSWindowCollectionBehavior::Stationary
                | NSWindowCollectionBehavior::IgnoresCycle
                | NSWindowCollectionBehavior::FullScreenAuxiliary,
        );
        panel.setAnimationBehavior(NSWindowAnimationBehavior::None);

        let view = DragView::new(mtm);
        panel.setContentView(Some(&view));

        let material =
            NSVisualEffectView::initWithFrame(NSVisualEffectView::alloc(mtm), rect(0.0, 0.0, W, H));
        material.setMaterial(NSVisualEffectMaterial::Popover);
        material.setBlendingMode(NSVisualEffectBlendingMode::BehindWindow);
        material.setState(NSVisualEffectState::Active);
        material.setWantsLayer(true);
        if let Some(layer) = material.layer() {
            layer.setCornerRadius(RADIUS);
            layer.setCornerCurve(unsafe { kCACornerCurveContinuous });
            layer.setMasksToBounds(true);
        }
        view.addSubview(&material);
        // The panel sits off the Settings window, over the desktop: without a
        // tint the blur turns muddy grey in light mode (Permiso tints 78%).
        // Coloured in `restyle`: a dynamic colour here kept its light value
        // after a live switch to dark.
        let tint = box_view(mtm, rect(0.0, 0.0, W, H), RADIUS);
        tint.setBorderWidth(1.0);
        view.addSubview(&tint);

        let arrow = symbol_view(
            mtm,
            "arrow.up",
            15.0,
            unsafe { NSFontWeightSemibold },
            ARROW,
        );
        view.addSubview(&arrow);
        if !workspace.accessibilityDisplayShouldReduceMotion() {
            bounce(&arrow);
        }

        let title = label(mtm, title, 13.5, unsafe { NSFontWeightMedium });
        // Muted, as in Flow, so the eye goes to the chip being dragged.
        title.setTextColor(Some(&NSColor::secondaryLabelColor()));
        place_label(
            &title,
            TITLE_X,
            ARROW,
            W - TITLE_X - (W - CLOSE.origin.x) - 8.0,
        );
        view.addSubview(&title);

        let close_bg = box_view(mtm, CLOSE, CLOSE.size.width / 2.0);
        close_bg.setFillColor(&NSColor::quaternaryLabelColor());
        close_bg.setBorderWidth(0.0);
        view.addSubview(&close_bg);
        let close_image = symbol_image("xmark", 9.0, unsafe { NSFontWeightSemibold });
        let close_button = unsafe {
            NSButton::buttonWithImage_target_action(
                &close_image,
                Some(&view),
                Some(sel!(dismiss:)),
                mtm,
            )
        };
        close_button.setBordered(false);
        close_button.setFrame(CLOSE);
        close_button.setContentTintColor(Some(&NSColor::secondaryLabelColor()));
        close_button.setToolTip(Some(&NSString::from_str(close_label)));
        close_button.setAccessibilityLabel(Some(&NSString::from_str(close_label)));
        view.addSubview(&close_button);

        let chip = box_view(mtm, CHIP, 12.0);
        chip.setBorderWidth(1.0);
        chip.setAccessibilityLabel(Some(&name));
        view.addSubview(&chip);
        let icon_view = NSImageView::imageViewWithImage(&icon, mtm);
        icon_view.setFrame(ICON);
        view.addSubview(&icon_view);
        let name_label = label(mtm, &name.to_string(), 14.0, unsafe {
            NSFontWeightSemibold
        });
        name_label.setTextColor(Some(&NSColor::labelColor()));
        place_label(
            &name_label,
            NAME_X,
            CHIP,
            CHIP.origin.x + CHIP.size.width - NAME_X - 12.0,
        );
        view.addSubview(&name_label);

        // SAFETY: the owner (the view) outlives the area, which it holds.
        let tracking = unsafe {
            NSTrackingArea::initWithRect_options_owner_userInfo(
                NSTrackingArea::alloc(),
                CHIP,
                NSTrackingAreaOptions::MouseEnteredAndExited | NSTrackingAreaOptions::ActiveAlways,
                Some(&view),
                None,
            )
        };
        view.addTrackingArea(&tracking);

        // SAFETY: `tick:` exists on DragView and takes the timer; invalidated in `close`.
        let timer = unsafe {
            NSTimer::scheduledTimerWithTimeInterval_target_selector_userInfo_repeats(
                TICK,
                &view,
                sel!(tick:),
                None,
                true,
            )
        };

        let helper = Helper {
            app,
            panel,
            view,
            timer,
            arrow,
            chip,
            tint,
            bundle_url,
            icon,
            started: Instant::now(),
            ticks: 0,
            shown: false,
            hovered: false,
        };
        restyle(&helper);
        HELPER.set(Some(helper));

        let url = NSURL::URLWithString(&NSString::from_str(SETTINGS_URL))
            .ok_or("bad System Settings URL")?;
        if !workspace.openURL(&url) {
            close();
            return Err("System Settings did not open".into());
        }
        Ok(())
    }

    /// Ends the helper. Safe to call from the panel's own methods: the views
    /// are released by the autorelease pool after the current event.
    fn close() {
        let Some(h) = HELPER.take() else { return };
        h.timer.invalidate();
        h.panel.orderOut(None);
        let _ = Retained::autorelease_ptr(h.panel);
        let _ = Retained::autorelease_ptr(h.view);
    }

    fn tick() {
        let Some(mtm) = MainThreadMarker::new() else {
            return;
        };
        enum End {
            Timeout,
            Granted(AppHandle),
        }
        let end = HELPER.with_borrow_mut(|h| {
            let h = h.as_mut()?;
            h.ticks += 1;
            if h.started.elapsed() > TIMEOUT {
                return Some(End::Timeout);
            }
            // SAFETY: plain C call with no arguments.
            if h.ticks % TRUST_EVERY == 0 && unsafe { AXIsProcessTrusted() } != 0 {
                return Some(End::Granted(h.app.clone()));
            }
            // Settings takes a moment to draw its window after it activates.
            let fallback = h.started.elapsed() > FALLBACK_AFTER;
            match settings_window(mtm, fallback) {
                Some((settings, visible)) => {
                    let (x, y) = anchor(settings, visible, (W, H));
                    h.panel.setFrameOrigin(NSPoint::new(x, y));
                    if !h.shown {
                        h.shown = true;
                        h.panel.setAlphaValue(0.0);
                        h.panel.orderFrontRegardless();
                        NSAnimationContext::beginGrouping();
                        NSAnimationContext::currentContext().setDuration(0.18);
                        h.panel.animator().setAlphaValue(1.0);
                        NSAnimationContext::endGrouping();
                    }
                }
                None if h.shown => {
                    h.shown = false;
                    h.panel.orderOut(None);
                }
                None => {}
            }
            None
        });
        match end {
            Some(End::Timeout) => close(),
            Some(End::Granted(app)) => {
                close();
                // Back to onboarding, which now shows the grant.
                crate::show_main_window(&app);
            }
            None => {}
        }
    }

    /// The frontmost System Settings window and its screen's visible frame,
    /// in AppKit coordinates. None unless Settings is the frontmost app, or
    /// while its window can't be found and `fallback` is off.
    fn settings_window(mtm: MainThreadMarker, fallback: bool) -> Option<(Rect, Rect)> {
        let front = NSWorkspace::sharedWorkspace().frontmostApplication()?;
        if front.bundleIdentifier()?.to_string() != SETTINGS_BUNDLE_ID {
            return None;
        }
        let screens = NSScreen::screens(mtm);
        // Global CG coordinates hang from the primary screen's top left.
        let primary_h = screens.firstObject()?.frame().size.height;
        let window = largest_window(front.processIdentifier()).map(|r| Rect {
            x: r.origin.x,
            y: primary_h - r.origin.y - r.size.height,
            w: r.size.width,
            h: r.size.height,
        });
        let main = NSScreen::mainScreen(mtm)?.visibleFrame();
        // shortcut: no window found (a CGWindowList change) -> assume a centred one, as Permiso does.
        let window = window.or(fallback.then_some(Rect {
            x: main.origin.x + 80.0,
            y: main.origin.y + 70.0,
            w: main.size.width - 160.0,
            h: main.size.height - 140.0,
        }))?;
        let centre = (window.x + window.w / 2.0, window.y + window.h / 2.0);
        let visible = screens
            .iter()
            .map(|s| s.visibleFrame())
            .find(|f| contains(*f, NSPoint::new(centre.0, centre.1)))
            .unwrap_or(main);
        Some((
            window,
            Rect {
                x: visible.origin.x,
                y: visible.origin.y,
                w: visible.size.width,
                h: visible.size.height,
            },
        ))
    }

    /// The process's largest normal on-screen window, in CG coordinates.
    /// Bounds and owner need no Screen Recording permission.
    fn largest_window(pid: i32) -> Option<NSRect> {
        // SAFETY: a Copy function returns +1, which `from_raw` takes over.
        let list = unsafe {
            Retained::from_raw(CGWindowListCopyWindowInfo(
                ON_SCREEN_ONLY | EXCLUDE_DESKTOP,
                0,
            ))
        }?;
        let number = |info: &NSDictionary<NSString, AnyObject>, key: &NSString| {
            info.objectForKey(key)
                .and_then(|v| v.downcast::<NSNumber>().ok())
                .map(|n| n.as_i64())
        };
        list.iter()
            .filter(|info| number(info, ns_string!("kCGWindowOwnerPID")) == Some(pid as i64))
            .filter(|info| number(info, ns_string!("kCGWindowLayer")) == Some(0))
            .filter_map(|info| {
                let bounds = info.objectForKey(ns_string!("kCGWindowBounds"))?;
                let mut r = NSRect::ZERO;
                // SAFETY: kCGWindowBounds is a CFDictionary rect representation.
                let ok = unsafe {
                    CGRectMakeWithDictionaryRepresentation(Retained::as_ptr(&bounds), &mut r)
                };
                (ok != 0 && r.size.width > 320.0 && r.size.height > 240.0).then_some(r)
            })
            .max_by(|a, b| {
                (a.size.width * a.size.height).total_cmp(&(b.size.width * b.size.height))
            })
    }

    fn set_hovered(hovered: bool) {
        HELPER.with(|h| {
            if let Ok(Some(h)) = h.try_borrow_mut().as_deref_mut() {
                h.hovered = hovered;
                restyle(h);
            }
        });
    }

    /// Colours that differ between light and dark: Shivir's teal accent and
    /// the chip, which lifts off the panel in both.
    fn restyle(h: &Helper) {
        let dark = h
            .view
            .effectiveAppearance()
            .bestMatchFromAppearancesWithNames(&NSArray::from_slice(&[
                unsafe { NSAppearanceNameAqua },
                unsafe { NSAppearanceNameDarkAqua },
            ]))
            .is_some_and(|n| &*n == unsafe { NSAppearanceNameDarkAqua });
        let rgb = |r: u8, g: u8, b: u8, a: f64| {
            NSColor::colorWithSRGBRed_green_blue_alpha(
                r as f64 / 255.0,
                g as f64 / 255.0,
                b as f64 / 255.0,
                a,
            )
        };
        // Accent: --sv-accent in src/styles/shivir.css. Panel: about macOS's
        // window background in each mode.
        let (accent, fill, line, panel) = if dark {
            (
                (143, 208, 221),
                rgb(255, 255, 255, if h.hovered { 0.11 } else { 0.07 }),
                rgb(255, 255, 255, 0.1),
                rgb(44, 44, 46, 0.8),
            )
        } else {
            (
                (39, 110, 128),
                rgb(255, 255, 255, if h.hovered { 1.0 } else { 0.8 }),
                rgb(0, 0, 0, 0.1),
                rgb(236, 236, 236, 0.78),
            )
        };
        h.tint.setFillColor(&panel);
        h.tint.setBorderColor(&line);
        let accent_color = |a| rgb(accent.0, accent.1, accent.2, a);
        h.arrow.setContentTintColor(Some(&accent_color(1.0)));
        h.chip.setFillColor(&fill);
        let border = if h.hovered { accent_color(0.55) } else { line };
        h.chip.setBorderColor(&border);
    }

    fn box_view(mtm: MainThreadMarker, frame: NSRect, radius: f64) -> Retained<NSBox> {
        let b = NSBox::initWithFrame(NSBox::alloc(mtm), frame);
        b.setBoxType(NSBoxType::Custom);
        b.setTitlePosition(NSTitlePosition::NoTitle);
        b.setCornerRadius(radius);
        b
    }

    fn label(mtm: MainThreadMarker, text: &str, size: f64, weight: f64) -> Retained<NSTextField> {
        let l = NSTextField::labelWithString(&NSString::from_str(text), mtm);
        l.setFont(Some(&NSFont::systemFontOfSize_weight(size, weight)));
        l.setLineBreakMode(NSLineBreakMode::ByTruncatingTail);
        l
    }

    /// Vertically centres a one-line label on `row`.
    fn place_label(l: &NSTextField, x: f64, row: NSRect, width: f64) {
        let h = l.intrinsicContentSize().height;
        l.setFrame(rect(
            x,
            row.origin.y + (row.size.height - h) / 2.0,
            width,
            h,
        ));
    }

    fn symbol_image(name: &str, size: f64, weight: f64) -> Retained<NSImage> {
        let config = NSImageSymbolConfiguration::configurationWithPointSize_weight(size, weight);
        NSImage::imageWithSystemSymbolName_accessibilityDescription(&NSString::from_str(name), None)
            .and_then(|i| i.imageWithSymbolConfiguration(&config))
            .unwrap_or_default()
    }

    fn symbol_view(
        mtm: MainThreadMarker,
        name: &str,
        size: f64,
        weight: f64,
        frame: NSRect,
    ) -> Retained<NSImageView> {
        let v = NSImageView::imageViewWithImage(&symbol_image(name, size, weight), mtm);
        v.setFrame(frame);
        v.setWantsLayer(true);
        v
    }

    /// The arrow nudges up and back (Flow: 6 px over 1.6 s); off with Reduce Motion.
    fn bounce(view: &NSImageView) {
        let Some(layer) = view.layer() else { return };
        let anim =
            CABasicAnimation::animationWithKeyPath(Some(ns_string!("transform.translation.y")));
        // SAFETY: NSNumber is a valid CABasicAnimation value.
        unsafe {
            anim.setFromValue(Some(&NSNumber::new_f64(0.0)));
            // The content view is flipped, so negative is up.
            anim.setToValue(Some(&NSNumber::new_f64(-4.0)));
        }
        anim.setDuration(0.8);
        anim.setAutoreverses(true);
        anim.setRepeatCount(f32::INFINITY);
        anim.setTimingFunction(Some(&CAMediaTimingFunction::functionWithName(unsafe {
            kCAMediaTimingFunctionEaseInEaseOut
        })));
        layer.addAnimation_forKey(&anim, Some(ns_string!("bounce")));
    }
}

#[cfg(test)]
mod tests {
    use super::{anchor, Rect};

    const SCREEN: Rect = Rect {
        x: 0.0,
        y: 0.0,
        w: 1512.0,
        h: 944.0,
    };

    #[test]
    fn sits_under_the_content_pane() {
        let settings = Rect {
            x: 300.0,
            y: 200.0,
            w: 715.0,
            h: 600.0,
        };
        // Content pane 300+215..1015 (500 wide), panel 440 centred in it,
        // 12 below the window's bottom edge (200 - 12 - 112).
        assert_eq!(anchor(settings, SCREEN, (440.0, 112.0)), (545.0, 76.0));
    }

    #[test]
    fn no_room_below_overlaps_the_window_bottom() {
        let settings = Rect {
            x: 300.0,
            y: 60.0,
            w: 715.0,
            h: 700.0,
        };
        assert_eq!(anchor(settings, SCREEN, (440.0, 112.0)), (545.0, 8.0));
    }

    #[test]
    fn narrow_window_centres_on_the_whole_window() {
        let settings = Rect {
            x: 300.0,
            y: 200.0,
            w: 500.0,
            h: 600.0,
        };
        assert_eq!(anchor(settings, SCREEN, (440.0, 112.0)), (330.0, 76.0));
    }

    #[test]
    fn stays_on_screen() {
        let settings = Rect {
            x: -400.0,
            y: -300.0,
            w: 715.0,
            h: 600.0,
        };
        assert_eq!(anchor(settings, SCREEN, (440.0, 112.0)), (8.0, 8.0));
    }
}
