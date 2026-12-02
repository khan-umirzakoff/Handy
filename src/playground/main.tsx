/**
 * Design playground: the real app in a plain browser, with Tauri's IPC mocked.
 * `bun run dev`, then open http://localhost:1420/playground.html (dev only; not in the build).
 * Query: ?theme=dark|light, ?empty (no history), ?onboarding (first run).
 */
import { emit } from "@tauri-apps/api/event";
import { mockIPC, mockWindows } from "@tauri-apps/api/mocks";
import settings from "./fixtures/settings.json";
import { HISTORY, MODELS } from "./fixtures/data";

const q = new URLSearchParams(location.search);
const theme = q.get("theme");
if (theme === "dark" || theme === "light") {
  document.documentElement.dataset.theme = theme;
}

const S = {
  ...settings,
  onboarding_completed: !q.has("onboarding"),
  theme: theme ?? "system",
};

// The OS plugin reads these synchronously.
Object.assign(window, {
  __TAURI_OS_PLUGIN_INTERNALS__: {
    platform: "macos",
    family: "unix",
    os_type: "macos",
    version: "27.2",
    arch: "aarch64",
    exe_extension: "",
    eol: "\n",
  },
});

mockWindows("main");

const history = q.has("empty") ? [] : HISTORY;
const wait = (ms: number) => new Promise((r) => setTimeout(r, ms));

// The events the backend sends while it transcribes an entry again.
const retry = async (id: number) => {
  const job = (status: object) =>
    emit("transcription-job", { entry_id: id, status });
  await job({ state: "queued" });
  await wait(300);
  await job({ state: "running", percent: 0 });
  await wait(1000);
  await job({ state: "running", percent: 60 });
  await wait(1000);
  const entry = history.find((e) => e.id === id);
  if (entry) await emit("history-update-payload", { action: "updated", entry });
  await job({ state: "finished" });
};

mockIPC(
  (cmd, args) => {
    const a = (args ?? {}) as Record<string, unknown>;
    switch (cmd) {
      case "retry_history_entry_transcription":
        void retry(a.id as number);
        return null;
      case "plugin:macos-permissions|check_accessibility_permission":
      case "plugin:macos-permissions|check_microphone_permission":
        return true;
      case "plugin:app|version":
        return "0.5.0";
      case "get_app_settings":
        return S;
      case "get_default_settings":
        return S;
      case "get_history_entries": {
        const limit = (a.limit as number) ?? 30;
        return { entries: history.slice(0, limit), has_more: false };
      }
      case "get_available_models":
        return MODELS;
      case "get_current_model":
        return S.selected_model;
      case "has_any_models_available":
      case "has_any_models_or_downloads":
        return true;
      case "get_retired_models":
      case "get_active_notices":
      case "get_transcription_jobs":
        return [];
      case "get_available_microphones":
        return [
          { index: "default", name: "MacBook Pro mikrofoni", is_default: true },
        ];
      case "get_available_output_devices":
        return [
          {
            index: "default",
            name: "MacBook Pro karnaylari",
            is_default: true,
          },
        ];
      case "get_app_dir_path":
      case "get_log_dir_path":
        return "~/Library/Application Support/uz.shivir.desktop";
      default:
        if (
          cmd.startsWith("change_") ||
          cmd.startsWith("set_") ||
          cmd.startsWith("update_")
        ) {
          return null;
        }
        console.warn("[playground] unhandled command", cmd, a);
        return null;
    }
  },
  { shouldMockEvents: true },
);

await import("../main");
