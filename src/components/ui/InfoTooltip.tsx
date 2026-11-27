import React from "react";
import { Button, Tooltip } from "@heroui/react";
import { Info } from "lucide-react";

interface InfoTooltipProps {
  title?: React.ReactNode;
  text: React.ReactNode;
  placement?: "above" | "below";
}

/** An info icon that explains something in a HeroUI tooltip. */
export const InfoTooltip: React.FC<InfoTooltipProps> = ({
  title,
  text,
  placement = "above",
}) => (
  <Tooltip delay={380} closeDelay={0}>
    <Button
      isIconOnly
      size="sm"
      variant="ghost"
      aria-label="More information"
      className="size-7 min-w-7 cursor-help text-muted"
    >
      <Info />
    </Button>
    <Tooltip.Content
      showArrow
      placement={placement === "below" ? "bottom" : "top"}
      className="max-w-[260px]"
    >
      <Tooltip.Arrow />
      {title && <b className="block font-semibold">{title}</b>}
      <span className={`block ${title ? "opacity-75" : ""}`}>{text}</span>
    </Tooltip.Content>
  </Tooltip>
);
