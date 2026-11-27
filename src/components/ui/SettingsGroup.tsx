import React from "react";

interface SettingsGroupProps {
  title?: string;
  description?: string;
  children: React.ReactNode;
}

export const SettingsGroup: React.FC<SettingsGroupProps> = ({
  title,
  description,
  children,
}) => {
  return (
    <section className="flex w-full flex-col gap-3">
      {title && (
        <div className="px-1">
          <h2 className="text-[13px] font-semibold text-ink-2">{title}</h2>
          {description && (
            <p className="mt-0.5 text-[13px] text-ink-3">{description}</p>
          )}
        </div>
      )}
      <div className="rounded-card bg-surface shadow-card overflow-visible">
        <div className="divide-y divide-line">{children}</div>
      </div>
    </section>
  );
};
