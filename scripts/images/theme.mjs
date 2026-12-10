// Design tokens shared by every image. Text colors keep at least 4.5:1 on every card surface;
// the severity ramp keeps at least 3:1 against the card for its dimmest step.

export const C = {
  bg0: "#070b0a",
  bg1: "#0d1513",
  card: "#101816",
  card2: "#16211e",
  line: "#1e2b27",
  line2: "#2b3b36",
  line3: "#3d514a",
  text: "#f3f7f5",
  text2: "#b0bdb8",
  muted: "#8a9892",
  teal: "#00d9ae",
  tealSoft: "#7ef0d6",
  tealDeep: "#0c4a3f",
  bar: "#00b894",
  barMuted: "#62716b",
};

// Ordinal severity: brighter means more severe, so the order survives any color vision.
export const SEV = {
  critical: "#d6fff5",
  high: "#00e0b4",
  medium: "#00a884",
  low: "#3d7a6c",
};

// Inter / SF / Segoe on most viewers; Ubuntu Sans and Ubuntu Sans Mono on the render host.
export const SANS = "Inter, -apple-system, BlinkMacSystemFont, 'Segoe UI', 'Ubuntu Sans', 'Helvetica Neue', Ubuntu, Arial, sans-serif";
export const MONO = "'JetBrains Mono', 'SF Mono', SFMono-Regular, Menlo, Consolas, 'Ubuntu Sans Mono', 'Ubuntu Mono', 'DejaVu Sans Mono', monospace";

export const W = 1280;
export const M = 64;
