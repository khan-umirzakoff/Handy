import React from "react";
import { useTranslation } from "react-i18next";
import { Button } from "@heroui/react";
import {
  Cog,
  Cpu,
  FlaskConical,
  House,
  Info,
  SlidersHorizontal,
  Sparkles,
} from "lucide-react";
import HandyTextLogo from "./icons/HandyTextLogo";
import { useSettings } from "../hooks/useSettings";
import {
  GeneralSettings,
  AdvancedSettings,
  HistorySettings,
  AboutSettings,
  PostProcessingSettings,
  ModelsSettings,
} from "./settings";

export type SidebarSection = keyof typeof SECTIONS_CONFIG;

interface IconProps {
  width?: number | string;
  height?: number | string;
  size?: number | string;
  className?: string;
  [key: string]: any;
}

interface SectionConfig {
  labelKey: string;
  icon: React.ComponentType<IconProps>;
  /** `null` when App renders the section itself (Debug, with its handlers). */
  component: React.ComponentType | null;
  enabled: (settings: any) => boolean;
}

export const SECTIONS_CONFIG = {
  // Home: today's numbers and every dictation, newest first.
  history: {
    labelKey: "sidebar.home",
    icon: House,
    component: HistorySettings,
    enabled: () => true,
  },
  models: {
    labelKey: "sidebar.models",
    icon: Cpu,
    component: ModelsSettings,
    enabled: () => true,
  },
  general: {
    labelKey: "sidebar.general",
    icon: SlidersHorizontal,
    component: GeneralSettings,
    enabled: () => true,
  },
  advanced: {
    labelKey: "sidebar.advanced",
    icon: Cog,
    component: AdvancedSettings,
    enabled: () => true,
  },
  postprocessing: {
    labelKey: "sidebar.postProcessing",
    icon: Sparkles,
    component: PostProcessingSettings,
    enabled: (settings) => settings?.post_process_enabled ?? false,
  },
  debug: {
    labelKey: "sidebar.debug",
    icon: FlaskConical,
    component: null,
    enabled: (settings) => settings?.debug_mode ?? false,
  },
  about: {
    labelKey: "sidebar.about",
    icon: Info,
    component: AboutSettings,
    enabled: () => true,
  },
} as const satisfies Record<string, SectionConfig>;

interface SidebarProps {
  activeSection: SidebarSection;
  onSectionChange: (section: SidebarSection) => void;
  /** Status shown at the sidebar's foot (model, updates, version). */
  footer?: React.ReactNode;
}

export const Sidebar: React.FC<SidebarProps> = ({
  activeSection,
  onSectionChange,
  footer,
}) => {
  const { t } = useTranslation();
  const { settings } = useSettings();

  const availableSections = Object.entries(SECTIONS_CONFIG)
    .filter(([_, config]) => config.enabled(settings))
    .map(([id, config]) => ({ id: id as SidebarSection, ...config }));

  return (
    <nav
      aria-label={t("sidebar.label")}
      className="flex w-[232px] shrink-0 flex-col px-3 pb-4 max-[900px]:w-[200px]"
    >
      <div className="flex h-16 items-center px-3">
        <HandyTextLogo width={96} />
      </div>
      <div className="flex flex-col gap-1">
        {availableSections.map((section) => {
          const Icon = section.icon;
          const isActive = activeSection === section.id;
          return (
            <Button
              key={section.id}
              size="lg"
              fullWidth
              variant="ghost"
              aria-current={isActive ? "page" : undefined}
              onPress={() => onSectionChange(section.id)}
              className={`justify-start gap-3 px-3 font-medium ${
                isActive
                  ? "bg-surface text-foreground shadow-surface"
                  : "text-muted hover:text-foreground"
              }`}
            >
              <Icon
                strokeWidth={1.8}
                className={isActive ? "text-accent" : undefined}
              />
              <span className="truncate" title={t(section.labelKey)}>
                {t(section.labelKey)}
              </span>
            </Button>
          );
        })}
      </div>
      {footer && <div className="mt-auto pt-4">{footer}</div>}
    </nav>
  );
};
