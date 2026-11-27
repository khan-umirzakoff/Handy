import React from "react";
import { useTranslation } from "react-i18next";
import { Button } from "./Button";

interface PathDisplayProps {
  path: string;
  onOpen: () => void;
  disabled?: boolean;
}

export const PathDisplay: React.FC<PathDisplayProps> = ({
  path,
  onOpen,
  disabled = false,
}) => {
  const { t } = useTranslation();

  return (
    <div className="flex items-center gap-2">
      {/* A read-only HeroUI field on one line; the full path is in the title and selectable. */}
      <div
        title={path}
        className="flex h-9 min-w-0 flex-1 cursor-text items-center rounded-field bg-default px-3 shadow-[inset_0_0_0_1px_color-mix(in_oklab,var(--foreground)_10%,transparent)] font-mono text-xs text-foreground select-text"
      >
        <span className="truncate">{path}</span>
      </div>
      <Button
        onClick={onOpen}
        variant="secondary"
        size="sm"
        disabled={disabled}
        className="px-3 py-2"
      >
        {t("common.open")}
      </Button>
    </div>
  );
};
