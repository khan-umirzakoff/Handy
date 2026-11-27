import React, { useId } from "react";
import { useTranslation } from "react-i18next";
import { SettingContainer } from "../ui/SettingContainer";
import { ChoiceCards } from "../ui/ChoiceCards";
import { ShortcutModeArt } from "./visuals/SettingArt";
import { useSettings } from "../../hooks/useSettings";
import { useOsType } from "@/hooks/useOsType";
import { keycapLabel } from "@/lib/utils/keyboard";
import type { ShortcutActivation } from "@/bindings";

interface ShortcutActivationProps {
  descriptionMode?: "inline" | "tooltip";
  grouped?: boolean;
}

/** How the dictation key starts and stops a take, shown as the key and the pill acting it out. */
export const ShortcutActivationSetting: React.FC<ShortcutActivationProps> =
  React.memo(({ descriptionMode = "tooltip", grouped = false }) => {
    const { t } = useTranslation();
    const { getSetting, updateSetting, settings } = useSettings();
    const osType = useOsType();
    const binding = settings?.bindings?.transcribe?.current_binding ?? "fn";
    const keyLabel = keycapLabel(binding, osType) || "fn";
    const titleId = useId();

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
        titleId={titleId}
      >
        <ChoiceCards
          labelledBy={titleId}
          value={selected}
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
