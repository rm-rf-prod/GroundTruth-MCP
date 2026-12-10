// Authored audit snippets, patterns 0-53: per pattern, blocks that must hit and blocks that must miss.
// A block is [lines, at]: the pattern's test runs on lines[at] (default the last line), with the rest as context.
// tools/gen-audit-fixtures.mjs runs the original over every block and fails when a block does not do what is
// written here, so each pattern has a proven hit and a proven near miss.
import { S } from "../../../src/sources/audit-patterns.ts";

const dsi = S.dsiH;
const ev = S.dynExecFn;
const run = S.cmdRun;
const fork = S.cmdFork;
const T = "`";

export const snippetsA = {
  0: { hit: [['<img src="/a.png" alt="x">']], miss: [['<img src="/a.png" width="1" height="2">'], ['<img src="/a.png" height="2">'], ['<img src="/a.png" width="1">']] },
  1: { hit: [['  <img src="/a.png" />']], miss: [['// <img src="/a.png" />']] },
  2: { hit: [[".hero { height: 100vh; }"]], miss: [[".hero { height: 1100vh; }"]] },
  3: { hit: [["@font-face {"]], miss: [["a { font-display: swap }", "@font-face {"]] },
  4: { hit: [["@media (max-width: 600px) {"]], miss: [["@media (min-width: 600px) {"]] },
  5: { hit: [['@import url("a.css");']], miss: [['@import "tailwindcss";']] },
  6: { hit: [['<script src="/a.js"></script>']], miss: [['<script src="/a.js" defer></script>'], ['<script src="/a.js" async></script>'], ['<script type="module" src="/a.js">']] },
  7: { hit: [['<img src="/a.png" width="1" height="2" />']], miss: [['<img src="/a.png" loading="lazy" />']] },
  8: { hit: [[["useEffect(() => {", "  fetch('/api');", "}, []);"], 0], [["useEffect(() => {", "  axios.get('/api');", "}, []);"], 0]], miss: [[["useEffect(() => {", "  setX(1);", "}, []);"], 0]] },
  9: { hit: [['export { a } from "./a";'], ['export * from "./a";']], miss: [["  export { a }"]] },
  10: { hit: [["async function Page() {"]], miss: [["import { Suspense } from 'react';", "async function Page() {"]] },
  11: { hit: [['const el = document.querySelector(".a");']], miss: [['const el = document.querySelectorAll(".a");']] },
  12: { hit: [['<div style={{ color: "red" }} />'], ["<C options={[1, 2]} />"]], miss: [["<div style={styles.a} />"]] },
  13: { hit: [['<img src="/h.png" />']], miss: [['<img src="/h.png" fetchpriority="high" />'], ['<img src="/h.png" priority />']] },
  14: { hit: [['<img src="/a.png" />'], ['<Image src="/a.png" />']], miss: [['<img src="/a.png" alt="x" />'], ['<Image width={4} src="/a.png" alt="" />'], ['<Imagery src="/a.png" />']] },
  15: { hit: [['<div className="row" onClick={open}>']], miss: [['<button className="row" onClick={open}>']] },
  16: { hit: [['<button type="button"><svg viewBox="0 0 1 1" />']], miss: [['<button aria-label="Close"><svg viewBox="0 0 1 1" />'], ['<button aria-labelledby="t"><svg viewBox="0 0 1 1" />']] },
  17: { hit: [['<input type="text" />']], miss: [['<input type="text" id="a" />'], ['<input type="text" aria-label="Name" />']] },
  18: { hit: [["a:focus { outline: none; }"]], miss: [["a:focus { outline: 2px solid; }"]] },
  19: { hit: [['<div tabIndex="2">']], miss: [['<div tabIndex="0">']] },
  20: { hit: [['<div role="button">']], miss: [['<button role="button">']] },
  21: { hit: [['<a href="#">x</a>']], miss: [['<a href="/x">x</a>']] },
  22: { hit: [["<html>"]], miss: [['<html lang="en">']] },
  23: { hit: [["a { transition: all 1s; }"]], miss: [["@media (prefers-reduced-motion: reduce) {}", "a { transition: all 1s; }"]] },
  24: { hit: [["<div " + dsi + "={{ __html: html }} />"]], miss: [["<div " + dsi + "={{ __html: DOMPurify.sanitize(html) }} />"], ["<div " + dsi + "={{ __html: DOMPurify.clean(html) }} />"], ["<div " + dsi + "={{ __html: sanitize(html) }} />"]] },
  25: { hit: [[ev + "(code)"]], miss: [["retrieval(code)"]] },
  26: { hit: [['const apiKey = "abcdefghij1234567890ABCD";']], miss: [['const apiKey = "short";']] },
  27: { hit: [[["'use server';", "export async function save(data) {", "  db.insert(data);"], 0]], miss: [[["'use server';", "import { z } from 'zod';"], 0], [["'use server';", "const v = schema.parse(data);"], 0], [["'use server';", "const v = schema.safeParse(data);"], 0]] },
  28: { hit: [['cors({ origin: "*" })'], ["app.use(cors('*'))"], ['res.header("Access-Control-Allow-Origin", "*")']], miss: [['cors({ origin: "https://a.dev" })'], ['const a = "*";']] },
  29: { hit: [["const q = " + T + "SELECT * FROM t WHERE id = $" + "{id}" + T + ";"]], miss: [["const q = " + T + "SELECT * FROM t" + T + ";"]] },
  30: { hit: [[run + "Sync(join(" + T + "rm $" + "{dir}" + T + "));"], [run + "(a); " + fork + "(" + T + "ls $" + "{dir}" + T + ");"]], miss: [[run + "(a); const s = " + T + "$" + "{b}" + T + ";"]] },
  31: { hit: [["fetch(req.query.url)"]], miss: [['fetch("https://a.dev")']] },
  32: { hit: [["readFile(path.join(base, req.params.f))"], ["readFile(a); readFileSync(body.path)"]], miss: [["readFile(a); log(req.url)"]] },
  33: { hit: [["const k = process.env.NEXT_PUBLIC_API_KEY;"]], miss: [["const k = process.env.NEXT_PUBLIC_SITE_URL;"]] },
  34: { hit: [['setTimeout("go()", 10)']], miss: [["setTimeout(go, 10)"]] },
  35: { hit: [["const A = forwardRef<HTMLDivElement>((p, r) => null);"]], miss: [["const A = forwardRefs(1);"]] },
  36: { hit: [["const [s, a] = useFormState(fn, init);"]], miss: [["const [s, a] = useActionState(fn, init);"]] },
  37: { hit: [["<li key={index}>"]], miss: [["<li key={item.id}>"]] },
  38: {
    hit: [
      [["useEffect(() => {", "  window.addEventListener('x', f);", "}, []);"], 1],
      [["x = 1;", "useEffect(() => { window.addEventListener('x', f); }, []);"], 1],
      [["foo(); useEffect(() => { window.addEventListener('x', f); }, []);"], 0],
      [["useEffect(() => {", "  setInterval(tick, 10);", "}, []);"], 1],
      [["useEffect(() => {", "  src$.subscribe(f);", "}, []);"], 1],
    ],
    miss: [
      [["useEffect(() => {", "  window.addEventListener('x', f);", "  return () => window.removeEventListener('x', f);", "}, []);"], 1],
      [["useEffect(() => { window.addEventListener('x', f); return () => off(); }, []);"], 0],
      [["const a = 1;", "window.addEventListener('x', f);"], 1],
    ],
  },
  39: { hit: [[["if (ok) {", "  noop();", "  useThing(1);"], 2], [["} else {", "  noop();", "  useThing(1);"], 2], [["for (const a of b) {", "  noop();", "  useThing(1);"], 2], [["while (ok) {", "  noop();", "  useThing(1);"], 2]], miss: [[["const a = 1;", "const b = 2;", "useThing(1);"], 2], [["useThing(1);"], 0]] },
  40: { hit: [["return <div>{Header()}</div>;"]], miss: [["{Header()} new x"]] },
  41: { hit: [['fetch("/api");']], miss: [['fetch("/api").then(x => { return x; });']] },
  42: { hit: [["const c = cookies();"]], miss: [["const c = await cookies();"], ["import { cookies } from 'next/headers';"], ["import { x } from 'y'; cookies()"]] },
  43: { hit: [["const id = params.id;"]], miss: [["const id = (await params).id;"], ["params.then(f);"], ["const id = await params.id;"], ["const params = props.params.id;"]] },
  44: { hit: [[["// app/layout.tsx", "'use client';"], 1]], miss: [[["// app/button.tsx", "'use client';"], 1]] },
  45: { hit: [["@tailwind base;"]], miss: [['@import "tailwindcss";']] },
  46: { hit: [["export async function GET(request) {"]], miss: [[["export async function GET(request) {", "  try {"], 0], [["export async function GET(request) {", "  p.catch (log);"], 0], [["export async function GET(request) {", "  p.catch(log);"], 0]] },
  47: { hit: [["export function middleware(request) {"], ["export { middleware as default };"]], miss: [["export function middlewareConfig() {}"]] },
  48: { hit: [["export default function Page() {"]], miss: [["export const metadata = {};", "export default function Page() {"], [["export default function Page() {", "export function generateMetadata() {}"], 0]] },
  49: { hit: [["const a: any = 1;"]], miss: [["// const a: any = 1;"], ["const a: any = 1; // eslint-disable-line"]] },
  50: { hit: [["const n = user!.name;"]], miss: [["// user!.name"]] },
  51: { hit: [["export function build(a) {"]], miss: [["export function build(a): string {"], ["export function f(a) { const g = (b): number => b; }"]] },
  52: { hit: [["// @ts-ignore"]], miss: [["// @ts-expect-error"]] },
  53: { hit: [["foo.bar(Promise.resolve(1));"]], miss: [["const x = foo(Promise.resolve(1));"]] },
};
