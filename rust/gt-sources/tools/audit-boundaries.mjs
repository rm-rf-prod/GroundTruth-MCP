// Boundary probes for the patterns that read text around the line (a character window, a few lines
// back, the head of the file). For every authored block of such a pattern, filler is inserted between
// two of its lines, the original is scanned for the filler size at which its answer flips, and the files
// just around each flip go into the corpus. A port with a window one unit off disagrees on one of them.
const LOOKS_AROUND = /charOffset|\blines\b|lineIndex|slice\(\s*0/;
const EMOJI = "\u{1F600}";
const SCAN = { chars: 3100, lines: 12 };

// Filler adding d UTF-16 units (kinds ascii, mixed: an emoji is two units) or d lines (kind lines).
function filler(kind, d) {
  if (kind === "lines") return Array(d).fill("x");
  if (d === 0) return [];
  const n = d - 1;
  return [kind === "ascii" ? "a".repeat(n) : EMOJI.repeat(n >> 1) + "a".repeat(n & 1)];
}

function insertAt(lines, at, gap, kind, d) {
  const add = filler(kind, d);
  const out = [...lines.slice(0, gap + 1), ...add, ...lines.slice(gap + 1)];
  return { lines: out, at: gap < at ? at + add.length : at };
}

function fires(p, lines, at, path) {
  const content = lines.join("\n");
  let off = 0;
  for (let i = 0; i < at; i++) off += lines[i].length + 1;
  return p.test(lines[at], content, off, lines, at, path ?? undefined) !== null;
}

// The sizes at which the answer differs from the one for one unit less.
function flipPoints(p, lines, at, gap, kind, path) {
  const flips = [];
  let last = fires(p, lines, at, path);
  for (let d = 1; d <= SCAN[kind === "lines" ? "lines" : "chars"]; d++) {
    const r = insertAt(lines, at, gap, kind, d);
    const now = fires(p, r.lines, r.at, path);
    if (now !== last) flips.push(d);
    last = now;
  }
  return flips;
}

const near = (flips, max) => [...new Set(flips.flatMap((f) => [-2, -1, 0, 1, 2].map((x) => f + x)))].filter((d) => d >= 0 && d <= max);

// blocks: [{lines, at, path}] of one pattern. Returns the probe files and how many flips were found.
export function boundaryFiles(p, blocks) {
  const files = [];
  const found = [];
  if (!LOOKS_AROUND.test(p.test.toString())) return { files, found, windowed: false };
  for (const { lines, at, path } of blocks) {
    for (let gap = -1; gap < lines.length; gap++) {
      for (const [kind, sizes] of [["ascii", ["ascii", "mixed", "crlf"]], ["lines", ["lines"]]]) {
        const flips = flipPoints(p, lines, at, gap, kind, path);
        if (!flips.length) continue;
        found.push({ kind, gap, flips });
        for (const d of near(flips, SCAN[kind === "lines" ? "lines" : "chars"])) {
          for (const variant of sizes) {
            const r = insertAt(lines, at, gap, variant === "crlf" ? "ascii" : variant, d);
            files.push({ path, content: r.lines.join(variant === "crlf" ? "\r\n" : "\n") });
          }
        }
      }
    }
  }
  return { files, found, windowed: true };
}
