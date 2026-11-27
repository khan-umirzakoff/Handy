import React, { useId } from "react";
import { useTranslation } from "react-i18next";
import { Move } from "lucide-react";
import { Button } from "../ui/Button";
import { showBarMoveHint } from "@/lib/barMoveHint";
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

/** The recording pill, picked by picture: how it looks, then where it sits.
 *  Like Flow, the bar is moved by dragging it; the cards stay for the keyboard. */
export const ShowOverlay: React.FC<ShowOverlayProps> = React.memo(
  ({ descriptionMode = "tooltip", grouped = false }) => {
    const { t } = useTranslation();
    const { getSetting, updateSetting } = useSettings();
    const styleId = useId();
    const positionId = useId();
    const dragHintId = useId();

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
          titleId={styleId}
        >
          <ChoiceCards
            labelledBy={styleId}
            value={selectedStyle}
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
            titleId={positionId}
          >
            <ChoiceCards
              labelledBy={positionId}
              value={selectedPosition}
              onChange={(value) => updateSetting("overlay_position", value)}
              choices={POSITIONS.map((position) => ({
                value: position,
                label: t(
                  `settings.advanced.overlay.position.options.${position}`,
                ),
                art: <OverlayArt style={selectedStyle} position={position} />,
              }))}
            />
            <div className="mt-3 flex flex-wrap items-center gap-x-3 gap-y-2">
              <Button
                variant="primary-soft"
                size="sm"
                onClick={() => void showBarMoveHint()}
                aria-describedby={dragHintId}
              >
                <Move className="size-4" aria-hidden="true" />
                {t("settings.advanced.overlay.position.showMe")}
              </Button>
              <span id={dragHintId} className="text-[13px] text-ink-2">
                {t("settings.advanced.overlay.position.dragHint")}
              </span>
            </div>
          </SettingContainer>
        )}
      </>
    );
  },
);
