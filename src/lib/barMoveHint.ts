import { commands } from "@/bindings";

/** The bar runs this hint itself (ux-spec §3): dim, spotlight the pill, say "drag me".
 *  Rust routes it to the native pill or the webview overlay, whichever is drawing. */
export const showBarMoveHint = () => commands.showBarMoveHint().catch(() => {});
