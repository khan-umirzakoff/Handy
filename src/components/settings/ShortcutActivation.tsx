import React from "react";
import { useTranslation } from "react-i18next";
import { SettingContainer } from "../ui/SettingContainer";
import { ChoiceCards } from "../ui/ChoiceCards";
import { ShortcutModeArt } from "./visuals/SettingArt";
import { useSettings } from "../../hooks/useSettings";
import { useOsType } from "@/hooks/useOsType";
import { keycapLabels } from "@/lib/utils/keyboard";
import type { ShortcutActivation } from "@/bindings";

interface ShortcutActivationProps {
  descriptionMode?: "inline" | "tooltip";
  grouped?: boolean;
}

/** How the dictation key starts and stops a take, shown as the key and the pill acting it out. */
export const ShortcutActivationSetting: React.FC<ShortcutActivationProps> =
  React.memo(({ descriptionMode = "tooltip", grouped = false }) => {
    const { t } = useTranslation();
    const { getSetting, updateSetting, isUpdating, settings } = useSettings();
    const osType = useOsType();
    const binding = settings?.bindings?.transcribe?.current_binding ?? "fn";
    const keys = keycapLabels(binding, osType);
    const keyLabel = keys[keys.length - 1] ?? "fn";

    const modes = [
      ["hold_or_toggle", "holdOrToggle"],
      ["push_to_talk", "pushToTalk"],
      ["toggle", "toggle"],
    ] as const;

    const selected = (getSetting("shortcut_activation") ||
      "hold_or_toggle") as ShortcutActivation;

    return (
      <SettingContainer
        title={t("settings.general.shortcutActivation.title")}
        description={t("settings.general.shortcutActivation.description")}
        descriptionMode={descriptionMode}
        grouped={grouped}
        layout="stacked"
      >
        <ChoiceCards
          label={t("settings.general.shortcutActivation.title")}
          value={selected}
          disabled={isUpdating("shortcut_activation")}
          onChange={(value) => updateSetting("shortcut_activation", value)}
          choices={modes.map(([value, key]) => ({
            value,
            label: t(`settings.general.shortcutActivation.options.${key}`),
            hint: t(
              `settings.general.shortcutActivation.descriptions.${value}`,
            ),
            art: <ShortcutModeArt mode={value} keyLabel={keyLabel} />,
          }))}
        />
      </SettingContainer>
    );
  });
