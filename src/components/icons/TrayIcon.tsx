import { MARK_H, MARK_W, placeMark } from "./ShivirMark";

/** The tray icon in currentColor, like a macOS template image. Same geometry as
 * scripts/brand-icons.py, which draws src-tauri/resources/tray_*.png. */
type TrayIconState = "idle" | "recording" | "transcribing";

const circle = (r: number) =>
  `M${32 - r} 32a${r} ${r} 0 1 0 ${2 * r} 0a${r} ${r} 0 1 0 ${-2 * r} 0Z`;
/** The mark `width` wide, centred in the 64 box. */
const mark = (width: number) => {
  const s = width / MARK_W;
  return placeMark(s, 32 - width / 2, 32 - (MARK_H * s) / 2);
};

const PATHS: Record<TrayIconState, string> = {
  idle: mark(50),
  // A disc with the mark knocked out; a ring around it while transcribing.
  recording: circle(28) + mark(34),
  transcribing: circle(28) + circle(23.5) + mark(34),
};

const TrayIcon = ({
  state,
  size,
}: {
  state: TrayIconState;
  size: number | string;
}) => (
  <svg
    width={size}
    height={size}
    viewBox="0 0 64 64"
    className="fill-current"
    xmlns="http://www.w3.org/2000/svg"
  >
    <path fillRule="evenodd" d={PATHS[state]} />
  </svg>
);

export default TrayIcon;
