import type { CSSProperties } from "react";

type ProgressiveBlurProps = {
  className?: string;
  backgroundColor?: string;
  position?: "top" | "bottom";
  height?: string;
  blurAmount?: string;
};

/** Skiper UI's skiper41 ProgressiveBlur, unchanged apart from its demo being dropped. */
export const ProgressiveBlur = ({
  className = "",
  backgroundColor = "#f5f4f3",
  position = "top",
  height = "150px",
  blurAmount = "4px",
}: ProgressiveBlurProps) => {
  const isTop = position === "top";
  const style: CSSProperties = {
    [isTop ? "top" : "bottom"]: 0,
    height,
    background: isTop
      ? `linear-gradient(to top, transparent, ${backgroundColor})`
      : `linear-gradient(to bottom, transparent, ${backgroundColor})`,
    maskImage: isTop
      ? `linear-gradient(to bottom, ${backgroundColor} 50%, transparent)`
      : `linear-gradient(to top, ${backgroundColor} 50%, transparent)`,
    WebkitBackdropFilter: `blur(${blurAmount})`,
    backdropFilter: `blur(${blurAmount})`,
    WebkitUserSelect: "none",
    userSelect: "none",
  };
  return (
    <div
      className={`pointer-events-none absolute left-0 w-full select-none ${className}`}
      style={style}
    />
  );
};

/**
 * Skiper 41 ProgressiveBlur — React
 * Inspired by Rauno's progressive blur.
 *
 * License & Usage:
 * - Free to use and modify in both personal and commercial projects.
 * - Attribution to Skiper UI is required when using the free version.
 * - No attribution required with Skiper UI Pro.
 *
 * Author: @gurvinder-singh02
 * Website: https://gxuri.me
 * Twitter: https://x.com/gxuri__
 */
