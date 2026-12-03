import { useEffect, useState, type ReactNode } from "react";
import { motion, useReducedMotion } from "motion/react";
import { cn } from "@/lib/utils";

const ease = [0.22, 1, 0.36, 1] as const;

const PANELS: { label: string; tone: string; visual: ReactNode }[] = [
  {
    label: "Bosib turing",
    tone: "bg-white text-ink",
    visual: (
      <span className="grid size-24 place-items-center rounded-[24px] border-2 border-black/10 bg-white font-display text-5xl font-semibold shadow-[0_8px_0_rgba(0,0,0,0.1)] md:size-36 md:text-6xl">
        fn
      </span>
    ),
  },
  {
    label: "Gapiring",
    tone: "bg-black text-white",
    visual: (
      <span className="flex h-28 items-center gap-2 md:h-36 md:gap-3">
        {[0.3, 0.6, 0.9, 1, 0.75, 0.5, 0.3].map((v, i) => (
          <motion.span
            key={i}
            className="w-2.5 rounded-full bg-white md:w-3"
            animate={{ height: [16, 110 * v, 16] }}
            transition={{
              duration: 1.1,
              repeat: Infinity,
              delay: i * 0.09,
              ease: "easeInOut",
            }}
          />
        ))}
      </span>
    ),
  },
  {
    label: "Matn tayyor",
    tone: "bg-[#e6f1f3] text-ink",
    visual: (
      <span className="max-w-xs font-display text-2xl leading-tight font-medium tracking-tight md:text-4xl">
        Ertaga soat oʻnda uchrashamiz.
        <span className="ml-1 inline-block h-[0.9em] w-1 translate-y-1 animate-pulse rounded bg-teal motion-reduce:animate-none" />
      </span>
    ),
  },
];

/**
 * The three steps as panels; the one you point at opens and the others fold to a strip.
 * After Skiper UI's skiper52 (HoverExpand_001); free to use, attribution to Skiper UI required.
 */
export function StepsExpand() {
  const reduce = useReducedMotion();
  const [active, setActive] = useState(0);
  const [held, setHeld] = useState(false);

  // Walks through the steps on its own until someone points at one.
  useEffect(() => {
    if (held || reduce) return;
    const id = setInterval(
      () => setActive((a) => (a + 1) % PANELS.length),
      2600,
    );
    return () => clearInterval(id);
  }, [held, reduce]);

  return (
    <section
      aria-label="Qanday ishlaydi"
      className="mx-auto flex h-80 max-w-6xl gap-2 px-4 md:h-[460px] md:gap-4"
      onPointerLeave={() => setHeld(false)}
    >
      {PANELS.map((panel, i) => {
        const open = i === active;
        return (
          <motion.button
            key={panel.label}
            type="button"
            aria-expanded={open}
            className={cn(
              "relative flex min-h-0 min-w-0 flex-col justify-between overflow-hidden rounded-[28px] p-5 text-left outline-none focus-visible:ring-4 focus-visible:ring-teal/60 md:rounded-[40px] md:p-8",
              panel.tone,
            )}
            animate={{ flexGrow: open ? 4 : 1 }}
            style={{ flexBasis: 0 }}
            transition={reduce ? { duration: 0 } : { duration: 0.55, ease }}
            onPointerEnter={() => {
              setHeld(true);
              setActive(i);
            }}
            onFocus={() => {
              setHeld(true);
              setActive(i);
            }}
            onClick={() => setActive(i)}
          >
            <span className="font-display text-lg font-semibold opacity-30">
              0{i + 1}
            </span>
            <motion.span
              className="grid flex-1 place-items-center"
              animate={{ opacity: open ? 1 : 0, scale: open ? 1 : 0.9 }}
              transition={{ duration: 0.35, ease }}
            >
              {panel.visual}
            </motion.span>
            <span
              className={cn(
                "font-display text-2xl leading-tight font-semibold tracking-tight md:text-4xl",
                !open && "max-md:hidden",
              )}
            >
              {panel.label}
            </span>
          </motion.button>
        );
      })}
    </section>
  );
}
