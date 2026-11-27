import React, { useId } from "react";
import { useTranslation } from "react-i18next";
import { SettingContainer } from "../ui/SettingContainer";
import { ChoiceCards } from "../ui/ChoiceCards";
import { ThemeArt } from "./visuals/SettingArt";
import { useSettings } from "@/hooks/useSettings";
import { applyTheme, THEME_OPTIONS } from "@/lib/utils/theme";
import type { Theme } from "@/bindings";

interface ThemeSelectorProps {
  descriptionMode?: "inline" | "tooltip";
  grouped?: boolean;
}

/** Light, dark or the system's, picked by a small window drawn in each. */
export const ThemeSelector: React.FC<ThemeSelectorProps> = React.memo(
  ({ descriptionMode = "tooltip", grouped = false }) => {
    const { t } = useTranslation();
    const { settings, updateSetting } = useSettings();
    const currentTheme: Theme = settings?.theme ?? "system";
    const titleId = useId();

    const handleThemeChange = (theme: Theme) => {
      applyTheme(theme);
      updateSetting("theme", theme);
    };

    return (
      <SettingContainer
        title={t("theme.title")}
        description={t("theme.description")}
        descriptionMode={descriptionMode}
        grouped={grouped}
        layout="stacked"
        titleId={titleId}
      >
        <ChoiceCards
          labelledBy={titleId}
          value={currentTheme}
          onChange={handleThemeChange}
          choices={THEME_OPTIONS.map((theme) => ({
            value: theme,
            label: t(`theme.options.${theme}`),
            art: <ThemeArt theme={theme} />,
          }))}
        />
      </SettingContainer>
    );
  },
);

ThemeSelector.displayName = "ThemeSelector";
