// Small drawings for picture-picked settings (ChoiceCards). Illustration, not UI: they use fixed
// light/dark sample colours where they draw a screen, and the theme's ink elsewhere.
import React from "react";
import type { OverlayPosition, OverlayStyle, Theme } from "@/bindings";

const BARS = [0.45, 0.8, 1, 0.6, 0.9];

/** The listening pill: dark capsule with bars; vertical on a side edge. */
const Pill: React.FC<{
  vertical?: boolean;
  live?: boolean;
  anim?: string;
}> = ({ vertical = false, live = false, anim = "" }) => (
  <span
    className={`flex items-center justify-center gap-[2px] rounded-full bg-[#16181a] shadow-[0_0_0_1px_rgb(255_255_255/0.14),0_2px_6px_rgb(0_0_0/0.25)] ${
      vertical
        ? "h-[34px] w-[10px] flex-col"
        : live
          ? "h-[12px] px-[7px]"
          : "h-[10px] px-[5px]"
    }`}
  >
    <span
      className={`flex items-center gap-[2px] ${vertical ? "flex-col" : ""} ${anim}`}
    >
      {BARS.slice(0, live ? 5 : 3).map((h, i) => (
        <span
          key={i}
          className={`${vertical ? "sdt-hbar" : "sdt-bar"} block rounded-full bg-[#8fd0dd]`}
          style={
            vertical
              ? { width: 5 * h, height: 1.5, animationDelay: `${i * 90}ms` }
              : { width: 2, height: 8 * h, animationDelay: `${i * 90}ms` }
          }
        />
      ))}
    </span>
    {live && !vertical && (
      <span className="ms-[4px] flex flex-col gap-[2px]">
        <span className="block h-[1.5px] w-[22px] rounded-full bg-white/70" />
        <span className="block h-[1.5px] w-[14px] rounded-full bg-white/40" />
      </span>
    )}
  </span>
);

// Key-down (ink) and listening (accent) spans on a 0–100 timeline, per mode.
const TIMELINE: Record<
  "ptt" | "tog" | "auto",
  { keys: [number, number][]; listen: [number, number][] }
> = {
  ptt: { keys: [[12, 66]], listen: [[14, 66]] },
  tog: {
    keys: [
      [12, 18],
      [64, 70],
    ],
    listen: [[16, 66]],
  },
  auto: {
    keys: [
      [6, 34],
      [56, 60],
      [82, 86],
    ],
    listen: [
      [8, 34],
      [58, 84],
    ],
  },
};

const Track: React.FC<{
  spans: [number, number][];
  tone: string;
  glyph: React.ReactNode;
}> = ({ spans, tone, glyph }) => (
  <span className="flex w-full items-center gap-[6px]">
    <span className="flex w-[12px] shrink-0 justify-center">{glyph}</span>
    <span className="relative block h-[4px] w-full rounded-full bg-[color-mix(in_srgb,var(--sv-ink)_8%,transparent)]">
      {spans.map(([a, b], i) => (
        <span
          key={i}
          className={`absolute inset-y-0 rounded-full ${tone}`}
          style={{ insetInlineStart: `${a}%`, width: `${b - a}%` }}
        />
      ))}
    </span>
  </span>
);

/**
 * Push-to-talk, toggle, or both. Still: a timeline of key-down (ink) against listening (accent), so
 * the modes differ at a glance. On hover the key and the pill act it out.
 */
export const ShortcutModeArt: React.FC<{
  mode: "push_to_talk" | "toggle" | "hold_or_toggle";
  keyLabel: string;
}> = ({ mode, keyLabel }) => {
  const m = (
    { push_to_talk: "ptt", toggle: "tog", hold_or_toggle: "auto" } as const
  )[mode];
  const tl = TIMELINE[m];
  return (
    <span className="absolute inset-0 flex flex-col items-center justify-center gap-3 px-[12%]">
      <span className="flex items-center gap-3">
        <span
          className={`sdt-anim sdt-key-${m} flex h-[28px] min-w-[28px] items-center justify-center rounded-md border border-[color-mix(in_srgb,var(--sv-ink)_30%,transparent)] bg-surface px-[7px] text-[12px] font-semibold text-text shadow-[0_2px_0_0_color-mix(in_srgb,var(--sv-ink)_30%,transparent)]`}
        >
          {keyLabel}
        </span>
        <Pill live anim={`sdt-anim sdt-listen-${m}`} />
      </span>
      <span className="flex w-full flex-col gap-[5px]">
        <Track
          spans={tl.keys}
          tone="bg-text"
          glyph={
            <span className="block h-[8px] w-[10px] rounded-[2px] border border-text" />
          }
        />
        <Track
          spans={tl.listen}
          tone="bg-accent-ink"
          glyph={
            <span className="block h-[5px] w-[12px] rounded-full bg-[#16181a] shadow-[0_0_0_1px_rgb(255_255_255/0.14)]" />
          }
        />
      </span>
    </span>
  );
};

/** Where the pill sits and how it looks, on a small screen with a window. */
export const OverlayArt: React.FC<{
  style: OverlayStyle;
  position: OverlayPosition;
}> = ({ style, position }) => {
  const vertical = position !== "bottom";
  const place =
    position === "left"
      ? "left-[6px] top-1/2 -translate-y-1/2"
      : position === "right"
        ? "right-[6px] top-1/2 -translate-y-1/2"
        : "bottom-[6px] left-1/2 -translate-x-1/2";
  return (
    <span className="absolute inset-[10px] rounded-[6px] bg-[color-mix(in_srgb,var(--sv-ink)_7%,var(--sv-surface))]">
      <span className="absolute inset-x-[18%] top-[16%] bottom-[30%] rounded-[4px] bg-surface shadow-[0_0_0_1px_var(--sv-line)]">
        <span className="absolute start-[10%] top-[22%] block h-[2px] w-[55%] rounded-full bg-[color-mix(in_srgb,var(--sv-ink)_18%,transparent)]" />
        <span className="absolute start-[10%] top-[42%] block h-[2px] w-[40%] rounded-full bg-[color-mix(in_srgb,var(--sv-ink)_12%,transparent)]" />
      </span>
      {style === "none" ? (
        <span
          className={`absolute ${place} block rounded-full border border-dashed border-[color-mix(in_srgb,var(--sv-ink)_30%,transparent)] ${
            vertical ? "h-[34px] w-[10px]" : "h-[12px] w-[30px]"
          }`}
        />
      ) : (
        <span className={`absolute ${place}`}>
          <Pill
            vertical={vertical}
            live={style === "live" && !vertical}
            anim="sdt-anim sdt-listen-loop"
          />
        </span>
      )}
    </span>
  );
};

const SAMPLE = {
  light: {
    canvas: "#f4f4f1",
    panel: "#ffffff",
    line: "#e3e3df",
    ink: "#c9c9c5",
    accent: "#2a7385",
  },
  dark: {
    canvas: "#131415",
    panel: "#232527",
    line: "#33363a",
    ink: "#55595f",
    accent: "#8fd0dd",
  },
};

const MiniWindow: React.FC<{ tone: "light" | "dark" }> = ({ tone }) => {
  const c = SAMPLE[tone];
  return (
    <span
      className="absolute inset-0 flex gap-[5px] p-[8px]"
      style={{ background: c.canvas }}
    >
      <span className="flex w-[26%] flex-col gap-[4px] pt-[4px]">
        <span
          className="block h-[5px] w-full rounded-[3px]"
          style={{ background: c.panel }}
        />
        {[0, 1, 2].map((i) => (
          <span
            key={i}
            className="block h-[3px] w-[70%] rounded-full"
            style={{ background: c.ink }}
          />
        ))}
      </span>
      <span
        className="flex flex-1 flex-col gap-[4px] rounded-[5px] p-[6px]"
        style={{ background: c.panel }}
      >
        <span
          className="block h-[4px] w-[45%] rounded-full"
          style={{ background: c.ink }}
        />
        <span
          className="mt-[2px] block h-[10px] w-[38%] rounded-[3px]"
          style={{ background: c.accent, opacity: 0.85 }}
        />
        <span
          className="block h-[2px] w-[80%] rounded-full"
          style={{ background: c.line }}
        />
        <span
          className="block h-[2px] w-[65%] rounded-full"
          style={{ background: c.line }}
        />
      </span>
    </span>
  );
};

/** Light, dark, or the system's choice (half and half). */
export const ThemeArt: React.FC<{ theme: Theme }> = ({ theme }) =>
  theme === "system" ? (
    <span className="absolute inset-0">
      <MiniWindow tone="light" />
      <span className="absolute inset-0 [clip-path:polygon(62%_0,100%_0,100%_100%,38%_100%)]">
        <MiniWindow tone="dark" />
      </span>
    </span>
  ) : (
    <MiniWindow tone={theme === "dark" ? "dark" : "light"} />
  );
