import React from "react";
import { Card } from "@heroui/react";
import { InfoTooltip } from "./InfoTooltip";

interface SettingContainerProps {
  title: string;
  description: string;
  children: React.ReactNode;
  descriptionMode?: "inline" | "tooltip";
  grouped?: boolean;
  layout?: "horizontal" | "stacked";
  disabled?: boolean;
  tooltipPosition?: "top" | "bottom";
  /** Horizontal only: the control takes the row's free width, for content that fits itself to it. */
  grow?: boolean;
  /** Id for the title, so a control can point aria-labelledby at it instead of repeating it. */
  titleId?: string;
}

/** One settings row: a HeroUI card on its own, or a plain row inside a SettingsGroup card. */
export const SettingContainer: React.FC<SettingContainerProps> = ({
  title,
  description,
  children,
  descriptionMode = "tooltip",
  grouped = false,
  layout = "horizontal",
  disabled = false,
  tooltipPosition = "top",
  grow = false,
  titleId,
}) => {
  const dim = disabled ? "opacity-50" : "";
  const stacked = layout === "stacked";

  const heading = (
    <div
      className={stacked ? "mb-3" : grow ? "max-w-2/3 shrink-0" : "max-w-2/3"}
    >
      <div className="flex items-center gap-1">
        <h3
          id={titleId}
          className={`text-base font-medium text-foreground ${dim}`}
        >
          {title}
        </h3>
        {descriptionMode === "tooltip" && (
          // The explanation waits until the row is pointed at or focused: the label carries the row.
          <span className="opacity-0 transition-opacity duration-150 group-hover/row:opacity-100 group-focus-within/row:opacity-100">
            <InfoTooltip
              text={description}
              placement={tooltipPosition === "bottom" ? "below" : "above"}
            />
          </span>
        )}
      </div>
      {descriptionMode === "inline" && (
        <p className={`mt-0.5 text-sm text-muted ${dim}`}>{description}</p>
      )}
    </div>
  );

  const row = stacked ? (
    <div className="group/row px-5 py-4">
      {heading}
      <div className="w-full">{children}</div>
    </div>
  ) : (
    <div
      className={`group/row flex min-h-16 items-center justify-between px-5 py-3 ${grow ? "gap-4" : "gap-6"}`}
    >
      {heading}
      <div
        className={
          grow ? "relative flex min-w-0 flex-1 justify-end" : "relative"
        }
      >
        {children}
      </div>
    </div>
  );

  return grouped ? row : <Card className="w-full p-0">{row}</Card>;
};
