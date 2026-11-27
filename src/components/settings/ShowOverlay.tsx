import React from "react";
import { useTranslation } from "react-i18next";
import { SettingContainer } from "../ui/SettingContainer";
import { ChoiceCards } from "../ui/ChoiceCards";
import { OverlayArt } from "./visuals/SettingArt";
import { useSettings } from "../../hooks/useSettings";
import type { OverlayPosition, OverlayStyle } from "@/bindings";

interface ShowOverlayProps {
  descriptionMode?: "inline" | "tooltip";
  grouped?: boolean;
}

const STYLES: OverlayStyle[] = ["none", "minimal", "live"];
const POSITIONS: OverlayPosition[] = ["bottom", "left", "right"];

/** The recording pill, picked by picture: how it looks, then where it sits. */
export const ShowOverlay: React.FC<ShowOverlayProps> = React.memo(
  ({ descriptionMode = "tooltip", grouped = false }) => {
    const { t } = useTranslation();
    const { getSetting, updateSetting, isUpdating } = useSettings();

    const selectedStyle = (getSetting("overlay_style") ||
      "live") as OverlayStyle;
    const storedPosition = getSetting("overlay_position");
    const selectedPosition: OverlayPosition =
      storedPosition === "left" || storedPosition === "right"
        ? storedPosition
        : "bottom";

    return (
      <>
        <SettingContainer
          title={t("settings.advanced.overlay.style.title")}
          description={t("settings.advanced.overlay.style.description")}
          descriptionMode={descriptionMode}
          grouped={grouped}
          layout="stacked"
        >
          <ChoiceCards
            label={t("settings.advanced.overlay.style.title")}
            value={selectedStyle}
            disabled={isUpdating("overlay_style")}
            onChange={(value) => updateSetting("overlay_style", value)}
            choices={STYLES.map((style) => ({
              value: style,
              label: t(`settings.advanced.overlay.style.options.${style}`),
              // Drawn at the bottom whatever the position, where the styles differ most.
              art: <OverlayArt style={style} position="bottom" />,
            }))}
          />
        </SettingContainer>

        {selectedStyle !== "none" && (
          <SettingContainer
            title={t("settings.advanced.overlay.position.title")}
            description={t("settings.advanced.overlay.position.description")}
            descriptionMode={descriptionMode}
            grouped={grouped}
            layout="stacked"
          >
            <ChoiceCards
              label={t("settings.advanced.overlay.position.title")}
              value={selectedPosition}
              disabled={isUpdating("overlay_position")}
              onChange={(value) => updateSetting("overlay_position", value)}
              choices={POSITIONS.map((position) => ({
                value: position,
                label: t(
                  `settings.advanced.overlay.position.options.${position}`,
                ),
                art: <OverlayArt style={selectedStyle} position={position} />,
              }))}
            />
          </SettingContainer>
        )}
      </>
    );
  },
);
