import { useEffect, useRef, useState, type ReactNode } from "react";
import {
  AnimatePresence,
  motion,
  useInView,
  useReducedMotion,
} from "motion/react";
import { Code2, Mail, MessageCircle, NotebookPen, Plane } from "lucide-react";
import { cn } from "@/lib/utils";

const ease = [0.22, 1, 0.36, 1] as const;
const WORDS = ["oʻzbekcha", "gʻisht", "choʻntak", "qoʻngʻiroq", "shivir"];
const NOTES = [
  { icon: Mail, text: "Hurmatli Dilshod aka, hisobot ilovada." },
  { icon: MessageCircle, text: "Ertaga soat oʻnda uchrashamiz." },
  { icon: NotebookPen, text: "Non, sut, olma." },
];

/** A counter that ticks while the tile is on screen and motion is allowed. */
function useTick(ms: number, live: boolean) {
  const [n, setN] = useState(0);
  useEffect(() => {
    if (!live) return;
    const id = setInterval(() => setN((v) => v + 1), ms);
    return () => clearInterval(id);
  }, [ms, live]);
  return n;
}

function Tile({
  className,
  label,
  small = false,
  children,
}: {
  className?: string;
  label: string;
  small?: boolean;
  children: ReactNode;
}) {
  return (
    <motion.div
      className={cn(
        "relative flex flex-col justify-between overflow-hidden rounded-[32px] p-6 md:p-8",
        className,
      )}
      initial={{ opacity: 0, y: 40 }}
      whileInView={{ opacity: 1, y: 0 }}
      viewport={{ once: true, amount: 0.3 }}
      transition={{ type: "spring", stiffness: 170, damping: 26 }}
    >
      <div className="grid flex-1 place-items-center">{children}</div>
      <span
        className={cn(
          "font-display text-2xl leading-tight font-semibold tracking-tight",
          small ? "md:text-3xl" : "md:text-4xl",
        )}
      >
        {label}
      </span>
    </motion.div>
  );
}

/** Airplane mode goes on; the pill keeps listening. */
function Offline({ live }: { live: boolean }) {
  const ref = useRef<HTMLSpanElement>(null);
  const seen = useInView(ref, { once: true, amount: 0.8 });
  const [on, setOn] = useState(false);
  useEffect(() => {
    if (!seen) return;
    const id = setTimeout(() => setOn(true), 500);
    return () => clearTimeout(id);
  }, [seen]);
  return (
    <div className="flex flex-col items-center gap-8">
      <span
        ref={ref}
        className={cn(
          "flex h-14 w-24 rounded-full p-1 transition-colors duration-300 md:h-16 md:w-28",
          on ? "justify-end bg-teal" : "justify-start bg-white/15",
        )}
      >
        <motion.span
          layout
          transition={{ type: "spring", stiffness: 500, damping: 32 }}
          className="grid size-12 place-items-center rounded-full bg-white md:size-14"
        >
          <Plane className="size-6 text-teal md:size-7" strokeWidth={2} />
        </motion.span>
      </span>
      <span className="flex h-[72px] w-44 items-center justify-center gap-[6px] rounded-full border-2 border-[#30302f] bg-black md:h-24 md:w-64 md:gap-[9px]">
        {[0.3, 0.55, 0.8, 1, 0.95, 0.8, 0.6, 0.45, 0.3, 0.2].map((v, i) => (
          <motion.span
            key={i}
            className="w-[5px] rounded-full bg-white md:w-[7px]"
            style={{ height: 6 }}
            animate={live ? { height: [6, 6 + 34 * v, 6] } : undefined}
            transition={{
              duration: 0.9,
              repeat: Infinity,
              delay: i * 0.07,
              ease: "easeInOut",
            }}
          />
        ))}
      </span>
    </div>
  );
}

function Uzbek({ live }: { live: boolean }) {
  const word = WORDS[useTick(1700, live) % WORDS.length];
  return (
    <span
      className="relative flex h-20 items-center md:h-24"
      aria-hidden="true"
    >
      <AnimatePresence mode="popLayout" initial={false}>
        <motion.span
          key={word}
          className="font-display text-5xl font-semibold tracking-tight md:text-7xl"
          initial={{ y: 40, opacity: 0, filter: "blur(8px)" }}
          animate={{ y: 0, opacity: 1, filter: "blur(0px)" }}
          exit={{ y: -40, opacity: 0, filter: "blur(8px)" }}
          transition={{ duration: 0.5, ease }}
        >
          {word}
        </motion.span>
      </AnimatePresence>
    </span>
  );
}

/** The text lands in mail, then chat, then notes. */
function AnyApp({ live }: { live: boolean }) {
  const note = NOTES[useTick(2200, live) % NOTES.length];
  return (
    <span className="relative h-28 w-full max-w-60" aria-hidden="true">
      <AnimatePresence mode="popLayout" initial={false}>
        <motion.span
          key={note.text}
          className="absolute inset-0 flex flex-col gap-3 rounded-2xl bg-white p-4 shadow-[0_16px_30px_-16px_rgba(42,115,133,0.5)]"
          initial={{ opacity: 0, y: 16, scale: 0.96 }}
          animate={{ opacity: 1, y: 0, scale: 1 }}
          exit={{ opacity: 0, y: -16, scale: 0.96 }}
          transition={{ duration: 0.45, ease }}
        >
          <span className="flex items-center justify-between">
            <note.icon className="size-5 text-teal" strokeWidth={2} />
            <span className="flex gap-1">
              {[0, 1, 2].map((d) => (
                <span key={d} className="size-1.5 rounded-full bg-ink/15" />
              ))}
            </span>
          </span>
          <span className="text-[15px] leading-snug font-medium text-ink">
            {note.text}
          </span>
        </motion.span>
      </AnimatePresence>
    </span>
  );
}

/** Code lines writing themselves: anyone can read how Shivir works. */
function OpenSource() {
  const lines: [number, string][] = [
    [0.5, "bg-teal/60"],
    [0.85, "bg-ink/15"],
    [0.6, "bg-ink/15"],
    [0.35, "bg-ink/15"],
  ];
  return (
    <span
      className="flex w-full max-w-60 flex-col gap-2.5 rounded-2xl bg-canvas p-4"
      aria-hidden="true"
    >
      <Code2 className="mb-1 size-5 text-teal" strokeWidth={2} />
      {lines.map(([w, tone], i) => (
        <motion.span
          key={i}
          className={cn("h-2.5 origin-left rounded-full", tone)}
          style={{ width: `${w * 100}%` }}
          initial={{ scaleX: 0 }}
          whileInView={{ scaleX: 1 }}
          viewport={{ once: true }}
          transition={{ duration: 0.6, ease, delay: 0.2 + i * 0.15 }}
        />
      ))}
    </span>
  );
}

/** Four facts as a bento grid, each shown rather than told. */
export function Facts() {
  const reduce = useReducedMotion();
  const ref = useRef<HTMLDivElement>(null);
  const live = useInView(ref, { amount: 0.2 }) && !reduce;
  return (
    <section
      ref={ref}
      className="mx-auto grid max-w-6xl grid-cols-2 gap-3 px-4 md:h-[520px] md:grid-cols-4 md:grid-rows-2 md:gap-4"
    >
      <Tile
        label="Internetsiz"
        className="col-span-2 h-80 bg-black text-white md:row-span-2 md:h-auto"
      >
        <Offline live={live} />
      </Tile>
      <Tile label="Oʻzbekcha" className="col-span-2 h-52 bg-white md:h-auto">
        <Uzbek live={live} />
      </Tile>
      <Tile
        small
        label="Har qanday ilovada"
        className="h-64 bg-[#e6f1f3] md:h-auto"
      >
        <AnyApp live={live} />
      </Tile>
      <Tile small label="Ochiq kod" className="h-64 bg-white md:h-auto">
        <OpenSource />
      </Tile>
    </section>
  );
}
