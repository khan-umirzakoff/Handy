#!/usr/bin/env python3
"""Draws Shivir's app icon sources and tray icons from the mark.

The mark (src-tauri/icons/brand/shivir-mark.svg) is traced from the owner's logo. This writes:
  src-tauri/icons/brand/app-icon.svg         macOS tile, the source for `bun tauri icon`
  src-tauri/icons/brand/app-icon-square.svg  full-bleed square for the iOS and Android icons
  src-tauri/resources/*.png                  the tray icons tray.rs picks (64 px)
then run, from desktop/:
  bun tauri icon src-tauri/icons/brand/app-icon.svg
  bun tauri icon src-tauri/icons/brand/app-icon-square.svg -o <tmp>   # copy its android/ and ios/
Needs rsvg-convert (brew install librsvg). The tray geometry is repeated in
src/components/icons/TrayIcon.tsx; change both together.
"""

import re
import subprocess
from pathlib import Path

ROOT = Path(__file__).resolve().parent.parent
BRAND = ROOT / "src-tauri/icons/brand"
RES = ROOT / "src-tauri/resources"

src = (BRAND / "shivir-mark.svg").read_text()
MARK_W, MARK_H = map(float, re.search(r'viewBox="0 0 ([\d.]+) ([\d.]+)"', src).groups())
MARK_D = re.search(r'<path d="([^"]+)"', src).group(1)

FIRUZA = "#36D6C3"  # research/hub-design.md: --brand, the mark on a dark tile
FIRUZA_INK = "#128A7C"  # firuza dark enough for light Linux panels (4.2:1 on white)


def mark(width, cx, cy, extra=""):
    """The mark `width` wide, centred on (cx, cy)."""
    s = width / MARK_W
    x, y = cx - width / 2, cy - MARK_H * s / 2
    return f'<path transform="translate({x:g} {y:g}) scale({s:.5f})" d="{MARK_D}" {extra}/>'


def svg(size, body, defs=""):
    return (
        f'<svg xmlns="http://www.w3.org/2000/svg" width="{size}" height="{size}" '
        f'viewBox="0 0 {size} {size}"><defs>{defs}</defs>{body}</svg>\n'
    )


def app_icon(full_bleed):
    # macOS: an 824 px tile with radius 185 on the 1024 canvas, as Apple's icon grid; the
    # square variant fills the canvas, since iOS and Android mask it themselves.
    # The faint inner edge keeps the dark tile visible in a dark Dock.
    tile = (
        '<rect width="1024" height="1024" fill="url(#tile)"/>'
        if full_bleed
        else '<rect x="100" y="100" width="824" height="824" rx="185" fill="url(#tile)" filter="url(#shadow)"/>'
        '<rect x="101" y="101" width="822" height="822" rx="184" fill="none" stroke="#fff" stroke-opacity=".1" stroke-width="2"/>'
    )
    # 556 keeps the mark readable at 16 px; 560 keeps the square's wave tips inside Android's circle.
    w = 560 if full_bleed else 556
    defs = (
        '<linearGradient id="tile" x1="0" y1="0" x2="0" y2="1">'
        '<stop offset="0" stop-color="#24282c"/><stop offset="1" stop-color="#0e1012"/></linearGradient>'
        f'<linearGradient id="ink" gradientUnits="userSpaceOnUse" x1="0" y1="{512 - w * 0.4}" x2="0" y2="{512 + w * 0.4}">'
        f'<stop offset="0" stop-color="#5ce6d6"/><stop offset="1" stop-color="{FIRUZA}"/></linearGradient>'
        '<filter id="shadow" x="-10%" y="-10%" width="120%" height="130%">'
        '<feDropShadow dx="0" dy="10" stdDeviation="5" flood-opacity="0.3"/></filter>'
    )
    return svg(1024, tile + mark(w, 512, 512, 'fill="url(#ink)"'), defs)


def circle(cx, cy, r):
    return f"M{cx - r} {cy}a{r} {r} 0 1 0 {2 * r} 0a{r} {r} 0 1 0 {-2 * r} 0Z"


def tray(state, color, badge=False):
    """64 px tray icon. Busy states put the mark in a disc (recording) or a ring (transcribing)."""
    if state == "idle":
        body = mark(50, 32, 32)
        if badge:
            # The mark gives way around a disc with a knocked-out "!".
            body = (
                '<mask id="gap"><rect width="64" height="64" fill="#fff"/>'
                f'<path d="{circle(51, 51, 15)}" fill="#000"/></mask>'
                f'<g mask="url(#gap)">{body}</g>'
                f'<path fill-rule="evenodd" d="{circle(51, 51, 12)}'
                'M49 44.5a2 2 0 0 1 4 0v7a2 2 0 0 1-4 0ZM51 54.9a2.2 2.2 0 1 1 0 4.4a2.2 2.2 0 1 1 0-4.4Z"/>'
            )
    elif state == "recording":
        hole = mark(34, 32, 32, 'fill="#000"')
        body = f'<mask id="m"><path d="{circle(32, 32, 28)}" fill="#fff"/>{hole}</mask><rect width="64" height="64" mask="url(#m)"/>'
    else:
        body = f'<path fill-rule="evenodd" d="{circle(32, 32, 28)}{circle(32, 32, 23.5)}"/>{mark(34, 32, 32)}'
    return svg(64, f'<g fill="{color}">{body}</g>')


def render(svg_text, out):
    subprocess.run(["rsvg-convert", "-o", str(out)], input=svg_text.encode(), check=True)


(BRAND / "app-icon.svg").write_text(app_icon(False))
(BRAND / "app-icon-square.svg").write_text(app_icon(True))

# tray.rs: tray_* (white) on dark menu bars, *_dark (black) on light ones, the plain names
# for Linux's coloured theme. macOS draws them as templates, from alpha only.
for color, names in [
    ("#fff", ("tray_idle", "tray_recording", "tray_transcribing", "tray_idle_warning")),
    ("#000", ("tray_idle_dark", "tray_recording_dark", "tray_transcribing_dark", "tray_idle_warning_dark")),
    (FIRUZA_INK, ("handy", "recording", "transcribing", "handy_warning")),
]:
    for name, (state, badge) in zip(
        names, [("idle", False), ("recording", False), ("transcribing", False), ("idle", True)]
    ):
        render(tray(state, color, badge), RES / f"{name}.png")
print("wrote", BRAND / "app-icon.svg", "and", len(list(RES.glob("*.png"))), "tray icons")
