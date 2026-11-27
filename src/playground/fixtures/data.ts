import type { HistoryEntry, ModelInfo } from "@/bindings";

const now = Math.floor(Date.now() / 1000);
const today = (h: number, m: number) => {
  const d = new Date();
  d.setHours(h, m, 0, 0);
  return Math.floor(d.getTime() / 1000);
};
const ago = (days: number, h: number, m: number) => today(h, m) - days * 86400;

const entry = (
  id: number,
  timestamp: number,
  text: string,
  extra: Partial<HistoryEntry> = {},
): HistoryEntry => ({
  id,
  file_name: `shivir-${id}.wav`,
  timestamp,
  saved: false,
  title: "",
  transcription_text: text,
  post_processed_text: null,
  post_process_prompt: null,
  post_process_requested: false,
  source_name: null,
  language: "uz",
  language_source: null,
  ...extra,
});

export const HISTORY: HistoryEntry[] = [
  entry(
    12,
    now - 2 * 60,
    "Ertaga soat oʻnda uchrashamiz, hujjatlarni oʻzim olib boraman.",
  ),
  entry(
    11,
    now - 26 * 60,
    "Hurmatli Dilshod aka, hisobotni ilova qildim. Savollar boʻlsa, bemalol yozing.",
    { saved: true },
  ),
  entry(
    10,
    now - 71 * 60,
    "Yangi versiyada lugʻat oʻzi toʻldiriladi, raqamlar esa 25 kabi yoziladi. Keyingi qadam: Android ilovasi va telefonni kompyuterga mikrofon qilib ulash, buni dushanba kuni Samarqand jamoasi bilan muhokama qilamiz.",
  ),
  entry(
    9,
    now - 118 * 60,
    "Maʼlumotlar bazasini kechqurun yangilaymiz, ungacha oʻzgarish kiritmang.",
  ),
  entry(8, now - 160 * 60, "Bugungi uchrashuv 15 daqiqaga kechikadi, uzr."),
  entry(
    7,
    now - 190 * 60,
    "Xayrli tong, bugun ishxonaga biroz kechroq boraman.",
  ),
  entry(6, ago(1, 18, 40), "Onajon, yoʻldaman, yarim soatda yetib boraman."),
  entry(
    5,
    ago(1, 16, 22),
    "Taʼlim dasturining ikkinchi bosqichi yanvar oyida boshlanadi.",
  ),
  entry(
    4,
    ago(1, 9, 3),
    "Sanʼat markazi bilan shartnoma imzolandi, nusxasini ertaga yuboraman.",
  ),
  entry(
    3,
    ago(3, 12, 10),
    "Prezentatsiyani juma kuni tushdan keyin koʻrib chiqamiz.",
  ),
];

const model = (o: Partial<ModelInfo>): ModelInfo =>
  ({
    description: "",
    filename: "",
    source: { type: "http", url: "" },
    size_mb: 830,
    is_downloaded: false,
    is_downloading: false,
    partial_size: 0,
    accuracy_score: 0.8,
    speed_score: 0.6,
    supports_translation: false,
    is_recommended: false,
    supported_languages: ["uz"],
    supports_language_selection: false,
    is_custom: false,
    supports_streaming: false,
    supports_language_detection: false,
    ...o,
  }) as ModelInfo;

export const MODELS: ModelInfo[] = [
  model({
    id: "navai-whisper-medium-uzbek",
    name: "NavAI Medium",
    is_downloaded: true,
    is_recommended: true,
    accuracy_score: 0.86,
  }),
  model({
    id: "kotib-uzbek-stt-v1",
    name: "Kotib v1",
    is_downloaded: true,
    accuracy_score: 0.84,
  }),
  model({ id: "zehnova-uzbek-stt", name: "Zehnova", accuracy_score: 0.84 }),
  model({
    id: "rubaistt-v2-medium",
    name: "rubaiSTT v2",
    accuracy_score: 0.82,
  }),
];
