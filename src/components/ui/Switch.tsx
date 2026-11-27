import React from "react";
import { Switch as HeroSwitch } from "@heroui/react";

interface SwitchProps {
  checked: boolean;
  onChange: (checked: boolean) => void;
  disabled?: boolean;
  /** Names the switch for assistive tech when no visible label points at it. */
  ariaLabel?: string;
  /** The id of a visible label that names the switch. */
  ariaLabelledBy?: string;
}

/** HeroUI's switch, large; ToggleSwitch puts it in a settings row. */
export const Switch: React.FC<SwitchProps> = ({
  checked,
  onChange,
  disabled = false,
  ariaLabel,
  ariaLabelledBy,
}) => (
  <HeroSwitch
    size="lg"
    isSelected={checked}
    onChange={onChange}
    isDisabled={disabled}
    aria-label={ariaLabel}
    aria-labelledby={ariaLabelledBy}
  >
    <HeroSwitch.Content>
      <HeroSwitch.Control>
        <HeroSwitch.Thumb />
      </HeroSwitch.Control>
    </HeroSwitch.Content>
  </HeroSwitch>
);
