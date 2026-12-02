import React, {
  useCallback,
  useEffect,
  useLayoutEffect,
  useRef,
  useState,
} from "react";
import { convertFileSrc } from "@tauri-apps/api/core";
import { readFile } from "@tauri-apps/plugin-fs";
import {
  Check,
  Copy,
  Ellipsis,
  FileAudio,
  FilePlus,
  FolderOpen,
  Play,
  RotateCcw,
  Star,
  Trash2,
  X,
} from "lucide-react";
import { useTranslation } from "react-i18next";
import { notify } from "@/stores/noticeStore";
import {
  commands,
  events,
  type HistoryEntry,
  type HistoryUpdatePayload,
} from "@/bindings";
import { useOsType } from "@/hooks/useOsType";
import {
  useTranscriptionJobsStore,
  type ActiveJobStatus,
} from "@/stores/transcriptionJobsStore";
import { AudioPlayer, AudioPlayerGroup } from "../../ui/AudioPlayer";
import { copyToClipboard } from "./clipboard";
import { HomeHeader } from "@/components/hub/HomeHeader";
import { DictationDemo } from "@/components/hub/DictationDemo";
import { formatDay } from "@/lib/utils/dayLabel";
import {
  Button,
  Card,
  Chip,
  Dropdown,
  Label,
  Separator,
  Tooltip,
} from "@heroui/react";
import { useSettings } from "@/hooks/useSettings";
import {
  pickAndTranscribeFiles,
  useFileReadsStore,
  type FileRead,
} from "./transcribeFiles";

const IconButton: React.FC<{
  onClick: () => void;
  title: string;
  disabled?: boolean;
  active?: boolean;
  children: React.ReactNode;
}> = ({ onClick, title, disabled, active, children }) => (
  // HeroUI's Button takes no `title`; the wrapper keeps the native hover hint.
  <span title={title} className="inline-flex">
    <Button
      isIconOnly
      size="sm"
      variant="ghost"
      onPress={onClick}
      isDisabled={disabled}
      aria-label={title}
      className={active ? "text-accent" : "text-muted"}
    >
      {children}
    </Button>
  </span>
);

const PAGE_SIZE = 30;

// Long text folds to this many lines until "Show more".
const FOLDED_LINES = 4;

// The pulse of an entry's text while it's being transcribed.
const TRANSCRIBE_PULSE = {
  animation: "transcribe-pulse 3s ease-in-out infinite",
};

const TranscribePulseKeyframes: React.FC = () => (
  <style>{`
    @keyframes transcribe-pulse {
      0%, 100% { color: var(--muted); }
      50% { color: var(--foreground); }
    }
  `}</style>
);

// A dropped or picked file while its audio is read, before it's an entry.
const FileReadRow: React.FC<{ read: FileRead }> = ({ read }) => {
  const { t } = useTranslation();
  return (
    <div className="flex flex-col gap-2 px-5 py-4">
      <span
        className="flex h-7 min-w-0 items-center gap-1 text-sm text-muted"
        title={read.name}
      >
        <FileAudio width={14} height={14} className="shrink-0" />
        <span className="truncate">{read.name}</span>
      </span>
      <p className="italic text-sm w-full" style={TRANSCRIBE_PULSE}>
        <TranscribePulseKeyframes />
        {t("settings.history.readingFile")}
      </p>
    </div>
  );
};

interface HeaderButtonProps {
  onClick: () => void;
  label: string;
  icon: import("lucide-react").LucideIcon;
}

const HeaderButton: React.FC<HeaderButtonProps> = ({
  onClick,
  label,
  icon: Icon,
}) => (
  <Tooltip delay={500} closeDelay={0}>
    <Button
      isIconOnly
      size="lg"
      variant="tertiary"
      onPress={onClick}
      aria-label={label}
    >
      <Icon strokeWidth={1.8} />
    </Button>
    <Tooltip.Content placement="bottom">{label}</Tooltip.Content>
  </Tooltip>
);

export const HistorySettings: React.FC = () => {
  const { t, i18n } = useTranslation();
  const osType = useOsType();
  const { settings } = useSettings();
  const shortcut = settings?.bindings?.transcribe?.current_binding ?? "fn";
  const jobs = useTranscriptionJobsStore((state) => state.jobs);
  const reads = useFileReadsStore((state) => state.reads);
  const [entries, setEntries] = useState<HistoryEntry[]>([]);
  const [loading, setLoading] = useState(true);
  const [hasMore, setHasMore] = useState(true);
  const sentinelRef = useRef<HTMLDivElement>(null);
  const entriesRef = useRef<HistoryEntry[]>([]);
  const loadingRef = useRef(false);

  // Keep ref in sync for use in IntersectionObserver callback
  useEffect(() => {
    entriesRef.current = entries;
  }, [entries]);

  const loadPage = useCallback(async (cursor?: number) => {
    const isFirstPage = cursor === undefined;
    if (!isFirstPage && loadingRef.current) return;
    loadingRef.current = true;

    if (isFirstPage) setLoading(true);

    try {
      const result = await commands.getHistoryEntries(
        cursor ?? null,
        PAGE_SIZE,
      );
      if (result.status === "ok") {
        const { entries: newEntries, has_more } = result.data;
        setEntries((prev) => {
          if (isFirstPage) return newEntries;
          const existingIds = new Set(prev.map((entry) => entry.id));
          return [
            ...prev,
            ...newEntries.filter((entry) => !existingIds.has(entry.id)),
          ];
        });
        setHasMore(has_more);
      }
    } catch (error) {
      console.error("Failed to load history entries:", error);
    } finally {
      setLoading(false);
      loadingRef.current = false;
    }
  }, []);

  // Initial load
  useEffect(() => {
    loadPage();
  }, [loadPage]);

  // Infinite scroll via IntersectionObserver
  useEffect(() => {
    if (loading) return;

    const sentinel = sentinelRef.current;
    if (!sentinel || !hasMore) return;

    const observer = new IntersectionObserver(
      (observerEntries) => {
        const first = observerEntries[0];
        if (first.isIntersecting) {
          const lastEntry = entriesRef.current[entriesRef.current.length - 1];
          if (lastEntry) {
            loadPage(lastEntry.id);
          }
        }
      },
      { threshold: 0 },
    );

    observer.observe(sentinel);
    return () => observer.disconnect();
  }, [loading, hasMore, loadPage]);

  // Listen for new entries added from the transcription pipeline
  useEffect(() => {
    const unlisten = events.historyUpdatePayload.listen((event) => {
      const payload: HistoryUpdatePayload = event.payload;
      if (payload.action === "added") {
        setEntries((prev) => [
          payload.entry,
          ...prev.filter((entry) => entry.id !== payload.entry.id),
        ]);
      } else if (payload.action === "updated") {
        setEntries((prev) =>
          prev.map((e) => (e.id === payload.entry.id ? payload.entry : e)),
        );
      }
      // "deleted" and "toggled" are handled by optimistic updates only,
      // so we intentionally ignore them here to avoid double-mutation.
    });

    return () => {
      unlisten.then((fn) => fn());
    };
  }, []);

  const toggleSaved = async (id: number) => {
    // Optimistic update
    setEntries((prev) =>
      prev.map((e) => (e.id === id ? { ...e, saved: !e.saved } : e)),
    );
    try {
      const result = await commands.toggleHistoryEntrySaved(id);
      if (result.status !== "ok") {
        // Revert on failure
        setEntries((prev) =>
          prev.map((e) => (e.id === id ? { ...e, saved: !e.saved } : e)),
        );
      }
    } catch (error) {
      console.error("Failed to toggle saved status:", error);
      // Revert on failure
      setEntries((prev) =>
        prev.map((e) => (e.id === id ? { ...e, saved: !e.saved } : e)),
      );
    }
  };

  const getAudioUrl = useCallback(
    async (fileName: string) => {
      try {
        const result = await commands.getAudioFilePath(fileName);
        if (result.status === "ok") {
          if (osType === "linux") {
            const fileData = await readFile(result.data);
            const blob = new Blob([fileData], { type: "audio/wav" });
            return URL.createObjectURL(blob);
          }
          return convertFileSrc(result.data, "asset");
        }
        return null;
      } catch (error) {
        console.error("Failed to get audio file path:", error);
        return null;
      }
    },
    [osType],
  );

  const deleteAudioEntry = async (id: number) => {
    // Optimistically remove
    setEntries((prev) => prev.filter((e) => e.id !== id));
    try {
      const result = await commands.deleteHistoryEntry(id);
      if (result.status !== "ok") {
        throw new Error(String(result.error));
      }
    } catch (error) {
      console.error("Failed to delete entry:", error);
      loadPage();
      throw error;
    }
  };

  const transcribeFile = async () => {
    try {
      await pickAndTranscribeFiles();
    } catch (error) {
      console.error("Failed to pick a file to transcribe:", error);
      notify({ title: t("settings.history.transcribeFailed") });
    }
  };

  const openRecordingsFolder = async () => {
    try {
      const result = await commands.openRecordingsFolder();
      if (result.status !== "ok") {
        throw new Error(String(result.error));
      }
    } catch (error) {
      console.error("Failed to open recordings folder:", error);
    }
  };

  const actions = (
    <div className="flex items-center gap-2">
      <HeaderButton
        onClick={transcribeFile}
        label={t("settings.history.transcribeFile")}
        icon={FilePlus}
      />
      <HeaderButton
        onClick={openRecordingsFolder}
        label={t("settings.history.openFolder")}
        icon={FolderOpen}
      />
    </div>
  );

  if (loading) {
    return (
      <div className="w-full">
        <HomeHeader entries={[]} actions={actions} />
      </div>
    );
  }

  const groups = groupByDay(entries, i18n.language, t);

  return (
    <div className="flex w-full flex-col gap-8">
      <HomeHeader entries={entries} actions={actions} />
      {entries.length === 0 && reads.length === 0 ? (
        <DictationDemo binding={shortcut} osType={osType} />
      ) : (
        <AudioPlayerGroup>
          {reads.length > 0 && (
            <Card className="gap-0 p-0 divide-y divide-separator">
              {reads.map((read) => (
                <FileReadRow key={`read-${read.id}`} read={read} />
              ))}
            </Card>
          )}
          {groups.map((group) => (
            <Card
              key={group.key}
              render={(props) => <section {...props} />}
              aria-labelledby={`day-${group.key}`}
              className="gap-0 p-0"
            >
              <Card.Header className="px-5 pt-5 pb-2">
                <h2
                  id={`day-${group.key}`}
                  className="text-lg font-semibold first-letter:uppercase"
                >
                  {group.label}
                </h2>
              </Card.Header>
              <ul
                role="list"
                className="divide-y divide-separator overflow-hidden rounded-b-3xl"
              >
                {group.entries.map((entry) => (
                  <HistoryEntryComponent
                    key={entry.id}
                    entry={entry}
                    job={jobs[entry.id]}
                    onToggleSaved={() => toggleSaved(entry.id)}
                    onCopyText={() => copyToClipboard(entry.transcription_text)}
                    getAudioUrl={getAudioUrl}
                    deleteAudio={deleteAudioEntry}
                    retryTranscription={commands.retryHistoryEntryTranscription}
                    cancelTranscription={
                      commands.cancelHistoryEntryTranscription
                    }
                  />
                ))}
              </ul>
            </Card>
          ))}
          {/* Sentinel for infinite scroll */}
          <div ref={sentinelRef} className="h-1" />
        </AudioPlayerGroup>
      )}
    </div>
  );
};

/** Entries split into days, newest first: "Today", "Yesterday", then dates. */
const groupByDay = (
  entries: HistoryEntry[],
  locale: string,
  t: (key: string) => string,
) => {
  const start = (ms: number) => {
    const d = new Date(ms);
    d.setHours(0, 0, 0, 0);
    return d.getTime();
  };
  const today = start(Date.now());

  const groups: { key: number; label: string; entries: HistoryEntry[] }[] = [];
  for (const entry of entries) {
    const key = start(entry.timestamp * 1000);
    let group = groups[groups.length - 1];
    if (!group || group.key !== key) {
      const label =
        key === today
          ? t("home.day.today")
          : key === today - 86_400_000
            ? t("home.day.yesterday")
            : formatDay(new Date(key), locale);
      group = { key, label, entries: [] };
      groups.push(group);
    }
    group.entries.push(entry);
  }
  return groups;
};

interface HistoryEntryProps {
  entry: HistoryEntry;
  job?: ActiveJobStatus;
  onToggleSaved: () => void;
  onCopyText: () => Promise<boolean>;
  getAudioUrl: (fileName: string) => Promise<string | null>;
  deleteAudio: (id: number) => Promise<void>;
  retryTranscription: (id: number) => Promise<void>;
  cancelTranscription: (id: number) => Promise<void>;
}

const HistoryEntryComponent: React.FC<HistoryEntryProps> = ({
  entry,
  job,
  onToggleSaved,
  onCopyText,
  getAudioUrl,
  deleteAudio,
  retryTranscription,
  cancelTranscription,
}) => {
  const { t, i18n } = useTranslation();
  const [showCopied, setShowCopied] = useState(false);
  // Pressed cancel: a running job stops after its current chunk.
  const [cancelling, setCancelling] = useState(false);
  const [expanded, setExpanded] = useState(false);
  const [showAudio, setShowAudio] = useState(false);
  const [menuOpen, setMenuOpen] = useState(false);
  const [overflows, setOverflows] = useState(false);
  const textRef = useRef<HTMLParagraphElement>(null);

  // Queued or being transcribed in the background.
  const retrying = job !== undefined;
  useEffect(() => {
    if (!retrying) setCancelling(false);
  }, [retrying]);
  const hasTranscription = entry.transcription_text.trim().length > 0;
  const folded = hasTranscription && !retrying && !expanded;

  // Offer "Show more" only when the folded text is actually cut off.
  useLayoutEffect(() => {
    const el = textRef.current;
    if (!el || !folded) return;
    const measure = () => setOverflows(el.scrollHeight > el.clientHeight + 1);
    measure();
    const observer = new ResizeObserver(measure);
    observer.observe(el);
    return () => observer.disconnect();
  }, [folded, entry.transcription_text]);

  const handleLoadAudio = useCallback(
    () => getAudioUrl(entry.file_name),
    [getAudioUrl, entry.file_name],
  );

  const handleCopyText = async () => {
    if (!hasTranscription) {
      return;
    }

    const copied = await onCopyText();
    if (!copied) {
      notify({ title: t("settings.history.copyError") });
      return;
    }

    setShowCopied(true);
    setTimeout(() => setShowCopied(false), 2000);
  };

  const handleDeleteEntry = async () => {
    try {
      await deleteAudio(entry.id);
    } catch (error) {
      console.error("Failed to delete entry:", error);
      notify({ title: t("settings.history.deleteError") });
    }
  };

  const time = new Intl.DateTimeFormat(i18n.language, {
    hour: "2-digit",
    minute: "2-digit",
  }).format(new Date(entry.timestamp * 1000));

  let progressText = t("settings.history.transcribing");
  if (job?.state === "queued") {
    progressText = t("settings.history.waiting");
  } else if (job?.state === "running" && job.percent > 0) {
    progressText = t("settings.history.transcribingPercent", {
      percent: job.percent,
    });
  }

  return (
    <li className="group relative grid grid-cols-[56px_minmax(0,1fr)] items-start gap-x-4 px-5 py-4 transition-colors duration-150 hover:bg-surface-hover focus-within:bg-surface-hover">
      <div className="flex flex-col items-start gap-1.5">
        <time
          dateTime={new Date(entry.timestamp * 1000).toISOString()}
          className="pt-px text-sm leading-6 text-muted tabular-nums"
        >
          {time}
        </time>
        {entry.saved && (
          <Star
            width={13}
            height={13}
            fill="currentColor"
            className="text-accent"
            aria-label={t("settings.history.unsave")}
          />
        )}
      </div>

      <div className="flex min-w-0 flex-col items-start gap-1.5">
        <p
          ref={textRef}
          className={`w-full text-base leading-6 ${
            retrying
              ? "text-muted"
              : hasTranscription
                ? "text-foreground select-text cursor-text whitespace-pre-wrap break-words"
                : "text-muted"
          }`}
          style={
            retrying
              ? TRANSCRIBE_PULSE
              : folded
                ? {
                    display: "-webkit-box",
                    WebkitLineClamp: FOLDED_LINES,
                    WebkitBoxOrient: "vertical",
                    overflow: "hidden",
                  }
                : undefined
          }
        >
          {retrying && <TranscribePulseKeyframes />}
          {retrying
            ? progressText
            : hasTranscription
              ? entry.transcription_text
              : entry.source_name
                ? // Cancelled, interrupted by a quit, or failed.
                  t("settings.history.notTranscribed")
                : t("settings.history.transcriptionFailed")}
        </p>
        {hasTranscription && !retrying && (expanded || overflows) && (
          <Button
            size="sm"
            variant="ghost"
            onPress={() => setExpanded(!expanded)}
            className="-ms-3 text-accent-soft-foreground"
          >
            {expanded
              ? t("settings.history.showLess")
              : t("settings.history.showMore")}
          </Button>
        )}
        {entry.source_name && (
          <Chip className="max-w-full gap-1 text-muted">
            <FileAudio width={13} height={13} className="shrink-0" />
            <Chip.Label className="truncate" title={entry.source_name}>
              {entry.source_name}
            </Chip.Label>
          </Chip>
        )}
        {showAudio && (
          <AudioPlayer
            onLoadRequest={handleLoadAudio}
            autoPlay
            className="mt-1 w-full"
          />
        )}
      </div>

      <div
        className={`absolute end-3 top-2.5 flex items-center gap-0.5 rounded-full bg-overlay p-1 shadow-overlay transition-opacity duration-150 ${
          showAudio || showCopied || menuOpen
            ? "opacity-100"
            : "opacity-0 group-hover:opacity-100 group-focus-within:opacity-100"
        }`}
      >
        <IconButton
          onClick={() => setShowAudio(!showAudio)}
          active={showAudio}
          title={showAudio ? t("home.hideAudio") : t("home.listen")}
        >
          <Play
            width={15}
            height={15}
            fill={showAudio ? "currentColor" : "none"}
          />
        </IconButton>
        <IconButton
          onClick={handleCopyText}
          disabled={!hasTranscription || retrying}
          active={showCopied}
          title={
            showCopied
              ? t("home.copied")
              : t("settings.history.copyToClipboard")
          }
        >
          {showCopied ? (
            <Check width={16} height={16} />
          ) : (
            <Copy width={16} height={16} />
          )}
        </IconButton>
        <Dropdown isOpen={menuOpen} onOpenChange={setMenuOpen}>
          <Button
            isIconOnly
            size="sm"
            variant="ghost"
            aria-label={t("home.more")}
            className="text-muted"
          >
            <Ellipsis width={16} height={16} />
          </Button>
          <Dropdown.Popover placement="bottom end" className="min-w-[200px]">
            <Dropdown.Menu
              disabledKeys={cancelling ? ["cancel"] : []}
              onAction={(key) => {
                if (key === "save") onToggleSaved();
                else if (key === "cancel") {
                  setCancelling(true);
                  void cancelTranscription(entry.id);
                } else if (key === "retry") void retryTranscription(entry.id);
                else if (key === "delete") void handleDeleteEntry();
              }}
            >
              <Dropdown.Item
                id="save"
                textValue={
                  entry.saved
                    ? t("settings.history.unsave")
                    : t("settings.history.save")
                }
              >
                <Star
                  className="size-4 shrink-0 text-muted"
                  fill={entry.saved ? "currentColor" : "none"}
                />
                <Label>
                  {entry.saved
                    ? t("settings.history.unsave")
                    : t("settings.history.save")}
                </Label>
              </Dropdown.Item>
              {/* Keyed apart: React Aria throws if one item's id changes. */}
              {retrying ? (
                <Dropdown.Item
                  key="cancel"
                  id="cancel"
                  textValue={t("settings.history.cancelTranscription")}
                >
                  <X className="size-4 shrink-0 text-muted" />
                  <Label>{t("settings.history.cancelTranscription")}</Label>
                </Dropdown.Item>
              ) : (
                <Dropdown.Item
                  key="retry"
                  id="retry"
                  textValue={t("settings.history.retranscribe")}
                >
                  <RotateCcw className="size-4 shrink-0 text-muted" />
                  <Label>{t("settings.history.retranscribe")}</Label>
                </Dropdown.Item>
              )}
              <Separator />
              <Dropdown.Item
                id="delete"
                variant="danger"
                textValue={t("settings.history.delete")}
              >
                <Trash2 className="size-4 shrink-0 text-danger" />
                <Label>{t("settings.history.delete")}</Label>
              </Dropdown.Item>
            </Dropdown.Menu>
          </Dropdown.Popover>
        </Dropdown>
      </div>
    </li>
  );
};
