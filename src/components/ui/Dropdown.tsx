import React from "react";
import { useTranslation } from "react-i18next";
import { Description, Label, ListBox, Select } from "@heroui/react";

export interface DropdownOption {
  value: string;
  label: React.ReactNode;
  description?: string;
  disabled?: boolean;
}

interface DropdownProps {
  options: DropdownOption[];
  className?: string;
  /** Unused with HeroUI's popover, which sizes itself to the trigger. */
  menuClassName?: string;
  selectedValue: string | null;
  onSelect: (value: string) => void;
  placeholder?: string;
  disabled?: boolean;
  onOpen?: () => void;
  /** After the list closes, picked or not. */
  onClose?: () => void;
  /** Where the menu opens: below the button (default), or above it. */
  placement?: "below" | "above";
  /** Unused: HeroUI's list box has one selection look. */
  tone?: "brand" | "neutral";
}

/** One choice from a list: HeroUI's Select over a ListBox. */
export const Dropdown: React.FC<DropdownProps> = ({
  options,
  selectedValue,
  onSelect,
  className = "",
  placeholder = "Select an option...",
  disabled = false,
  onOpen,
  onClose,
  placement = "below",
}) => {
  const { t } = useTranslation();
  const selected = options.find((o) => o.value === selectedValue);

  return (
    <Select
      aria-label={placeholder}
      variant="secondary"
      className={`min-w-[220px] ${className}`}
      placeholder={placeholder}
      value={selectedValue}
      onChange={(key) => key != null && onSelect(String(key))}
      onOpenChange={(open) => (open ? onOpen?.() : onClose?.())}
      isDisabled={disabled}
      disabledKeys={options.filter((o) => o.disabled).map((o) => o.value)}
    >
      <Select.Trigger>
        <Select.Value>
          {({ isPlaceholder, defaultChildren }) =>
            isPlaceholder || !selected ? defaultChildren : selected.label
          }
        </Select.Value>
        <Select.Indicator />
      </Select.Trigger>
      <Select.Popover placement={placement === "above" ? "top" : "bottom"}>
        <ListBox
          renderEmptyState={() => (
            <div className="px-3 py-2 text-sm text-muted">
              {t("common.noOptionsFound")}
            </div>
          )}
        >
          {options.map((option) => (
            <ListBox.Item
              key={option.value}
              id={option.value}
              textValue={
                typeof option.label === "string" ? option.label : option.value
              }
            >
              {option.description ? (
                <div className="flex flex-col">
                  <Label>{option.label}</Label>
                  <Description>{option.description}</Description>
                </div>
              ) : (
                option.label
              )}
              <ListBox.ItemIndicator />
            </ListBox.Item>
          ))}
        </ListBox>
      </Select.Popover>
    </Select>
  );
};
