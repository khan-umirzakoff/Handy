import React from "react";
import { useTranslation } from "react-i18next";
import { Slider as HeroSlider } from "@heroui/react";
import { SettingContainer } from "./SettingContainer";
import { ResetButton } from "./ResetButton";

interface SliderProps {
  value: number;
  onChange: (value: number) => void;
  min: number;
  max: number;
  step?: number;
  disabled?: boolean;
  label: string;
  description: string;
  descriptionMode?: "inline" | "tooltip";
  grouped?: boolean;
  showValue?: boolean;
  formatValue?: (value: number) => string;
  onReset?: () => void;
  isResetting?: boolean;
}

/** A settings row with HeroUI's slider and the value beside it. */
export const Slider: React.FC<SliderProps> = ({
  value,
  onChange,
  min,
  max,
  step = 0.01,
  disabled = false,
  label,
  description,
  descriptionMode = "tooltip",
  grouped = false,
  showValue = true,
  formatValue = (v) => v.toFixed(2),
  onReset,
  isResetting = false,
}) => {
  const { t } = useTranslation();

  return (
    <SettingContainer
      title={label}
      description={description}
      descriptionMode={descriptionMode}
      grouped={grouped}
      layout="horizontal"
      disabled={disabled}
    >
      <div className="flex items-center gap-3">
        <HeroSlider
          aria-label={label}
          value={value}
          onChange={(v) => onChange(v as number)}
          minValue={min}
          maxValue={max}
          step={step}
          isDisabled={disabled}
          className="w-52"
        >
          <HeroSlider.Track>
            <HeroSlider.Fill />
            <HeroSlider.Thumb />
          </HeroSlider.Track>
        </HeroSlider>
        {showValue && (
          <span
            className={`w-11 text-end text-sm font-medium tabular-nums ${disabled ? "text-muted" : "text-foreground"}`}
          >
            {formatValue(value)}
          </span>
        )}
        {onReset && (
          <ResetButton
            onClick={onReset}
            disabled={disabled || isResetting}
            ariaLabel={t("common.resetSetting", { setting: label })}
          />
        )}
      </div>
    </SettingContainer>
  );
};
