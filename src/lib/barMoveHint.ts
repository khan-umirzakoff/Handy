import { emitTo } from "@tauri-apps/api/event";

/** The bar runs this hint itself (ux-spec §3): dim, spotlight the pill, say "drag me". */
export const showBarMoveHint = () =>
  emitTo("recording_overlay", "overlay-move-hint").catch(() => {});
