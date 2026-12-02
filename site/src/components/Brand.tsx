import { motion } from "motion/react";
import { WAVE_BOTTOM, WAVE_TOP, WORDMARK } from "@/lib/brand";

const wave = { type: "spring", stiffness: 260, damping: 17 } as const;

/** The two-wave mark; `play` slides the waves together like the video's opening. */
export function Mark({
  className,
  play = false,
}: {
  className?: string;
  play?: boolean;
}) {
  return (
    <svg
      viewBox="0 0 284.5 226.1"
      className={className}
      fill="currentColor"
      aria-hidden="true"
    >
      <motion.path
        d={WAVE_TOP}
        initial={play ? { x: 60, opacity: 0 } : false}
        animate={{ x: 0, opacity: 1 }}
        transition={{ ...wave, delay: 0.1 }}
      />
      <motion.path
        d={WAVE_BOTTOM}
        initial={play ? { x: -60, opacity: 0 } : false}
        animate={{ x: 0, opacity: 1 }}
        transition={{ ...wave, delay: 0.18 }}
      />
    </svg>
  );
}

/** Mark and wordmark, as in src-tauri/icons/brand/shivir-logo.svg. */
export function Logo({ className }: { className?: string }) {
  return (
    <svg
      viewBox="0 0 948.2 226.1"
      className={className}
      fill="currentColor"
      role="img"
      aria-label="Shivir"
    >
      <path d={WAVE_TOP} />
      <path d={WAVE_BOTTOM} />
      <path d={WORDMARK} />
    </svg>
  );
}
