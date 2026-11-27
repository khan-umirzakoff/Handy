import React from "react";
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
  // The explanation waits until the row is pointed at or focused: the label carries the row.
  const info = (
    <span className="opacity-0 transition-opacity duration-150 group-hover/row:opacity-100 group-focus-within/row:opacity-100">
      <InfoTooltip
        text={description}
        placement={tooltipPosition === "bottom" ? "below" : "above"}
      />
    </span>
  );

  const containerClasses = grouped
    ? "group/row px-5 py-3.5"
    : "group/row px-5 py-3.5 rounded-tile bg-raised shadow-card";

  if (layout === "stacked") {
    if (descriptionMode === "tooltip") {
      return (
        <div className={containerClasses}>
          <div className="flex items-center gap-2 mb-2">
            <h3
              id={titleId}
              className={`text-[15px] font-medium ${disabled ? "opacity-50" : ""}`}
            >
              {title}
            </h3>
            {info}
          </div>
          <div className="w-full">{children}</div>
        </div>
      );
    }

    return (
      <div className={containerClasses}>
        <div className="mb-2">
          <h3
            id={titleId}
            className={`text-[15px] font-medium ${disabled ? "opacity-50" : ""}`}
          >
            {title}
          </h3>
          <p
            className={`mt-0.5 text-[13px] text-ink-2 ${disabled ? "opacity-50" : ""}`}
          >
            {description}
          </p>
        </div>
        <div className="w-full">{children}</div>
      </div>
    );
  }

  // Horizontal layout (default)
  const horizontalContainerClasses = `${
    grouped
      ? "group/row flex items-center justify-between gap-6 min-h-14 px-5 py-3"
      : "group/row flex items-center justify-between gap-6 min-h-14 px-5 py-3 rounded-tile bg-raised shadow-card"
  }${grow ? " gap-4" : ""}`;
  const titleClasses = grow ? "max-w-2/3 shrink-0" : "max-w-2/3";
  const controlClasses = grow
    ? "relative flex min-w-0 flex-1 justify-end"
    : "relative";

  if (descriptionMode === "tooltip") {
    return (
      <div className={horizontalContainerClasses}>
        <div className={titleClasses}>
          <div className="flex items-center gap-2">
            <h3
              id={titleId}
              className={`text-[15px] font-medium ${disabled ? "opacity-50" : ""}`}
            >
              {title}
            </h3>
            {info}
          </div>
        </div>
        <div className={controlClasses}>{children}</div>
      </div>
    );
  }

  return (
    <div className={horizontalContainerClasses}>
      <div className={titleClasses}>
        <h3
          id={titleId}
          className={`text-[15px] font-medium ${disabled ? "opacity-50" : ""}`}
        >
          {title}
        </h3>
        <p
          className={`mt-0.5 text-[13px] text-ink-2 ${disabled ? "opacity-50" : ""}`}
        >
          {description}
        </p>
      </div>
      <div className={controlClasses}>{children}</div>
    </div>
  );
};
