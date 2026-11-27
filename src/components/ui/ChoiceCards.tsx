import React from "react";
import { Radio, RadioGroup } from "@heroui/react";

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
 * Show, don't tell: a setting picked by picture. HeroUI's RadioGroup with card-style radios (arrow
 * keys move and pick, one tab stop); the picked card gets the accent edge. Pictures move only on
 * hover or focus (`sdt-*` CSS).
 */
export function ChoiceCards<T extends string>({
  labelledBy,
  value,
  choices,
  onChange,
  disabled = false,
}: ChoiceCardsProps<T>) {
  return (
    <RadioGroup
      aria-labelledby={labelledBy}
      value={value}
      onChange={(v) => onChange(v as T)}
      isDisabled={disabled}
      orientation="horizontal"
      variant="secondary"
    >
      <div className="grid w-full max-w-[640px] grid-cols-[repeat(3,minmax(0,1fr))] gap-3">
        {choices.map((choice) => (
          <Radio key={choice.value} value={choice.value} className="w-full">
            <Radio.Content className="sdt-card group flex w-full flex-col items-stretch gap-3 rounded-3xl border-2 border-[color-mix(in_oklab,var(--foreground)_12%,transparent)] p-2 pb-3 transition-colors hover:border-border-tertiary data-[focus-visible=true]:ring-2 data-[focus-visible=true]:ring-focus data-[selected=true]:border-accent data-[selected=true]:bg-accent-soft">
              <span
                aria-hidden="true"
                title={choice.hint}
                className="relative block aspect-[16/10] w-full overflow-hidden rounded-2xl bg-surface-secondary"
              >
                {choice.art}
              </span>
              <span className="flex items-center gap-2 px-1">
                {/* At the window's minimum the card's edge and tint alone show the pick. */}
                <Radio.Control className="max-[900px]:hidden">
                  <Radio.Indicator />
                </Radio.Control>
                <span className="min-w-0 text-sm leading-tight font-medium [overflow-wrap:anywhere]">
                  {choice.label}
                </span>
              </span>
            </Radio.Content>
          </Radio>
        ))}
      </div>
    </RadioGroup>
  );
}
