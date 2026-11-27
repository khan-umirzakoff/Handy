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
  label: string;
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
  label,
  value,
  choices,
  onChange,
  disabled = false,
}: ChoiceCardsProps<T>) {
  const refs = useRef<(HTMLButtonElement | null)[]>([]);

  const onKeyDown = (e: React.KeyboardEvent, i: number) => {
    const dir = ARROWS[e.key];
    if (!dir) return;
    e.preventDefault();
    const sideways = e.key === "ArrowRight" || e.key === "ArrowLeft";
    const rtl = getComputedStyle(e.currentTarget).direction === "rtl";
    const n = choices.length;
    const next = (i + (sideways && rtl ? -dir : dir) + n) % n;
    onChange(choices[next].value);
    refs.current[next]?.focus();
  };

  return (
    <div
      role="radiogroup"
      aria-label={label}
      aria-disabled={disabled || undefined}
      className={`grid w-full grid-cols-[repeat(auto-fit,minmax(132px,1fr))] gap-3 ${disabled ? "pointer-events-none opacity-50" : ""}`}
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
            tabIndex={selected ? 0 : -1}
            title={choice.hint}
            disabled={disabled}
            onClick={() => onChange(choice.value)}
            onKeyDown={(e) => onKeyDown(e, i)}
            className="sdt-card group/choice flex cursor-pointer flex-col gap-2 rounded-2xl p-1 text-start"
          >
            <span
              aria-hidden="true"
              className={`relative block aspect-[16/10] w-full overflow-hidden rounded-xl bg-surface-2 transition-shadow duration-150 ${
                selected
                  ? "shadow-[0_0_0_2px_var(--sv-accent-fill)]"
                  : "shadow-[0_0_0_1px_var(--sv-line)] group-hover/choice:shadow-[0_0_0_1px_var(--sv-line-strong)]"
              }`}
            >
              {choice.art}
            </span>
            <span
              className={`px-1 text-[13px] font-medium ${selected ? "text-text" : "text-ink-2"}`}
            >
              {choice.label}
            </span>
          </button>
        );
      })}
    </div>
  );
}
