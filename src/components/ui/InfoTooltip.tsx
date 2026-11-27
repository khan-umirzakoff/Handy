import React, { useState } from "react";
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
}) => {
  // Controlled so a click shows the text, as hover and focus do.
  const [open, setOpen] = useState(false);
  return (
    <Tooltip delay={380} closeDelay={0} isOpen={open} onOpenChange={setOpen}>
      <Button
        onPress={() => setOpen(true)}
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
};
