# shivir-pill

Shivir's recording pill as a native Rust/GPUI sidecar. It replaces the webview overlay
(`src/overlay/Bar.tsx` + `bar.css`, `src-tauri/src/overlay.rs`) with the same Wispr Flow 1:1
behaviour and motion. Spec and protocol: `research/pill-gpui-spec.md`; numbers and timings:
`research/flow-pill-motion.md` (the `§n` in code comments) and `research/ux-spec.md` §3–§8.

A standalone cargo project, not in the src-tauri workspace. GPUI is `gpui-kit = "=0.11.0"`
(pins `gpui-pre` 0.3.14) without its component library: the pill draws its own chrome.

| File | What |
|---|---|
| `src/protocol.rs` | NDJSON message types (`In`, `Out`), parsing, tests |
| `src/model.rs` | The state machine and geometry, no GPUI: states, hover debounce, tips, toasts, drag and dock, move hint, catch rects, timers. Most tests live here |
| `src/view.rs` | GPUI rendering and motion; runs the model's effects |
| `src/native.rs` | macOS window rules, placement, hit test inputs, Esc monitor |
| `src/i18n.rs` | The app's `src/i18n/locales/*/translation.json`, embedded by `build.rs`; notice codes as `src/lib/notices.ts` maps them |
| `src/io.rs` | stdin reader thread, stdout writer, stderr logs |
| `src/capture.rs` | Headless PNG capture |

## Run modes

```sh
cargo build --release -j 2       # target/release/shivir-pill
shivir-pill                      # the sidecar: NDJSON on stdin/stdout, logs on stderr
shivir-pill --demo               # a scripted loop of every state, no parent (opens the real window)
shivir-pill --capture <dir>      # every state to PNG, headless, no window on screen
cargo test                       # protocol, model, i18n and motion helpers
```

`--capture` needs the default `capture` feature (`gpui-kit/test-support`). A bundle build that
must not carry it: `cargo build --release --no-default-features`.

Captures are 2× PNGs named `<nn>-<state>-<edge>-<light|dark>.png`: resting, ready (with the
"Gapiring fn" tip), ptt with level, popo (hovering stop), processing, error, a notice, the paste
card, the drag overlay with zones and ghost (1440×900 display, 33 pt menu bar), and the move hint;
each at the bottom and the left edge, over a light and a dark backdrop (the pill is transparent;
Flow's bar has no light or dark variant, so the backdrop is what changes). Strings are Uzbek.

## Protocol (version 1)

One JSON object per line, type in `t`. Unknown types are logged and ignored; a bad line
(including invalid UTF-8) is logged (type only, never its text), answered with a `log` message
and skipped. A line longer than 1 MB is dropped up to its newline, and reading resumes. When
stdin ends for any reason (EOF, a read error, the reader thread panicking) the pill quits at
once, without working through queued input.

After `ready` the parent replays `hello`, then `state`, then the open card's `notice` or
`paste_recovery`; a card state keeps the card, so a restarted pill shows it again.

Parent → pill: `hello` {`version`, `edge`, `style`, `theme`, `locale`, `hotkey`, `onboarded`},
`state` {`state`: `resting` · `recording-ptt` · `recording-toggle` · `streaming` · `transcribing` ·
`processing` · `error` · `paste-recovery` · `notice`}, `level` {`level`, `speech`},
`recording_ready`, `stream_phase` {`phase`}, `notice` {`code`, `detail`?}, `paste_recovery`
{`text`}, `edge` {`edge`}, `settings` {any of `style`, `theme`, `locale`, `hotkey`},
`move_hint`, `hide`, `show`, `quit`.

Pill → parent: `ready` {`version`} at start, `toggle_dictation`, `cancel`, `dismiss_card`,
`dismiss_notice`, `edge_changed` {`edge`} (only when the edge changed), `hint_seen`, `log`
{`level`, `msg`}.

How the pill reads them, as the webview did:
- `state` maps like `fromNative`: `paste-recovery` and `notice` keep what the pill shows. Every
  `state` re-lays the stage on the display under the cursor (not during a drag) and ends a move
  hint. Any session state closes an open card.
- `notice` is the card text (title and explanation from the locale, else `detail`); the parent
  still sends `state: notice` and later `resting`, which closes it (the parent times notices).
- `paste_recovery` opens the copy card; Copy writes NSPasteboard itself.
- `level` counts only while recording (ptt, popo); `speech: false` dims the bars.
- `recording_ready` is accepted and does nothing (Bar.tsx never listened to it either).
- `theme` is stored and unused: Flow's status window never sets a theme, so the pill looks the
  same on light and dark. `style: none` hides the window like `hide`.
- `onboarded: false` turns drag off (Flow ignores drags before onboarding ends).

## Window rules

The window is GPUI `WindowKind::PopUp` (an NSPanel with `NonactivatingPanel`), transparent, then
`native.rs` adjusts it:
- **Never key or main:** the instance's class is swapped (isa-swizzle) for a subclass of GPUI's
  panel class whose `canBecomeKeyWindow` and `canBecomeMainWindow` return NO (GPUI's return YES,
  gpui-pre-macos 0.3.14 window.rs:414).
- Borderless style (GPUI makes an untitled PopUp `Titled | FullSizeContentView`), level
  `NSStatusWindowLevel`, all Spaces + full-screen auxiliary + stationary (+ ignores cycle), no
  shadow, not opaque, never hides on deactivate. First-mouse: GPUI's view already accepts it.
- **Accessory app:** `with_windowing(WindowingRequest::Headless)`, which on macOS sets the
  Accessory activation policy before the run loop: no Dock icon, no menu bar. The window draws.
- **Frame rate:** `inactive_frame_interval: None` and `low_power_frame_interval: None`. In
  gpui-pre 0.3.14 `None` disables that limit (both default to about 30 fps); the thermal limit
  stays at its default.
- **Placement:** the screen under `NSEvent.mouseLocation`; its `visibleFrame` is the work area
  (Dock and menu bar subtracted). Stage 512×614 bottom-centred, 490×min(1144, work height) on a
  side. Drag and hint grow the window to the screen's `frame` and pass the work-area insets.
  Cocoa points are per screen already, so mixed DPI needs nothing else.
- **Click-through:** a hit test compares the cursor with the catch rects: the hot area (+12 while
  ready), the open card, or the whole window while armed, dragging or hinting. It toggles
  `setIgnoresMouseEvents` and is the only source of hover and tips. It runs on every model
  change, after every window move, on pointer moves (a global mouse-moved monitor for moves AppKit
  sends elsewhere, which needs no permission, and GPUI's own moves over the window), every 16 ms
  while pressed or dragging (a release off the window, Esc), and every 500 ms as a fallback. If
  the monitor cannot be installed it polls instead (16 ms near the pill, 50 ms far). Hidden: no
  monitor, no polling.
- **Window moves outside GPUI updates:** `setFrame:display:` calls GPUI's resize callback
  synchronously, and GPUI drops it while the app is borrowed. Placement, full-display growth and
  show/hide are queued and run in a foreground task between updates; their results (size, insets,
  cursor) are applied in the next update, followed by a hit test.
- **Esc during a drag:** a global key-down monitor installed for the drag only, plus a
  `CGEventSourceKeyState` check in the same poll in case the monitor lacks input-monitoring trust.
- **Reduced motion:** `NSWorkspace.accessibilityDisplayShouldReduceMotion`, read at start and
  every ~second, into `App::set_reduce_motion`. Like bar.css it stops the bar ripple and the
  tooltip glide; the pill's transitions keep running.

## What GPUI lacked, and the substitutes

- **No CSS transitions** on elements: Kit Base `TransitionState` gives the same semantics (start
  from the current value, cubic-bezier and `linear()` curves); one state per bar.css transition
  group. Keyframe loops (ripple, spinner, countdown ring, hint fade) are sampled from time.
- **No scale transform:** the toast's `scale(1.015)`, the drop zones' `scale(1.08)` and the bars'
  `scaleY` are size changes around the same origin. The toast content's spring from
  `scale(.96)` (stiffness 300, damping 28) is **not drawn**: GPUI cannot scale text. The content
  fades in (220 ms ease-out) without it.
- **No rotation for divs:** the spinner bars, mic glyph, X icons and the countdown ring are
  `canvas` paths.
- **No CSS mask:** the hint's dim layer is one even-odd path, the display rect plus the 180 pt
  circle.
- **No offscreen measurement:** toast sizes come from the text system (`shape_line`,
  `shape_text` with the card's wrap widths). Only the first 1000 characters of a card's text are
  shaped or drawn; Copy writes all of it.
- **No hover while ignoring mouse events:** hover is computed from the 16 ms poll.
- **No window-level mouse capture API needed:** a canvas registers window mouse listeners; AppKit
  keeps sending drags and the release to the window that took the press.

## Deviations from Flow and Bar.tsx

- The paste card's 8 s countdown pauses on hover and resumes with what was left (Flow §7.2 step
  8, and the spec); Bar.tsx restarted it from 8 s.
- Hovering an open card does not turn the hidden pill "ready" (Flow suppresses hover during a
  morph); in Bar.tsx it scheduled the Dictate tip behind the card.
- A `state` message during a drag does not shrink the window; the drag goes on.
- The toast content's scale spring is not drawn (above).

## Not done yet, or verified only headlessly

Needs the live window on the owner's Mac (the main session's checks): focus never moving to the
pill, first-click start, click-through outside the catch rects, paste landing in the frontmost
app, drag and dock across two displays, Esc during a drag, 120 Hz in Low Power Mode, idle CPU.

- macOS only. Windows and Linux would need their own placement, hit test and window rules.
- VoiceOver: the window is not yet hidden from accessibility (ux-spec §1 fix).
- The right-click menu (ux-spec §2) and the local/cloud dot are not part of the pill yet.
- A display change while resting does not move the stage until the next `state` or `edge`.
