// Fold probes: every authored block with each of s, i and k (both cases) replaced by U+017F, U+0131
// and U+212A, alone and together. V8 without the u flag matches none of them against ASCII letters;
// regress, under gt_core::rx, folds them in /i regexes (BREAKS.md). The Rust test pins exactly that gap.
const MAPS = [
  [[/[sS]/g, "\u017f"]],
  [[/[iI]/g, "\u0131"]],
  [[/[kK]/g, "\u212a"]],
  [[/[sS]/g, "\u017f"], [/[iI]/g, "\u0131"], [/[kK]/g, "\u212a"]],
];

export function foldFiles(blocks) {
  const files = [];
  for (const { lines, path } of blocks) {
    for (const map of MAPS) {
      const fold = (s) => map.reduce((acc, [re, to]) => acc.replace(re, to), s);
      files.push({ path, content: lines.map(fold).join("\n") });
    }
  }
  return files;
}
