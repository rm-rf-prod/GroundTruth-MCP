// JSON markers for the values JSON cannot carry: undefined, NaN, Infinity, -0, Set, lone surrogates.

export function decode(v, refs = {}) {
  if (Array.isArray(v)) return v.map((x) => decode(x, refs));
  if (v === null || typeof v !== "object") return v;
  const keys = Object.keys(v);
  if (keys.length === 1) {
    const [k] = keys;
    if (k === "$undefined") return undefined;
    if (k === "$num") return { NaN, Infinity, "-Infinity": -Infinity, "-0": -0 }[v.$num];
    if (k === "$set") return new Set(v.$set.map((x) => decode(x, refs)));
    if (k === "$ref") return refs[v.$ref];
    if (k === "$utf16") return String.fromCharCode(...v.$utf16);
  }
  return Object.fromEntries(keys.map((key) => [key, decode(v[key], refs)]));
}

export function encode(v) {
  if (v === undefined) return { $undefined: true };
  if (typeof v === "number") {
    if (Number.isNaN(v)) return { $num: "NaN" };
    if (v === Infinity) return { $num: "Infinity" };
    if (v === -Infinity) return { $num: "-Infinity" };
    return Object.is(v, -0) ? { $num: "-0" } : v;
  }
  if (typeof v === "string") {
    return v.isWellFormed() ? v : { $utf16: Array.from({ length: v.length }, (_, i) => v.charCodeAt(i)) };
  }
  if (v instanceof Set) return { $set: [...v].map(encode) };
  if (Array.isArray(v)) return v.map(encode);
  if (v && typeof v === "object") return Object.fromEntries(Object.entries(v).map(([k, x]) => [k, encode(x)]));
  return v;
}
