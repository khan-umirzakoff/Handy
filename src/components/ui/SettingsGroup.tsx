import React from "react";
import { Card } from "@heroui/react";

interface SettingsGroupProps {
  title?: string;
  description?: string;
  children: React.ReactNode;
}

/** A HeroUI card: the group's title in its header, the rows split by separators. */
export const SettingsGroup: React.FC<SettingsGroupProps> = ({
  title,
  description,
  children,
}) => {
  return (
    <Card className="w-full gap-0 p-0">
      {title && (
        <Card.Header className="px-5 pt-5 pb-1">
          <Card.Title className="text-lg font-semibold">{title}</Card.Title>
          {description && <Card.Description>{description}</Card.Description>}
        </Card.Header>
      )}
      <Card.Content className="gap-0 divide-y divide-separator">
        {children}
      </Card.Content>
    </Card>
  );
};
