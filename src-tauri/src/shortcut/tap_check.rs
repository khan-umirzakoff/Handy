//! Asks WindowServer whether it accepts input events from this process before
//! handy-keys installs its event tap.
//!
//! handy-keys uses a filtering (`Default`) CGEventTap on key and mouse-button
//! events, so every event it sees must be accepted back by WindowServer. When
//! macOS has not granted this binary event posting (seen with a `target/debug`
//! build launched from a terminal or agent), WindowServer logs "Sender is
//! prohibited from synthesizing events" and drops each one: clicks and most keys
//! die system-wide while the cursor still moves, until the process exits.
//! `AXIsProcessTrusted` and `CGPreflightPostEventAccess` can still return true
//! then, because they answer for the launching process, so the check below asks
//! WindowServer itself: post a marked no-op mouse move and see whether a
//! listen-only tap receives it.

#[cfg(target_os = "macos")]
pub fn ensure_events_accepted() -> Result<(), String> {
    // Own thread, so the run loop pumped here is never the app's main loop.
    std::thread::spawn(macos::probe)
        .join()
        .map_err(|_| "event tap self-test panicked".to_string())?
}

#[cfg(not(target_os = "macos"))]
pub fn ensure_events_accepted() -> Result<(), String> {
    Ok(())
}

#[cfg(target_os = "macos")]
mod macos {
    use std::ffi::c_void;
    use std::ptr::null_mut;
    use std::sync::atomic::{AtomicBool, Ordering};
    use std::time::{Duration, Instant};

    type CFTypeRef = *mut c_void;
    type CFStringRef = *const c_void;
    type TapCallback = unsafe extern "C" fn(CFTypeRef, u32, CFTypeRef, *mut c_void) -> CFTypeRef;

    #[repr(C)]
    #[derive(Clone, Copy)]
    struct CGPoint {
        x: f64,
        y: f64,
    }

    const HID_EVENT_TAP: u32 = 0; // kCGHIDEventTap
    const SESSION_EVENT_TAP: u32 = 1; // kCGSessionEventTap
    const TAIL_APPEND_EVENT_TAP: u32 = 1; // kCGTailAppendEventTap
    const LISTEN_ONLY: u32 = 1; // kCGEventTapOptionListenOnly
    const MOUSE_MOVED: u32 = 5; // kCGEventMouseMoved
    const LEFT_BUTTON: u32 = 0; // kCGMouseButtonLeft
    const SOURCE_USER_DATA: u32 = 42; // kCGEventSourceUserData
    const MARKER: i64 = 0x5348_4956_4952; // "SHIVIR"
    const RUN_LOOP_FINISHED: i32 = 1; // kCFRunLoopRunFinished
    /// A second post covers a loaded machine; a refusal costs ATTEMPTS seconds once.
    const ATTEMPTS: u32 = 2;
    const WAIT_PER_ATTEMPT: Duration = Duration::from_secs(1);

    #[link(name = "CoreGraphics", kind = "framework")]
    extern "C" {
        fn CGEventTapCreate(
            tap: u32,
            place: u32,
            options: u32,
            events_of_interest: u64,
            callback: TapCallback,
            user_info: *mut c_void,
        ) -> CFTypeRef;
        fn CGEventCreate(source: CFTypeRef) -> CFTypeRef;
        fn CGEventGetLocation(event: CFTypeRef) -> CGPoint;
        fn CGEventCreateMouseEvent(
            source: CFTypeRef,
            mouse_type: u32,
            location: CGPoint,
            button: u32,
        ) -> CFTypeRef;
        fn CGEventSetIntegerValueField(event: CFTypeRef, field: u32, value: i64);
        fn CGEventGetIntegerValueField(event: CFTypeRef, field: u32) -> i64;
        fn CGEventPost(tap: u32, event: CFTypeRef);
    }

    #[link(name = "CoreFoundation", kind = "framework")]
    extern "C" {
        static kCFRunLoopDefaultMode: CFStringRef;
        fn CFMachPortCreateRunLoopSource(
            allocator: CFTypeRef,
            port: CFTypeRef,
            order: isize,
        ) -> CFTypeRef;
        fn CFMachPortInvalidate(port: CFTypeRef);
        fn CFRunLoopGetCurrent() -> CFTypeRef;
        fn CFRunLoopAddSource(run_loop: CFTypeRef, source: CFTypeRef, mode: CFStringRef);
        fn CFRunLoopRunInMode(mode: CFStringRef, seconds: f64, return_after_handled: u8) -> i32;
        fn CFRelease(cf: *const c_void);
    }

    unsafe extern "C" fn on_event(
        _proxy: CFTypeRef,
        event_type: u32,
        event: CFTypeRef,
        user_info: *mut c_void,
    ) -> CFTypeRef {
        if event_type == MOUSE_MOVED
            && CGEventGetIntegerValueField(event, SOURCE_USER_DATA) == MARKER
        {
            (*(user_info as *const AtomicBool)).store(true, Ordering::SeqCst);
        }
        event
    }

    /// Posts a mouse move to where the cursor already is, tagged with MARKER.
    unsafe fn post_marked_mouse_move() {
        let current = CGEventCreate(null_mut());
        if current.is_null() {
            return;
        }
        let location = CGEventGetLocation(current);
        CFRelease(current);

        let event = CGEventCreateMouseEvent(null_mut(), MOUSE_MOVED, location, LEFT_BUTTON);
        if event.is_null() {
            return;
        }
        CGEventSetIntegerValueField(event, SOURCE_USER_DATA, MARKER);
        CGEventPost(HID_EVENT_TAP, event);
        CFRelease(event);
    }

    pub(super) fn probe() -> Result<(), String> {
        let seen = AtomicBool::new(false);

        // SAFETY: CoreGraphics/CoreFoundation calls on this thread's own run
        // loop. `seen` outlives the tap, which is invalidated before returning.
        unsafe {
            let tap = CGEventTapCreate(
                SESSION_EVENT_TAP,
                TAIL_APPEND_EVENT_TAP,
                LISTEN_ONLY,
                1 << MOUSE_MOVED,
                on_event,
                &seen as *const AtomicBool as *mut c_void,
            );
            if tap.is_null() {
                return Err("could not create a listen-only event tap".into());
            }
            let source = CFMachPortCreateRunLoopSource(null_mut(), tap, 0);
            if source.is_null() {
                CFMachPortInvalidate(tap);
                CFRelease(tap);
                return Err("could not attach the event tap to a run loop".into());
            }
            CFRunLoopAddSource(CFRunLoopGetCurrent(), source, kCFRunLoopDefaultMode);

            'attempts: for _ in 0..ATTEMPTS {
                post_marked_mouse_move();
                let deadline = Instant::now() + WAIT_PER_ATTEMPT;
                while !seen.load(Ordering::SeqCst) {
                    let left = deadline.saturating_duration_since(Instant::now());
                    if left.is_zero() {
                        break;
                    }
                    // Finished means the tap source is gone; waiting would only spin.
                    if CFRunLoopRunInMode(kCFRunLoopDefaultMode, left.as_secs_f64(), 1)
                        == RUN_LOOP_FINISHED
                    {
                        break 'attempts;
                    }
                }
                if seen.load(Ordering::SeqCst) {
                    break;
                }
            }

            CFMachPortInvalidate(tap);
            CFRelease(source);
            CFRelease(tap);
        }

        if seen.load(Ordering::SeqCst) {
            Ok(())
        } else {
            let exe = std::env::current_exe()
                .map(|p| p.display().to_string())
                .unwrap_or_else(|_| "this app".into());
            Err(format!(
                "macOS rejects input events from {exe}, so a keyboard tap would swallow every \
                 click and key press. Grant it Accessibility in System Settings"
            ))
        }
    }
}

#[cfg(all(test, target_os = "macos"))]
mod tests {
    // Needs a logged-in GUI session with event posting allowed for the test
    // runner; under an app bundle without that grant it must return Err.
    #[test]
    #[ignore]
    fn windowserver_accepts_our_events() {
        assert_eq!(super::ensure_events_accepted(), Ok(()));
    }
}
