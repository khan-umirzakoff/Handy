import React, { useState, useEffect } from "react";
import { getVersion } from "@tauri-apps/api/app";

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
    <div className="flex flex-col gap-2 px-3 text-[12px] text-ink-2">
      <div className="flex min-w-0 flex-col items-start gap-1.5">
        <ModelSelector />
        <TranscriptionStatus onShowHistory={onShowHistory} />
      </div>
      <div className="flex min-w-0 flex-col items-start gap-1 text-ink-3">
        <UpdateChecker />
        <div className="flex items-center gap-1.5">
          {/* eslint-disable-next-line i18next/no-literal-string */}
          <span>v{version}</span>
          <NoticeChip />
        </div>
      </div>
    </div>
  );
};

export default Footer;
