import React, { useEffect, useState } from "react";
import { useTranslation } from "react-i18next";
import { motion, useReducedMotion } from "motion/react";
import { Card, Chip, Kbd } from "@heroui/react";
import { keycapLabel, keycapLabels, type OSType } from "@/lib/utils/keyboard";

const STEPS = ["hold", "speak", "release"] as const;
const BARS = [0.35, 0.7, 1, 0.55, 0.85, 0.4, 0.65];
const STEP_MS = 1600;

/**
 * Show, don't tell: the dictation loop acted out on a loop. The key goes down, the pill listens,
 * the words land. Three one-word captions name the steps; there is no paragraph to read.
 */
export const DictationDemo: React.FC<{ binding: string; osType: OSType }> = ({
  binding,
  osType,
}) => {
  const { t } = useTranslation();
  const reduce = useReducedMotion();
  const [step, setStep] = useState(0);

  // Loops only while the window is visible; with Reduce Motion it rests on the finished frame.
  useEffect(() => {
    if (reduce) return;
    let id = 0;
    const start = () => {
      window.clearInterval(id);
      if (!document.hidden) {
        id = window.setInterval(() => setStep((s) => (s + 1) % 3), STEP_MS);
      }
    };
    start();
    document.addEventListener("visibilitychange", start);
    return () => {
      window.clearInterval(id);
      document.removeEventListener("visibilitychange", start);
    };
  }, [reduce]);
  const shown = reduce ? 2 : step;

  const line = t("home.demoLine");
  const words = line.split(" ");

  return (
    <Card
      render={(props) => <section {...props} />}
      aria-label={t("home.howItWorks")}
      className="w-full gap-7 bg-[linear-gradient(160deg,var(--accent-soft),var(--surface)_70%)] p-8"
    >
      <div className="flex flex-wrap items-center justify-center gap-6">
        <span
          role="img"
          aria-label={keycapLabel(binding, osType)}
          className="flex gap-1.5"
        >
          {keycapLabels(binding, osType).map((key, i) => (
            <Kbd
              key={i}
              aria-hidden="true"
              className={`h-11 min-w-11 justify-center px-3 text-base font-semibold transition-[transform,background-color,color,box-shadow] duration-100 ${
                shown === 0
                  ? "translate-y-[3px] bg-accent text-accent-foreground"
                  : "bg-surface text-foreground shadow-[0_3px_0_0_var(--border-tertiary)]"
              }`}
            >
              {key}
            </Kbd>
          ))}
        </span>

        <div className="flex h-11 w-[132px] items-center justify-center gap-[5px] rounded-full bg-[#141617] px-5 shadow-pop">
          {BARS.map((h, i) => (
            <motion.span
              key={i}
              className="block w-[4px] rounded-full bg-[#8fd0dd]"
              style={{ height: 26 }}
              animate={
                step === 1 && !reduce
                  ? { scaleY: [h * 0.5, h, h * 0.6, h * 0.95, h * 0.5] }
                  : { scaleY: 0.22 }
              }
              transition={
                step === 1 && !reduce
                  ? { duration: 0.9, repeat: Infinity, delay: i * 0.06 }
                  : { duration: 0.25 }
              }
            />
          ))}
        </div>

        <div className="flex h-11 min-w-[220px] items-center rounded-field bg-field px-4 text-sm text-field-foreground shadow-field">
          <span className="truncate">
            {words.map((w, i) => (
              <motion.span
                key={i}
                initial={false}
                animate={{
                  opacity: shown === 2 ? 1 : 0,
                  filter: shown === 2 ? "blur(0px)" : "blur(2px)",
                }}
                transition={{ duration: 0.3, delay: step === 2 ? i * 0.07 : 0 }}
              >
                {w}{" "}
              </motion.span>
            ))}
          </span>
          <span
            aria-hidden="true"
            className="ms-0.5 h-5 w-[2px] motion-safe:animate-pulse rounded-full bg-accent"
          />
        </div>
      </div>

      <ol className="flex items-center justify-center gap-2">
        {STEPS.map((s, i) => (
          <li key={s}>
            <Chip
              size="lg"
              color={reduce || i === step ? "accent" : "default"}
              variant={reduce || i === step ? "soft" : "tertiary"}
              className={`transition-colors duration-300 ${reduce || i === step ? "" : "text-muted"}`}
            >
              {t(`home.steps.${s}`)}
            </Chip>
          </li>
        ))}
      </ol>
    </Card>
  );
};
