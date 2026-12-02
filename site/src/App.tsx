import { useRef, useState, type ReactNode } from "react";
import {
  AnimatePresence,
  motion,
  useMotionTemplate,
  useMotionValueEvent,
  useReducedMotion,
  useScroll,
  useTransform,
} from "motion/react";
import { buttonVariants, Tabs } from "@heroui/react";
import {
  AppWindow,
  Download,
  FolderDown,
  Gift,
  Languages,
  ShieldCheck,
  WifiOff,
} from "lucide-react";
import { Link001 } from "@/components/ui/skiper-ui/skiper40";
import { ProgressiveBlur } from "@/components/ui/skiper-ui/skiper41";
import { StepStack } from "@/components/StepStack";
import { Logo, Mark } from "@/components/Brand";
import { PillDemo } from "@/components/PillDemo";
import { cn } from "@/lib/utils";

const REPO = "https://github.com/khan-umirzakoff/shivir";
const DOWNLOAD = `${REPO}/releases/latest/download/Shivir-macOS-arm64.zip`;
const BASE = import.meta.env.BASE_URL;
const soft = { type: "spring", stiffness: 170, damping: 26 } as const;

/** Rises into place the first time it scrolls into view. */
function Reveal({
  children,
  className,
  delay = 0,
}: {
  children: ReactNode;
  className?: string;
  delay?: number;
}) {
  return (
    <motion.div
      className={className}
      initial={{ opacity: 0, y: 40 }}
      whileInView={{ opacity: 1, y: 0 }}
      viewport={{ once: true, amount: 0.3 }}
      transition={{ ...soft, delay }}
    >
      {children}
    </motion.div>
  );
}

function DownloadButton({ className }: { className?: string }) {
  return (
    <a
      href={DOWNLOAD}
      className={cn(
        buttonVariants({ size: "lg" }),
        "h-14 gap-3 rounded-full px-8 text-lg",
        className,
      )}
    >
      <Download className="size-5" />
      macOS uchun yuklab olish
    </a>
  );
}

/** A slim bar with the download button once the hero has scrolled away. */
function StickyBar() {
  const { scrollY } = useScroll();
  const [shown, setShown] = useState(false);
  // After the black hero has left the screen: the blur over it reads as a grey smear.
  useMotionValueEvent(scrollY, "change", (y) =>
    setShown(y > (document.querySelector("header")?.offsetHeight ?? 640)),
  );
  return (
    <AnimatePresence>
      {shown && (
        <motion.div
          className="fixed inset-x-0 top-0 z-50"
          initial={{ y: -80, opacity: 0 }}
          animate={{ y: 0, opacity: 1 }}
          exit={{ y: -80, opacity: 0 }}
          transition={soft}
        >
          <ProgressiveBlur
            position="top"
            backgroundColor="#f4f3f0"
            height="112px"
            blurAmount="8px"
          />
          <div className="relative mx-auto flex max-w-6xl items-center justify-between px-6 py-4">
            <Logo className="h-6 text-ink" />
            <a
              href={DOWNLOAD}
              className={cn(
                buttonVariants({ size: "sm" }),
                "h-10 gap-2 rounded-full bg-ink px-5 text-white hover:bg-ink/85",
              )}
            >
              <Download className="size-4" />
              Yuklab olish
            </a>
          </div>
        </motion.div>
      )}
    </AnimatePresence>
  );
}

function Hero() {
  return (
    <header className="relative overflow-hidden bg-black pb-40 text-white md:pb-56">
      <nav className="mx-auto flex max-w-6xl items-center justify-between px-6 py-6">
        <Logo className="h-7 text-white" />
        <Link001
          href={REPO}
          className="text-base text-white/80 hover:text-white"
        >
          GitHub
        </Link001>
      </nav>
      <div className="mx-auto flex max-w-4xl flex-col items-center px-6 pt-14 text-center md:pt-24">
        <Mark play className="h-20 text-white md:h-28" />
        <motion.h1
          className="mt-10 font-display text-5xl font-semibold tracking-tight text-balance md:text-8xl"
          initial={{ opacity: 0, y: 30, filter: "blur(10px)" }}
          animate={{ opacity: 1, y: 0, filter: "blur(0px)" }}
          transition={{ ...soft, delay: 0.35 }}
        >
          Gapiring. <span className="text-white/45">Shivir yozadi.</span>
        </motion.h1>
        <motion.div
          className="mt-10 flex flex-col items-center gap-4"
          initial={{ opacity: 0, y: 20 }}
          animate={{ opacity: 1, y: 0 }}
          transition={{ ...soft, delay: 0.55 }}
        >
          <DownloadButton className="bg-white text-black hover:bg-white/90" />
          <span className="text-sm text-white/50">Bepul · Apple Silicon</span>
        </motion.div>
      </div>
    </header>
  );
}

function Playground() {
  return (
    <section className="relative z-10 mx-auto -mt-28 max-w-5xl px-4 md:-mt-40">
      <Reveal className="rounded-[40px] bg-canvas px-5 py-12 shadow-[0_40px_80px_-40px_rgba(0,0,0,0.5)] md:px-12 md:py-16">
        <PillDemo />
      </Reveal>
    </section>
  );
}

function Film() {
  const reduce = useReducedMotion();
  const ref = useRef<HTMLDivElement>(null);
  const { scrollYProgress } = useScroll({
    target: ref,
    offset: ["start end", "center center"],
  });
  const scale = useTransform(scrollYProgress, [0, 1], [0.86, 1]);
  return (
    <section className="mx-auto max-w-6xl px-4 py-24 md:py-36">
      <motion.div
        ref={ref}
        style={reduce ? undefined : { scale }}
        className="overflow-hidden rounded-[32px] bg-black shadow-[0_50px_100px_-40px_rgba(0,0,0,0.45)] md:rounded-[48px]"
      >
        <video
          className="block aspect-video w-full"
          src={`${BASE}shivir-demo.mp4`}
          poster={`${BASE}poster.jpg`}
          autoPlay={!reduce}
          controls={!!reduce}
          muted
          loop
          playsInline
          aria-label="Shivir qanday ishlashi"
        />
      </motion.div>
    </section>
  );
}

function Hub() {
  const [theme, setTheme] = useState<"dark" | "light">("dark");
  return (
    <section className="mx-auto max-w-6xl px-4 py-24 md:py-36">
      <Reveal className="flex flex-col items-center gap-10">
        <h2 className="text-center font-display text-4xl font-semibold tracking-tight text-balance md:text-6xl">
          Hamma yozuvlar bir joyda
        </h2>
        <Tabs
          selectedKey={theme}
          onSelectionChange={(k) => setTheme(k as "dark" | "light")}
        >
          <Tabs.ListContainer>
            <Tabs.List aria-label="Mavzu">
              <Tabs.Tab id="dark">
                Toʻq
                <Tabs.Indicator />
              </Tabs.Tab>
              <Tabs.Tab id="light">
                Yorugʻ
                <Tabs.Indicator />
              </Tabs.Tab>
            </Tabs.List>
          </Tabs.ListContainer>
        </Tabs>
        <div className="relative aspect-[2160/1100] w-full overflow-hidden rounded-[24px] shadow-[0_50px_100px_-40px_rgba(0,0,0,0.45)] ring-1 ring-black/5 md:rounded-[36px]">
          <AnimatePresence initial={false}>
            <motion.img
              key={theme}
              src={`${BASE}hub-${theme}.png`}
              alt="Shivir oynasi: bugungi yozuvlar"
              className="absolute inset-0 size-full"
              initial={{ opacity: 0, scale: 1.02 }}
              animate={{ opacity: 1, scale: 1 }}
              exit={{ opacity: 0 }}
              transition={{ duration: 0.45, ease: [0.22, 1, 0.36, 1] }}
            />
          </AnimatePresence>
        </div>
      </Reveal>
    </section>
  );
}

const FACTS = [
  { icon: WifiOff, label: "Internetsiz" },
  { icon: Languages, label: "Oʻzbekcha" },
  { icon: AppWindow, label: "Har qanday ilovada" },
  { icon: Gift, label: "Bepul" },
];

function Facts() {
  return (
    <section className="mx-auto grid max-w-6xl grid-cols-2 gap-4 px-4 md:grid-cols-4 md:gap-6">
      {FACTS.map(({ icon: Icon, label }, i) => (
        <Reveal
          key={label}
          delay={i * 0.06}
          className="flex flex-col items-start gap-8 rounded-[28px] bg-white p-6 md:p-8"
        >
          <span className="grid size-14 place-items-center rounded-2xl bg-canvas">
            <Icon className="size-7 text-teal" strokeWidth={1.8} />
          </span>
          <span className="font-display text-xl font-semibold tracking-tight md:text-2xl">
            {label}
          </span>
        </Reveal>
      ))}
    </section>
  );
}

const INSTALL = [
  { icon: Download, label: "Yuklab oling" },
  { icon: FolderDown, label: "Dasturlar papkasiga torting" },
  { icon: ShieldCheck, label: "Sozlamalar → Maxfiylik → “Baribir ochish”" },
];

function Install() {
  return (
    <section className="mx-auto max-w-6xl px-4 py-24 md:py-36">
      <Reveal className="rounded-[40px] bg-black px-6 py-14 text-white md:px-14 md:py-20">
        <h2 className="font-display text-4xl font-semibold tracking-tight md:text-6xl">
          Birinchi ochish
        </h2>
        <ol className="mt-12 grid gap-4 md:grid-cols-3 md:gap-6">
          {INSTALL.map(({ icon: Icon, label }, i) => (
            <li
              key={label}
              className="flex flex-col gap-10 rounded-[28px] bg-white/[0.07] p-6 md:p-8"
            >
              <span className="flex items-center justify-between">
                <Icon className="size-8 text-white" strokeWidth={1.6} />
                <span className="font-display text-5xl font-semibold text-white/20">
                  {i + 1}
                </span>
              </span>
              <span className="text-lg leading-snug font-medium text-white/90 md:text-xl">
                {label}
              </span>
            </li>
          ))}
        </ol>
        <div className="mt-12 flex justify-center">
          <DownloadButton className="bg-white text-black hover:bg-white/90" />
        </div>
      </Reveal>
    </section>
  );
}

/** The logo, tipped back in 3D, standing up as the page ends. After Skiper UI's skiper28. */
function BigLogo() {
  const ref = useRef<HTMLDivElement>(null);
  const reduce = useReducedMotion();
  const { scrollYProgress } = useScroll({
    target: ref,
    offset: ["start end", "end end"],
  });
  const tilt = useTransform(scrollYProgress, [0, 1], [60, 0]);
  const lift = useTransform(scrollYProgress, [0, 1], [140, 0]);
  const transform = useMotionTemplate`rotateX(${tilt}deg) translateY(${lift}px)`;
  return (
    <div
      ref={ref}
      aria-hidden="true"
      className="mx-auto max-w-6xl overflow-hidden px-6 pt-16"
      style={{ perspective: "900px" }}
    >
      <motion.div
        style={reduce ? undefined : { transform, transformOrigin: "50% 100%" }}
      >
        <Logo className="w-full text-ink" />
      </motion.div>
    </div>
  );
}

function Footer() {
  return (
    <footer className="pb-12">
      <BigLogo />
      <div className="mx-auto mt-12 flex max-w-6xl flex-wrap items-center justify-center gap-x-8 gap-y-3 px-6 text-sm text-ink-2 md:justify-between">
        <div className="flex flex-wrap items-center justify-center gap-x-8 gap-y-3">
          <Link001 href={REPO}>GitHub</Link001>
          <Link001 href="https://github.com/cjpais/Handy">
            Handy asosida · MIT
          </Link001>
        </div>
        <Link001 href="https://skiper-ui.com" className="text-xs text-ink-2/70">
          UI: Skiper UI
        </Link001>
      </div>
    </footer>
  );
}

export function App() {
  return (
    <>
      <StickyBar />
      <Hero />
      <main>
        <Playground />
        <Film />
        <StepStack />
        <Hub />
        <Facts />
        <Install />
      </main>
      <Footer />
    </>
  );
}
