//! Keeps a slow handy-keys event tap from lagging input for the whole system.
//!
//! handy-keys installs a filtering (`Default`) CGEventTap on key and mouse-button
//! events, so WindowServer holds every click and key press until the tap's callback
//! returns. Shivir usually runs hidden, where macOS may App Nap it, and the tap thread
//! starts at the default QoS. Under memory or CPU pressure the callback then wakes late
//! (0.67 s and 1.7 s per event were measured on 2026-11-28), and clicks lag everywhere.
//!
//! Three guards while handy-keys runs:
//! - [`begin_no_nap`] holds a user-initiated activity, which keeps App Nap off;
//! - [`boost_new_threads`] raises the threads handy-keys spawns to user-interactive QoS;
//! - [`start`] polls WindowServer's latency figure for our filtering taps. When it stays
//!   high, the watchdog stops the tap for the rest of the session. The Carbon shadows that
//!   cover Secure Input (`secure_input::reconcile_fallback`) then carry the shortcuts.
//!   fn has no Carbon form, so an fn binding stays off until restart; the pill still works.
//!
//! Wispr Flow's helper also reads the tap list in a tap watchdog and holds an activity:
//! `.re/flow-desktop/pretty/helper/Wispr Flow.strings.txt:443` (TapWatchdog), `:2767`
//! (beginActivityWithOptions:reason:), `:6194`-`:6203` (CGEventTapInformation fields).
//! Its limits come from a remote payload (`pretty/main/index.js:144379`
//! pollIntervalSeconds, stormThreshold) whose values we cannot see, so ours are our own.

pub use imp::*;

/// A click held this long is plainly broken. On a Mac deep in swap a trivial tap still
/// shows spikes near 100 ms, so the limit sits well above that.
#[cfg_attr(not(target_os = "macos"), allow(dead_code))]
const LIMIT_USEC: f32 = 250_000.0;
/// Fresh readings over the limit in a row before the tap is stopped.
#[cfg_attr(not(target_os = "macos"), allow(dead_code))]
const STRIKES: u32 = 3;

/// WindowServer's figure is a running average of the last few events (measured: it rises
/// toward a 40 ms callback within 4 events and falls back within about 12), and it only
/// moves when an event passes. So readings equal to the previous poll are not counted.
#[cfg_attr(not(target_os = "macos"), allow(dead_code))]
fn next_strikes(strikes: u32, fresh: &[f32]) -> u32 {
    if fresh.iter().any(|&usec| usec > LIMIT_USEC) {
        strikes + 1
    } else if fresh.is_empty() {
        strikes
    } else {
        0
    }
}

#[cfg(target_os = "macos")]
mod imp {
    use super::{next_strikes, LIMIT_USEC, STRIKES};
    use crate::shortcut::handy_keys::HandyKeysState;
    use log::warn;
    use std::ffi::c_void;
    use std::sync::atomic::{AtomicBool, Ordering};
    use std::sync::Once;
    use std::time::{Duration, Instant, SystemTime};
    use tauri::{AppHandle, Manager};

    /// Each poll is a WindowServer round trip, so keep them rare. handy-keys dropped a 10 Hz
    /// CGEventTapIsEnabled poll that leaked kernel vouchers (cjpais/Handy#1827).
    const POLL: Duration = Duration::from_secs(3);
    /// Flow's watchdog also exempts a span after wake (TapWatchdogPayload
    /// wakeExemptSeconds); its value is remote, so this one is ours.
    const WAKE_EXEMPT: Duration = Duration::from_secs(30);
    const OPTION_DEFAULT: u32 = 0; // kCGEventTapOptionDefault: a filtering tap
    const QOS_CLASS_USER_INTERACTIVE: u32 = 0x21;

    static TRIPPED: AtomicBool = AtomicBool::new(false);

    /// `CGEventTapInformation`; the asserts below match the C header (clang, macOS 27).
    #[repr(C)]
    #[derive(Clone, Copy, Default)]
    #[allow(dead_code)] // every field is needed for the layout, not all are read
    struct TapInfo {
        id: u32,
        tap_point: u32,
        options: u32,
        events_of_interest: u64,
        tapping_process: i32,
        process_being_tapped: i32,
        enabled: bool,
        min_usec_latency: f32,
        avg_usec_latency: f32,
        max_usec_latency: f32,
    }
    const _: () = assert!(
        std::mem::size_of::<TapInfo>() == 48
            && std::mem::offset_of!(TapInfo, tapping_process) == 24
            && std::mem::offset_of!(TapInfo, enabled) == 32
            && std::mem::offset_of!(TapInfo, avg_usec_latency) == 40
    );

    #[link(name = "CoreGraphics", kind = "framework")]
    extern "C" {
        fn CGGetEventTapList(max: u32, list: *mut TapInfo, count: *mut u32) -> i32;
    }

    extern "C" {
        static mach_task_self_: u32;
        fn task_threads(task: u32, list: *mut *mut u32, count: *mut u32) -> i32;
        fn vm_deallocate(task: u32, address: usize, size: usize) -> i32;
        fn mach_port_deallocate(task: u32, name: u32) -> i32;
        fn pthread_from_mach_thread_np(port: u32) -> usize;
        fn pthread_override_qos_class_start_np(thread: usize, qos: u32, relpri: i32)
            -> *mut c_void;
    }

    /// Whether the watchdog stopped the tap; handy-keys calls are then no-ops.
    pub fn tripped() -> bool {
        TRIPPED.load(Ordering::SeqCst)
    }

    /// Keeps App Nap from throttling the process that owns the tap.
    pub fn begin_no_nap() {
        static ONCE: Once = Once::new();
        ONCE.call_once(|| {
            use objc2_foundation::{NSActivityOptions, NSProcessInfo, NSString};
            let reason = NSString::from_str("Global shortcuts read the keyboard event tap");
            let activity = NSProcessInfo::processInfo().beginActivityWithOptions_reason(
                NSActivityOptions::UserInitiatedAllowingIdleSystemSleep,
                &reason,
            );
            // shortcut: held for the life of the process, even after a trip or a switch to
            // Tauri shortcuts; end it there if never napping shows up in energy reports.
            std::mem::forget(activity);
        });
    }

    /// Runs `spawn` and raises every thread it leaves behind to user-interactive QoS.
    /// handy-keys starts its tap thread with a plain `thread::spawn`, which macOS runs at
    /// QOS_CLASS_DEFAULT (sys/qos.h), so this is the only way in without forking it.
    ///
    /// shortcut: a thread another part of the app starts during `spawn` is raised too, and
    /// each override is held for the life of its thread (one per handy-keys start). Fork
    /// handy-keys to set the QoS inside its tap thread if either ever matters.
    pub fn boost_new_threads<T>(spawn: impl FnOnce() -> T) -> T {
        let before = ThreadPorts::snapshot();
        let out = spawn();
        let after = ThreadPorts::snapshot();
        let mut raised = 0;
        for &port in after.0.iter().filter(|port| !before.0.contains(port)) {
            // SAFETY: `after` holds a send right for `port`, so the name still means the
            // same thread here; the override lasts as long as that thread.
            unsafe {
                let thread = pthread_from_mach_thread_np(port);
                if thread != 0
                    && !pthread_override_qos_class_start_np(thread, QOS_CLASS_USER_INTERACTIVE, 0)
                        .is_null()
                {
                    raised += 1;
                }
            }
        }
        log::debug!("Raised {raised} new thread(s) to user-interactive QoS");
        out
    }

    /// The task's thread ports from `task_threads`, with the send rights it returned held
    /// until drop so a name cannot be reused while it is compared and looked up.
    struct ThreadPorts(Vec<u32>);

    impl ThreadPorts {
        fn snapshot() -> Self {
            let mut list: *mut u32 = std::ptr::null_mut();
            let mut count = 0u32;
            // SAFETY: standard task_threads use; the array is copied and released here,
            // the rights in Drop.
            unsafe {
                let task = mach_task_self_;
                if task_threads(task, &mut list, &mut count) != 0 || list.is_null() {
                    return Self(Vec::new());
                }
                let ports = std::slice::from_raw_parts(list, count as usize).to_vec();
                vm_deallocate(
                    task,
                    list as usize,
                    count as usize * std::mem::size_of::<u32>(),
                );
                Self(ports)
            }
        }
    }

    impl Drop for ThreadPorts {
        fn drop(&mut self) {
            for &port in &self.0 {
                // SAFETY: releases the one send right task_threads gave for each port.
                unsafe { mach_port_deallocate(mach_task_self_, port) };
            }
        }
    }

    /// Starts the watchdog once per process.
    pub fn start(app: &AppHandle) {
        static STARTED: AtomicBool = AtomicBool::new(false);
        if STARTED.swap(true, Ordering::SeqCst) {
            return;
        }
        let app = app.clone();
        if let Err(e) = std::thread::Builder::new()
            .name("tap-watchdog".into())
            .spawn(move || watch(app))
        {
            warn!("Event tap watchdog not started: {e}");
        }
    }

    fn watch(app: AppHandle) {
        let pid = std::process::id() as i32;
        let mut last: Vec<(u32, f32)> = Vec::new();
        let mut strikes = 0;
        let (mut wall, mut uptime) = (SystemTime::now(), Instant::now());
        let mut exempt_until = uptime;
        loop {
            std::thread::sleep(POLL);
            // Instant stops while the Mac sleeps and SystemTime does not. Right after a
            // wake every process pages back in and the first events are slow for reasons
            // that are not ours, so readings then do not count.
            let (now_wall, now_uptime) = (SystemTime::now(), Instant::now());
            let asleep = now_wall
                .duration_since(wall)
                .unwrap_or_default()
                .saturating_sub(now_uptime - uptime);
            (wall, uptime) = (now_wall, now_uptime);
            if asleep > POLL {
                exempt_until = now_uptime + WAKE_EXEMPT;
            }
            // A failed read keeps the last sample, so a stale figure is never counted twice.
            let Some(taps) = own_filtering_taps(pid) else {
                continue;
            };
            let fresh: Vec<f32> = taps
                .iter()
                .filter(|tap| !last.contains(tap))
                .map(|&(_, usec)| usec)
                .collect();
            last = taps;
            if now_uptime < exempt_until {
                strikes = 0;
                continue;
            }
            strikes = next_strikes(strikes, &fresh);
            if strikes >= STRIKES {
                let worst = fresh.iter().copied().fold(0.0, f32::max);
                trip(&app, worst);
                return;
            }
        }
    }

    /// (tap id, average latency in µs) for this process's enabled filtering taps, or None
    /// when WindowServer could not be read.
    fn own_filtering_taps(pid: i32) -> Option<Vec<(u32, f32)>> {
        let mut count = 0u32;
        // SAFETY: the first call only counts; the second fills a buffer of that length.
        unsafe {
            if CGGetEventTapList(0, std::ptr::null_mut(), &mut count) != 0 {
                return None;
            }
            let mut list = vec![TapInfo::default(); count as usize];
            if count > 0 && CGGetEventTapList(count, list.as_mut_ptr(), &mut count) != 0 {
                return None;
            }
            list.truncate(count as usize);
            Some(
                list.into_iter()
                    .filter(|t| {
                        t.tapping_process == pid && t.options == OPTION_DEFAULT && t.enabled
                    })
                    .map(|t| (t.id, t.avg_usec_latency))
                    .collect(),
            )
        }
    }

    fn trip(app: &AppHandle, usec: f32) {
        warn!(
            "Keyboard event tap stayed slow ({:.0} ms per event, limit {:.0} ms): \
             stopping handy-keys for this session; Carbon shortcuts take over, fn needs a restart",
            usec / 1000.0,
            LIMIT_USEC / 1000.0
        );
        TRIPPED.store(true, Ordering::SeqCst);
        // Joins the manager thread, which first finishes any shortcut handler it is in
        // (a cancel stops the recorder), so the tap can outlive this call by that much.
        if let Some(state) = app.try_state::<HandyKeysState>() {
            state.shutdown();
        }
        // shortcut: a push-to-talk key held across the trip gets no release from Carbon,
        // so that take ends on the next press or the pill's stop; hand the held take to
        // the coordinator here if trips turn out to happen mid-dictation.
        crate::secure_input::reconcile_fallback(app);
    }
}

#[cfg(not(target_os = "macos"))]
mod imp {
    pub fn tripped() -> bool {
        false
    }

    pub fn begin_no_nap() {}

    pub fn boost_new_threads<T>(spawn: impl FnOnce() -> T) -> T {
        spawn()
    }

    pub fn start(_app: &tauri::AppHandle) {}
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn strikes_count_only_fresh_slow_readings() {
        assert_eq!(next_strikes(0, &[300_000.0]), 1);
        assert_eq!(next_strikes(1, &[90.0, 400_000.0]), 2);
        // No new events: the stale figure neither adds nor clears a strike.
        assert_eq!(next_strikes(2, &[]), 2);
        // A fast fresh reading clears the run.
        assert_eq!(next_strikes(2, &[120.0]), 0);
        assert_eq!(next_strikes(0, &[LIMIT_USEC]), 0);
    }
}
