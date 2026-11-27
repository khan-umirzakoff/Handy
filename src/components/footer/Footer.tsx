import React, { useState, useEffect } from "react";
import { getVersion } from "@tauri-apps/api/app";
import { Chip, Separator } from "@heroui/react";

import ModelSelector from "../model-selector";
import UpdateChecker from "../update-checker";
import NoticeChip from "./NoticeChip";
import TranscriptionStatus from "./TranscriptionStatus";

interface FooterProps {
  onShowHistory: () => void;
}

const Footer: React.FC<FooterProps> = ({ onShowHistory }) => {
  const [version, setVersion] = useState("");

  useEffect(() => {
    const fetchVersion = async () => {
      try {
        const appVersion = await getVersion();
        setVersion(appVersion);
      } catch (error) {
        console.error("Failed to get app version:", error);
        setVersion("0.1.2");
      }
    };

    fetchVersion();
  }, []);

  // In the sidebar's foot: model and transcription status, then updates and the version.
  return (
    <div className="flex flex-col gap-3 px-1 text-xs text-muted">
      <div className="flex min-w-0 flex-col items-start gap-1.5">
        <ModelSelector />
        <TranscriptionStatus onShowHistory={onShowHistory} />
      </div>
      <Separator />
      <div className="flex min-w-0 flex-col items-start gap-2 px-2">
        <UpdateChecker />
        <div className="flex items-center gap-1.5">
          {/* eslint-disable-next-line i18next/no-literal-string */}
          <Chip size="sm">v{version}</Chip>
          <NoticeChip />
        </div>
      </div>
    </div>
  );
};

export default Footer;
