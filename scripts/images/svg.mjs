// SVG string helpers and the shared document frame (rounded card, dot grid, aura).
import { C, SANS, MONO } from "./theme.mjs";

export { textWidth } from "./metrics.mjs";

export const esc = (s) =>
  String(s).replace(/[&<>"]/g, (c) => ({ "&": "&amp;", "<": "&lt;", ">": "&gt;", '"': "&quot;" })[c]);

const attrs = (o) =>
  Object.entries(o)
    .filter(([, v]) => v !== undefined && v !== null && v !== false)
    .map(([k, v]) => `${k}="${esc(v)}"`)
    .join(" ");

/** One <text>. `content` may be spans: [[str, {fill, weight, size, mono}], ...]. */
export function text(x, y, content, o = {}) {
  const { size = 16, weight = 400, fill = C.text, anchor = "start", mono = false, ls, opacity, cls } = o;
  const body = Array.isArray(content)
    ? content
        .map(([s, so = {}]) => `<tspan ${attrs({ fill: so.fill, "font-weight": so.weight, "font-size": so.size, class: so.mono ? "m" : undefined })}>${esc(s)}</tspan>`)
        .join("")
    : esc(content);
  return `<text ${attrs({
    x, y, "font-size": size, "font-weight": weight === 400 ? undefined : weight, fill,
    "text-anchor": anchor === "start" ? undefined : anchor, "letter-spacing": ls, opacity,
    class: cls ?? (mono ? "m" : undefined),
  })}>${body}</text>`;
}

export function rect(x, y, w, h, o = {}) {
  const { r = 12, fill = C.card, stroke = C.line, sw = 1, opacity, filter } = o;
  // Half-pixel offset keeps 1px strokes crisp on integer coordinates.
  const off = stroke && sw % 2 === 1 ? 0.5 : 0;
  return `<rect ${attrs({ x: x + off, y: y + off, width: w - 2 * off, height: h - 2 * off, rx: r, fill, stroke: stroke || undefined, "stroke-width": stroke ? sw : undefined, opacity, filter })}/>`;
}

export const line = (x1, y1, x2, y2, stroke = C.line2, sw = 1, extra = {}) =>
  `<line ${attrs({ x1, y1, x2, y2, stroke, "stroke-width": sw, ...extra })}/>`;

export const circle = (cx, cy, r, o = {}) => `<circle ${attrs({ cx, cy, r, ...o })}/>`;

/** Horizontal bar, square at the baseline, rounded data end. */
export function hbar(x, y, w, h, fill, r = 4) {
  if (w <= 0) return "";
  const rr = Math.min(r, w / 2, h / 2);
  return `<path d="M${x},${y}H${x + w - rr}Q${x + w},${y} ${x + w},${y + rr}V${y + h - rr}Q${x + w},${y + h} ${x + w - rr},${y + h}H${x}Z" fill="${fill}"/>`;
}

/** Soft glow, used once per image at most, on the element that carries the meaning. */
export const glowFilter = (id, blur = 8, opacity = 0.55) =>
  `<filter id="${id}" x="-100%" y="-100%" width="300%" height="300%">
<feGaussianBlur in="SourceGraphic" stdDeviation="${blur}" result="b"/>
<feComponentTransfer in="b" result="g"><feFuncA type="linear" slope="${opacity}"/></feComponentTransfer>
<feMerge><feMergeNode in="g"/><feMergeNode in="SourceGraphic"/></feMerge>
</filter>`;

const FRAME_R = 20;

/** Full SVG document: accessible name and description, font classes, frame, dot grid and a top wash (linear, so the PNG stays small). */
export function svgDoc({ w, h, id, title, desc, defs = "", body }) {
  return `<svg xmlns="http://www.w3.org/2000/svg" width="${w}" height="${h}" viewBox="0 0 ${w} ${h}" role="img" aria-labelledby="${id}-title ${id}-desc">
<title id="${id}-title">${esc(title)}</title>
<desc id="${id}-desc">${esc(desc)}</desc>
<defs>
<style>
text { font-family: ${SANS}; }
.m { font-family: ${MONO}; }
.t { font-variant-numeric: tabular-nums; }
</style>
<linearGradient id="bgfill" x1="0" y1="0" x2="0" y2="1"><stop offset="0" stop-color="${C.bg1}"/><stop offset="1" stop-color="${C.bg0}"/></linearGradient>
<linearGradient id="aura" x1="0" y1="0" x2="0" y2="1"><stop offset="0" stop-color="${C.teal}" stop-opacity="0.11"/><stop offset="0.35" stop-color="${C.teal}" stop-opacity="0.035"/><stop offset="0.7" stop-color="${C.teal}" stop-opacity="0"/></linearGradient>
<pattern id="dots" width="24" height="24" patternUnits="userSpaceOnUse"><circle cx="1" cy="1" r="1" fill="#ffffff" fill-opacity="0.055"/></pattern>
<linearGradient id="panelfill" x1="0" y1="0" x2="0" y2="1"><stop offset="0" stop-color="${C.card2}"/><stop offset="1" stop-color="${C.card}"/></linearGradient>
<linearGradient id="markfill" x1="0" y1="0" x2="1" y2="1"><stop offset="0" stop-color="#1b2d28"/><stop offset="1" stop-color="${C.card}"/></linearGradient>
<filter id="lift" x="-5%" y="-5%" width="110%" height="120%"><feDropShadow dx="0" dy="8" stdDeviation="10" flood-color="#000000" flood-opacity="0.38"/></filter>
<clipPath id="frame"><rect width="${w}" height="${h}" rx="${FRAME_R}"/></clipPath>
${defs}
</defs>
<g clip-path="url(#frame)">
<rect width="${w}" height="${h}" fill="url(#bgfill)"/>
<rect width="${w}" height="${h}" fill="url(#dots)"/>
<rect width="${w}" height="${h}" fill="url(#aura)"/>
${body}
</g>
<rect x="0.5" y="0.5" width="${w - 1}" height="${h - 1}" rx="${FRAME_R - 0.5}" fill="none" stroke="${C.line3}"/>
</svg>
`;
}
