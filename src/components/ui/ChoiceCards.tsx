import React, { useRef } from "react";

const ARROWS: Record<string, number> = {
  ArrowRight: 1,
  ArrowDown: 1,
  ArrowLeft: -1,
  ArrowUp: -1,
};

export interface Choice<T extends string> {
  value: T;
  label: string;
  /** Longer wording for the tooltip; the picture carries the meaning. */
  hint?: string;
  art: React.ReactNode;
}

interface ChoiceCardsProps<T extends string> {
  /** Id of the visible title that names the group. */
  labelledBy: string;
  value: T;
  choices: Choice<T>[];
  onChange: (value: T) => void;
  disabled?: boolean;
}

/**
 * Show, don't tell: a setting picked by picture. A radio group (arrow keys move and pick, one tab
 * stop); the picked card gets the accent ring. Pictures move only on hover or focus (`sdt-*` CSS).
 */
export function ChoiceCards<T extends string>({
  labelledBy,
  value,
  choices,
  onChange,
  disabled = false,
}: ChoiceCardsProps<T>) {
  const refs = useRef<(HTMLButtonElement | null)[]>([]);

  const onKeyDown = (e: React.KeyboardEvent, i: number) => {
    const n = choices.length;
    let next: number;
    if (e.key === "Home") next = 0;
    else if (e.key === "End") next = n - 1;
    else {
      const dir = ARROWS[e.key];
      if (!dir) return;
      const sideways = e.key === "ArrowRight" || e.key === "ArrowLeft";
      const rtl = getComputedStyle(e.currentTarget).direction === "rtl";
      next = (i + (sideways && rtl ? -dir : dir) + n) % n;
    }
    e.preventDefault();
    onChange(choices[next].value);
    refs.current[next]?.focus();
  };
  // One tab stop: the picked card, or the first when the value matches none.
  const tabbable = Math.max(
    0,
    choices.findIndex((c) => c.value === value),
  );

  return (
    <div
      role="radiogroup"
      aria-labelledby={labelledBy}
      aria-disabled={disabled || undefined}
      className={`grid w-full grid-cols-[repeat(auto-fill,minmax(120px,152px))] gap-3 ${disabled ? "pointer-events-none opacity-50" : ""}`}
    >
      {choices.map((choice, i) => {
        const selected = choice.value === value;
        return (
          <button
            key={choice.value}
            ref={(el) => {
              refs.current[i] = el;
            }}
            type="button"
            role="radio"
            aria-checked={selected}
            tabIndex={i === tabbable ? 0 : -1}
            title={choice.hint}
            disabled={disabled}
            onClick={() => onChange(choice.value)}
            onKeyDown={(e) => onKeyDown(e, i)}
            className="sdt-card group/choice flex cursor-pointer flex-col gap-2 rounded-xl text-start"
          >
            <span
              aria-hidden="true"
              className={`relative block aspect-[16/10] w-full overflow-hidden rounded-xl bg-surface-2 transition-shadow duration-150 ${
                selected
                  ? "shadow-[0_0_0_2px_var(--sv-accent)]"
                  : "shadow-[0_0_0_1px_var(--sv-line)] group-hover/choice:shadow-[0_0_0_1px_var(--sv-line-strong)]"
              }`}
            >
              {choice.art}
            </span>
            <span
              className={`text-[13px] font-medium ${selected ? "text-text" : "text-ink-2"}`}
            >
              {choice.label}
            </span>
          </button>
        );
      })}
    </div>
  );
}
