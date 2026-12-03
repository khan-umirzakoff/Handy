import { useEffect, useRef, useState, type ReactNode } from "react";
import {
  AnimatePresence,
  motion,
  useInView,
  useReducedMotion,
} from "motion/react";
import NumberFlow from "@number-flow/react";
import { Globe, Mail, MessageCircle, NotebookPen, Wifi } from "lucide-react";
import { cn } from "@/lib/utils";

const ease = [0.22, 1, 0.36, 1] as const;
const WORDS = ["oʻzbekcha", "gʻisht", "choʻntak", "qoʻngʻiroq", "shivir"];
const APPS = [Mail, MessageCircle, NotebookPen, Globe];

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

/** Wi-Fi gets crossed out; the pill keeps listening. */
function Offline({ live }: { live: boolean }) {
  return (
    <div className="flex flex-col items-center gap-8">
      <span className="relative grid size-20 place-items-center rounded-3xl bg-white/10 md:size-28 md:rounded-[32px]">
        <Wifi className="size-10 text-white/80 md:size-14" strokeWidth={1.8} />
        <svg
          className="absolute inset-0 size-full"
          viewBox="0 0 80 80"
          aria-hidden="true"
        >
          <motion.line
            x1="22"
            y1="22"
            x2="58"
            y2="58"
            stroke="#ee6a6a"
            strokeWidth="4"
            strokeLinecap="round"
            initial={{ pathLength: live ? 0 : 1 }}
            whileInView={{ pathLength: 1 }}
            viewport={{ once: true }}
            transition={{ duration: 0.6, delay: 0.4, ease }}
          />
        </svg>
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

/** The caret hops between apps: the text goes wherever you type. */
function AnyApp({ live }: { live: boolean }) {
  const at = useTick(1200, live) % APPS.length;
  return (
    <span className="grid grid-cols-2 gap-3 md:gap-2" aria-hidden="true">
      {APPS.map((Icon, i) => (
        <motion.span
          key={i}
          className="grid size-14 place-items-center rounded-2xl bg-white md:size-12 md:rounded-xl"
          animate={{
            scale: i === at ? 1.1 : 1,
            boxShadow:
              i === at
                ? "0 0 0 3px #2a7385, 0 12px 24px -10px rgba(42,115,133,0.6)"
                : "0 0 0 0px #2a7385, 0 0 0 0 rgba(0,0,0,0)",
          }}
          transition={{ type: "spring", stiffness: 380, damping: 26 }}
        >
          <Icon
            className={cn("size-6", i === at ? "text-teal" : "text-ink-2")}
            strokeWidth={1.8}
          />
        </motion.span>
      ))}
    </span>
  );
}

function Free() {
  const ref = useRef<HTMLSpanElement>(null);
  const seen = useInView(ref, { once: true, amount: 0.6 });
  return (
    <span
      ref={ref}
      className="flex items-baseline gap-2 font-display font-semibold tracking-tight"
    >
      <NumberFlow value={seen ? 0 : 99} className="text-7xl md:text-8xl" />
      <span className="text-2xl text-ink-2 md:text-3xl">soʻm</span>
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
      <Tile small label="Bepul" className="h-64 bg-white md:h-auto">
        <Free />
      </Tile>
    </section>
  );
}
