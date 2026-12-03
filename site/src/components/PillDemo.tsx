import { useEffect, useRef, useState } from "react";
import {
  AnimatePresence,
  motion,
  useAnimationFrame,
  useReducedMotion,
} from "motion/react";
import { Mic } from "lucide-react";

type State = "rest" | "talk" | "busy";

// pill/src/model.rs `Look::target`, in points: [width, height, background, border].
const LOOK = {
  rest: [40, 8, "rgba(0,0,0,0.5)", "rgba(255,255,255,0.5)"],
  ready: [50, 30, "#30302f", "#5b5b59"],
  talk: [73, 30, "#000000", "#30302f"],
  busy: [98, 30, "#000000", "#30302f"],
} as const;

const SENTENCES = [
  "Ertaga soat oʻnda uchrashamiz, hujjatlarni oʻzim olib boraman.",
  "Hurmatli Dilshod aka, hisobotni ilova qildim.",
  "Kechqurun onamga qoʻngʻiroq qilishni unutma.",
];

const spring = { type: "spring", stiffness: 420, damping: 32 } as const;
const bulge = (i: number) => Math.max(0, 1 - (4.5 - i) ** 2 / 48);

function useScale() {
  const query = "(min-width: 768px)";
  const [wide, setWide] = useState(() => matchMedia(query).matches);
  useEffect(() => {
    const m = matchMedia(query);
    const f = () => setWide(m.matches);
    m.addEventListener("change", f);
    return () => m.removeEventListener("change", f);
  }, []);
  return wide ? 3.2 : 2.4;
}

/** Shivir's pill, playable: hold it (or Space) to "speak", let go and the text lands. */
export function PillDemo() {
  const reduce = useReducedMotion();
  const s = useScale();
  const [state, setState] = useState<State>("rest");
  const [hover, setHover] = useState(false);
  const [said, setSaid] = useState(-1);
  const bars = useRef<(HTMLSpanElement | null)[]>([]);
  const timer = useRef(0);
  const talking = useRef(false);

  const look = state === "rest" && hover ? "ready" : state;
  const [w, h, bg, border] = LOOK[look];

  // A ref, not state: pointer-up and blur can both stop in one event.
  const start = () => {
    if (state === "busy" || talking.current) return;
    talking.current = true;
    setState("talk");
  };
  const stop = () => {
    if (!talking.current) return;
    talking.current = false;
    setState("busy");
    timer.current = window.setTimeout(() => {
      setSaid((n) => n + 1);
      setState("rest");
    }, 900);
  };
  useEffect(() => () => clearTimeout(timer.current), []);

  // Simulated voice level through the pill's bulge (pill/src/view.rs); no microphone.
  useAnimationFrame((ms) => {
    const t = ms / 1000;
    bars.current.forEach((el, i) => {
      if (!el) return;
      let pt = 2;
      if (look === "talk") {
        const level = reduce
          ? 0.5
          : Math.min(
              1,
              0.25 +
                Math.abs(
                  Math.sin(2 * Math.PI * 2.6 * t) * 0.65 +
                    Math.sin(2 * Math.PI * 6.1 * t + 1.3) * 0.35,
                ),
            );
        const ripple = reduce
          ? 1
          : 1 + 0.25 * Math.sin(2 * Math.PI * (t - 0.1 * i));
        pt = 2 + 14 * level * bulge(i) * ripple;
      }
      el.style.height = `${Math.min(18, pt) * s}px`;
    });
  });

  const sentence = said >= 0 ? SENTENCES[said % SENTENCES.length] : null;

  return (
    <div className="flex w-full flex-col items-center gap-24 md:gap-28">
      <div className="min-h-44 w-full max-w-3xl rounded-[32px] bg-white p-7 text-left shadow-[0_30px_60px_-30px_rgba(30,30,20,0.25)] md:min-h-56 md:p-10">
        <p
          className="font-display text-2xl font-medium leading-snug tracking-tight text-ink md:text-4xl"
          aria-live="polite"
        >
          {sentence ? (
            sentence.split(" ").map((word, i) => (
              <motion.span
                key={`${said}-${i}`}
                className="inline-block"
                initial={{ opacity: 0, y: 14, filter: "blur(8px)" }}
                animate={{ opacity: 1, y: 0, filter: "blur(0px)" }}
                transition={{
                  duration: 0.5,
                  ease: [0.22, 1, 0.36, 1],
                  delay: i * 0.04,
                }}
              >
                {word}&nbsp;
              </motion.span>
            ))
          ) : (
            <span className="inline-block h-[1.1em] w-[3px] translate-y-1 animate-pulse rounded bg-teal motion-reduce:animate-none" />
          )}
        </p>
      </div>

      <div className="relative flex flex-col items-center">
        <AnimatePresence>
          {state === "rest" && (
            <motion.span
              className="pointer-events-none absolute bottom-full mb-5 rounded-2xl bg-white px-4 py-2.5 text-base font-medium whitespace-nowrap text-ink shadow-[0_12px_30px_-12px_rgba(0,0,0,0.35)] md:text-lg"
              initial={{ opacity: 0, y: 8, scale: 0.9 }}
              animate={{ opacity: 1, y: reduce ? 0 : [0, -5, 0], scale: 1 }}
              exit={{ opacity: 0, y: 6, scale: 0.95 }}
              transition={{
                ...spring,
                y: { duration: 2, repeat: Infinity, ease: "easeInOut" },
              }}
            >
              Bosib turing
              <svg
                className="absolute top-full left-1/2 -translate-x-1/2"
                width="18"
                height="9"
                viewBox="0 0 18 9"
                aria-hidden="true"
              >
                <path d="M0 0h18L9 9z" fill="#fff" />
              </svg>
            </motion.span>
          )}
        </AnimatePresence>

        <motion.button
          type="button"
          aria-label="Bosib turing va gapiring"
          className="relative grid touch-none place-items-center overflow-hidden rounded-full border-solid outline-none select-none focus-visible:ring-4 focus-visible:ring-teal/60"
          style={{ borderWidth: Math.round(s * 0.8) }}
          animate={{
            width: w * s,
            height: h * s,
            backgroundColor: bg,
            borderColor: border,
          }}
          transition={reduce ? { duration: 0 } : spring}
          onPointerEnter={() => setHover(true)}
          onPointerLeave={() => setHover(false)}
          onPointerDown={(e) => {
            e.currentTarget.setPointerCapture(e.pointerId);
            start();
          }}
          onPointerUp={stop}
          onPointerCancel={stop}
          onFocus={() => setHover(true)}
          onBlur={() => {
            setHover(false);
            stop();
          }}
          onKeyDown={(e) => {
            if ((e.key === " " || e.key === "Enter") && !e.repeat) {
              e.preventDefault();
              start();
            }
          }}
          onKeyUp={(e) => {
            if (e.key === " " || e.key === "Enter") {
              e.preventDefault();
              stop();
            }
          }}
        >
          <AnimatePresence initial={false}>
            {look === "ready" && (
              <motion.span
                key="mic"
                className="absolute"
                initial={{ opacity: 0, scale: 0.6 }}
                animate={{ opacity: 1, scale: 1 }}
                exit={{ opacity: 0, scale: 0.6 }}
              >
                <Mic
                  color="#fff"
                  strokeWidth={2.2}
                  style={{ width: 16 * s, height: 16 * s }}
                />
              </motion.span>
            )}
          </AnimatePresence>
          <motion.span
            className="absolute flex items-center"
            style={{ gap: 2 * s }}
            animate={{
              opacity: look === "talk" ? 1 : look === "busy" ? 0.45 : 0,
              x: look === "busy" ? -12 * s : 0,
            }}
            transition={reduce ? { duration: 0 } : spring}
          >
            {Array.from({ length: 10 }, (_, i) => (
              <span
                key={i}
                ref={(el) => {
                  bars.current[i] = el;
                }}
                className="block rounded-full bg-white"
                style={{ width: 2 * s, height: 2 * s }}
              />
            ))}
          </motion.span>
          <AnimatePresence>
            {look === "busy" && (
              <motion.svg
                key="spin"
                viewBox="-12 -12 24 24"
                className="absolute"
                style={{ width: 16 * s, height: 16 * s, right: 7 * s }}
                initial={{ opacity: 0, scale: 0.6 }}
                animate={{ opacity: 1, scale: 1 }}
                exit={{ opacity: 0 }}
              >
                <g className="animate-[spin_1.1s_steps(8)_infinite] motion-reduce:animate-none">
                  {Array.from({ length: 8 }, (_, k) => {
                    const a = (k / 8) * Math.PI * 2;
                    return (
                      <line
                        key={k}
                        x1={Math.sin(a) * 5}
                        y1={-Math.cos(a) * 5}
                        x2={Math.sin(a) * 10}
                        y2={-Math.cos(a) * 10}
                        stroke="#b9b6d6"
                        strokeWidth={2.6}
                        strokeLinecap="round"
                        opacity={0.25 + (0.75 * k) / 7}
                      />
                    );
                  })}
                </g>
              </motion.svg>
            )}
          </AnimatePresence>
        </motion.button>
      </div>
    </div>
  );
}
