//! Keeps handy-keys' event tap thread prompt while Shivir runs hidden.
//!
//! The tap is listen-only (see the patch in `vendor/handy-keys`), so a slow tap thread
//! no longer lags anyone else's input, but it still delays our own fn press and
//! release. Shivir usually runs hidden, where macOS may App Nap it, and handy-keys
//! starts its threads at the default QoS; under memory pressure the tap thread then
//! wakes late (0.67 s to 3.7 s per event were measured on this Mac in 2026-11).
//!
//! - [`begin_no_nap`] holds a user-initiated activity, which keeps App Nap off;
//! - [`boost_new_threads`] raises the threads handy-keys spawns to user-interactive QoS.
//!
//! Wispr Flow's helper also holds an activity: `.re/flow-desktop/pretty/helper/Wispr
//! Flow.strings.txt:2767` (beginActivityWithOptions:reason:).

pub use imp::*;

#[cfg(target_os = "macos")]
mod imp {
    use std::ffi::c_void;
    use std::sync::Once;

    const QOS_CLASS_USER_INTERACTIVE: u32 = 0x21;

    extern "C" {
        static mach_task_self_: u32;
        fn task_threads(task: u32, list: *mut *mut u32, count: *mut u32) -> i32;
        fn vm_deallocate(task: u32, address: usize, size: usize) -> i32;
        fn mach_port_deallocate(task: u32, name: u32) -> i32;
        fn pthread_from_mach_thread_np(port: u32) -> usize;
        fn pthread_override_qos_class_start_np(thread: usize, qos: u32, relpri: i32)
            -> *mut c_void;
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
            // shortcut: held for the life of the process, even after a switch to Tauri
            // shortcuts; end it there if never napping shows up in energy reports.
            std::mem::forget(activity);
        });
    }

    /// Runs `spawn` and raises every thread it leaves behind to user-interactive QoS.
    /// handy-keys starts its tap thread with a plain `thread::spawn`, which macOS runs at
    /// QOS_CLASS_DEFAULT (sys/qos.h), so this is the only way in without changing it.
    ///
    /// shortcut: a thread another part of the app starts during `spawn` is raised too, and
    /// each override is held for the life of its thread (one per handy-keys start). Set
    /// the QoS inside the vendored handy-keys tap thread if either ever matters.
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
}

#[cfg(not(target_os = "macos"))]
mod imp {
    pub fn begin_no_nap() {}

    pub fn boost_new_threads<T>(spawn: impl FnOnce() -> T) -> T {
        spawn()
    }
}
