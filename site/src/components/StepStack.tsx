import { useRef, type ReactNode } from "react";
import {
  motion,
  useReducedMotion,
  useScroll,
  useTransform,
  type MotionValue,
} from "motion/react";
import { cn } from "@/lib/utils";

const ease = [0.22, 1, 0.36, 1] as const;

function Keycap() {
  return (
    <motion.span
      className="grid size-40 place-items-center rounded-[36px] border-2 border-black/10 bg-white font-display text-7xl font-semibold text-ink md:size-52 md:text-8xl"
      animate={{
        y: [0, 0, 10, 10, 0],
        boxShadow: [
          "0 14px 0 rgba(0,0,0,0.12)",
          "0 14px 0 rgba(0,0,0,0.12)",
          "0 4px 0 rgba(0,0,0,0.12)",
          "0 4px 0 rgba(0,0,0,0.12)",
          "0 14px 0 rgba(0,0,0,0.12)",
        ],
      }}
      transition={{
        duration: 2.4,
        repeat: Infinity,
        times: [0, 0.3, 0.4, 0.85, 1],
      }}
    >
      fn
    </motion.span>
  );
}

function Voice() {
  return (
    <span className="flex h-40 items-center gap-2.5 md:h-52 md:gap-3.5">
      {[0.3, 0.55, 0.8, 1, 0.9, 0.7, 0.45, 0.25].map((v, i) => (
        <motion.span
          key={i}
          className="w-3 rounded-full bg-white md:w-4"
          animate={{ height: [20, 150 * v, 20] }}
          transition={{
            duration: 1.1,
            repeat: Infinity,
            delay: i * 0.09,
            ease: "easeInOut",
          }}
        />
      ))}
    </span>
  );
}

function Landed() {
  const words = "Ertaga soat oʻnda uchrashamiz.".split(" ");
  return (
    <p className="max-w-md font-display text-4xl leading-tight font-medium tracking-tight text-ink md:text-6xl">
      {words.map((w, i) => (
        <motion.span
          key={i}
          className="inline-block"
          initial={{ opacity: 0, y: 18, filter: "blur(10px)" }}
          whileInView={{ opacity: 1, y: 0, filter: "blur(0px)" }}
          viewport={{ once: false, amount: 0.8 }}
          transition={{ duration: 0.6, ease, delay: 0.15 + i * 0.07 }}
        >
          {w}&nbsp;
        </motion.span>
      ))}
      <span className="ml-1 inline-block h-[0.9em] w-1.5 translate-y-1 animate-pulse rounded bg-teal motion-reduce:animate-none" />
    </p>
  );
}

const CARDS: { label: string; className: string; visual: ReactNode }[] = [
  { label: "Bosib turing", className: "bg-white text-ink", visual: <Keycap /> },
  { label: "Gapiring", className: "bg-black text-white", visual: <Voice /> },
  {
    label: "Matn tayyor",
    className: "bg-[#e6f1f3] text-ink",
    visual: <Landed />,
  },
];

function Card({
  i,
  card,
  progress,
  range,
  targetScale,
}: {
  i: number;
  card: (typeof CARDS)[number];
  progress: MotionValue<number>;
  range: [number, number];
  targetScale: number;
}) {
  const reduce = useReducedMotion();
  const scale = useTransform(progress, range, [1, targetScale]);
  return (
    <div className="sticky top-0 flex h-svh items-center justify-center px-4">
      <motion.div
        style={{ scale: reduce ? 1 : scale, top: `calc(-4vh + ${i * 28}px)` }}
        className={cn(
          "relative flex h-[68svh] max-h-[620px] w-full max-w-5xl origin-top flex-col justify-between overflow-hidden rounded-[40px] p-7 shadow-[0_-20px_60px_-30px_rgba(0,0,0,0.35)] md:rounded-[56px] md:p-12",
          card.className,
        )}
      >
        <span className="font-display text-xl font-semibold opacity-30 md:text-2xl">
          0{i + 1}
        </span>
        <div className="grid flex-1 place-items-center">{card.visual}</div>
        <span className="font-display text-4xl font-semibold tracking-tight md:text-6xl">
          {card.label}
        </span>
      </motion.div>
    </div>
  );
}

/**
 * The three steps as cards that stack while you scroll.
 * Adapted from Skiper UI's skiper16 (StickyCard_001): motion instead of framer-motion, no Lenis.
 * License: free to use; attribution to Skiper UI is required with the free version.
 */
export function StepStack() {
  const ref = useRef<HTMLDivElement>(null);
  const { scrollYProgress } = useScroll({
    target: ref,
    offset: ["start start", "end end"],
  });
  return (
    <section ref={ref} className="relative" aria-label="Qanday ishlaydi">
      {CARDS.map((card, i) => (
        <Card
          key={card.label}
          i={i}
          card={card}
          progress={scrollYProgress}
          range={[i / CARDS.length, 1]}
          targetScale={1 - (CARDS.length - 1 - i) * 0.06}
        />
      ))}
    </section>
  );
}
