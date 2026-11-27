import React, { useEffect, useMemo, useState } from "react";
import { useTranslation } from "react-i18next";
import { Card, Typography } from "@heroui/react";
import { CalendarCheck, MessageSquareText, Type } from "lucide-react";
import { commands, events, type HistoryEntry } from "@/bindings";
import { formatDay } from "@/lib/utils/dayLabel";

const startOfDay = (ms: number) => {
  const d = new Date(ms);
  d.setHours(0, 0, 0, 0);
  return d.getTime();
};

/** The day before, by the calendar (a DST day is 23 or 25 hours). */
const dayBefore = (ms: number) => {
  const d = new Date(ms);
  d.setDate(d.getDate() - 1);
  return d.getTime();
};

const countWords = (text: string) =>
  text.trim() ? text.trim().split(/\s+/u).length : 0;

/**
 * Today's words and dictations, and the run of days with a dictation. The run counts through
 * yesterday until today has one, so it never reads 0 in the morning.
 */
export const homeStats = (entries: HistoryEntry[], now = Date.now()) => {
  const today = startOfDay(now);
  const todays = entries.filter((e) => e.timestamp * 1000 >= today);
  const days = new Set(entries.map((e) => startOfDay(e.timestamp * 1000)));
  let streak = 0;
  let d = days.has(today) ? today : dayBefore(today);
  while (days.has(d)) {
    streak++;
    d = dayBefore(d);
  }
  return {
    words: todays.reduce((n, e) => n + countWords(e.transcription_text), 0),
    dictations: todays.length,
    streak,
  };
};

// shortcut: stats read the newest STATS_PAGE entries in one call, not a SQL aggregate; past
// that many dictations a long streak undercounts. Add a get_home_stats command when it matters.
const STATS_PAGE = 2000;

/** Every entry the numbers need, refreshed whenever history changes. */
const useStatsEntries = () => {
  const [entries, setEntries] = useState<HistoryEntry[]>([]);
  useEffect(() => {
    let alive = true;
    const load = async () => {
      const res = await commands.getHistoryEntries(null, STATS_PAGE);
      if (alive && res.status === "ok") setEntries(res.data.entries);
    };
    void load();
    const unlisten = events.historyUpdatePayload.listen(() => void load());
    return () => {
      alive = false;
      void unlisten.then((u) => u());
    };
  }, []);
  return entries;
};

const greetingKey = (hour: number) =>
  hour < 12 ? "morning" : hour < 18 ? "day" : "evening";

const Stat: React.FC<{
  icon: React.ElementType;
  value: number;
  label: string;
  accent?: boolean;
  locale: string;
}> = ({ icon: Icon, value, label, accent, locale }) => (
  <Card className="gap-4 p-5 max-[900px]:p-4">
    <span
      className={`grid size-10 place-items-center rounded-2xl ${accent ? "bg-accent-soft text-accent-soft-foreground" : "bg-default text-muted"}`}
    >
      <Icon width={20} height={20} strokeWidth={1.8} aria-hidden="true" />
    </span>
    <div className="flex flex-col gap-0.5">
      <span className="text-3xl font-semibold tracking-tight tabular-nums">
        {value.toLocaleString(locale)}
      </span>
      <span className="text-sm text-muted">{label}</span>
    </div>
  </Card>
);

/** Home's top: a greeting and today's numbers, shown as numbers, not sentences. */
export const HomeHeader: React.FC<{
  entries: HistoryEntry[];
  actions?: React.ReactNode;
}> = ({ entries, actions }) => {
  const { t, i18n } = useTranslation();
  const all = useStatsEntries();
  const stats = useMemo(() => homeStats(all), [all]);
  const today = formatDay(new Date(), i18n.language);

  return (
    <header className="flex w-full flex-col gap-6">
      <div className="flex items-start justify-between gap-4">
        <div className="flex flex-col gap-1">
          <Typography type="h2" render={(props) => <h1 {...props} />}>
            {t(`home.greeting.${greetingKey(new Date().getHours())}`)}
          </Typography>
          <Typography
            type="body-sm"
            color="muted"
            className="first-letter:uppercase"
          >
            {today}
          </Typography>
        </div>
        {actions}
      </div>
      {entries.length > 0 && (
        <div className="grid grid-cols-3 gap-4 max-[900px]:gap-3">
          <Stat
            icon={Type}
            value={stats.words}
            label={t("home.stats.wordsToday")}
            accent
            locale={i18n.language}
          />
          <Stat
            icon={MessageSquareText}
            value={stats.dictations}
            label={t("home.stats.dictationsToday")}
            locale={i18n.language}
          />
          <Stat
            icon={CalendarCheck}
            value={stats.streak}
            label={t("home.stats.streak", { count: stats.streak })}
            locale={i18n.language}
          />
        </div>
      )}
    </header>
  );
};
