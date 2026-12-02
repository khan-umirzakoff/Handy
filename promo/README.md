# Shivir demo video

A 15-second demo of Shivir, written as code. `index.html` is a
[HyperFrames](https://github.com/heygen-com/hyperframes) composition: HTML and CSS for the
frames, one paused GSAP timeline for the motion. It is the engine
[OpenMotion](https://github.com/nexu-io/openmotion) pins (`hyperframes@0.9.7`, `gsap@3.15.0`), so
the folder also opens in OpenMotion Studio (zip it and use **Import projects**).

## Render

```sh
bun install
bunx hyperframes snapshot . --at 4.5,7.2,11.6    # check a few frames as PNG
bun run render                                   # out/shivir-demo.mp4
```

On a Mac short on memory, add `--workers 1 --low-memory-mode` to the render.

## What it shows

| Time      | Scene                                                                  |
| --------- | ---------------------------------------------------------------------- |
| 0–3 s     | The mark's two waves meet, the wordmark slides out                     |
| 2.4–9 s   | Hover the pill, hold `fn`, speak, release: the text lands in the field |
| 8.6–13 s  | The Hub rises, then switches from dark to light                        |
| 12.5–15 s | App icon, name and one line                                            |

## Sources

- `assets/wave-*.svg`, `wordmark*.svg`, `mark.svg`: cut from `src-tauri/icons/brand/shivir-logo.svg`.
- `assets/hub-home-*.png`: the Hub playground (`bun run dev`, then `playground.html?theme=dark|light`),
  1080×700 at 2x, cropped above the sidebar footer.
- The pill is drawn in HTML at 5x from `pill/src/model.rs` (`Look::target` sizes and colours) and
  `pill/src/view.rs` (`bulge`, `bar_delay`, the ripple keyframes, the 1.1 s spinner), because the
  2x `--capture` PNGs blur when scaled that far.
- Springs are damped-spring step responses (`spring()` in `index.html`); the rest uses the app's
  `--sv-ease` curve (`expo.out`).
