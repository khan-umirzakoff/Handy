import React from "react";
import { Button } from "@heroui/react";
import { RotateCcw } from "lucide-react";

interface ResetButtonProps {
  onClick: () => void;
  disabled?: boolean;
  className?: string;
  ariaLabel?: string;
  children?: React.ReactNode;
}

/** HeroUI's ghost icon button with a reset arrow. */
export const ResetButton: React.FC<ResetButtonProps> = React.memo(
  ({ onClick, disabled = false, className = "", ariaLabel, children }) => (
    <Button
      isIconOnly
      variant="ghost"
      aria-label={ariaLabel}
      className={`text-muted ${className}`}
      onPress={onClick}
      isDisabled={disabled}
    >
      {children ?? <RotateCcw />}
    </Button>
  ),
);
