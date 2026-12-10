let s = 12345;
const rnd = () => (s = (s * 1103515245 + 12345) & 0x7fffffff) / 0x7fffffff;
const frags = ["e.g.", "i.e.", "etc.", "vs.", "xe.g.", "foo.", "bar", " ", " ", "\n", "\u00a0", ".", "a", "etc", "vs", "i.e", "e.g", "_e.g.", "9etc.", " . ", "\t", "\u2028", "ab", "Z."];
const fs = (t) => (t ?? "").split(/(?<!\b(?:e\.g|i\.e|etc|vs)\.)(?<=\.)\s/)[0]?.trim() ?? "";
const out = [];
for (let i = 0; i < 2000; i++) {
  const n = 1 + Math.floor(rnd() * 9);
  let t = "";
  for (let j = 0; j < n; j++) t += frags[Math.floor(rnd() * frags.length)];
  out.push([t, fs(t)]);
}
process.stdout.write(JSON.stringify(out));
