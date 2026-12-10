// Makes tests/data/kernel-expected.json: scripted runs of the original circuit breaker, metrics, telemetry and
// number formatting, with Date.now pinned, for the Rust tests to replay step by step.
//   GT_LOG_LEVEL=debug node node_modules/tsx/dist/cli.mjs rust/gt-net/tools/gen-kernel-expected.mts <out.json>
import fs from "node:fs";

let clock = 1000;
Date.now = () => clock;
const logs: string[] = [];
console.error = (...args: unknown[]) => { logs.push(args.join(" ")); };

const seed = (a: number) => () => { a |= 0; a = (a + 0x6d2b79f5) | 0; let t = Math.imul(a ^ (a >>> 15), 1 | a); t = (t + Math.imul(t ^ (t >>> 7), 61 | t)) ^ t; return ((t ^ (t >>> 14)) >>> 0) / 4294967296; };
const rnd = seed(20261209);
const pick = <T>(xs: T[]): T => xs[Math.floor(rnd() * xs.length)] as T;

const constants = await import("../../../src/constants.ts");
const breaker = await import("../../../src/services/circuit-breaker.ts");
const metrics = await import("../../../src/services/metrics.ts");
const outcomes = await import("../../../src/services/telemetry-outcomes.ts");
const telemetry = await import("../../../src/services/telemetry.ts");

const out: Record<string, unknown> = {};

// toFixed rows: [x, digits, text]
const fixed: Array<[number, number, string]> = [];
const xs: number[] = [0.0625, 0.03125, 0.1875, 0.5, 2.5, 1.005, 1.45, 0, 1, -0.0001, -1.5, 123456789.987654321, 5e-324, 0.0005, 0.0015, 0.0025, 0.9995, 0.99949999, 1e20, 999999999999999.9, 0.3125, 0.4375, 0.8125];
for (let i = 0; i < 300; i++) { const b = 1 + Math.floor(rnd() * 400); xs.push(Math.floor(rnd() * (b + 1)) / b); }
for (let i = 0; i < 100; i++) xs.push(Math.floor(rnd() * 100000) / 1000 + (rnd() < 0.5 ? 0.0005 : 0.00049999));
for (const x of xs) for (const d of [0, 2, 3]) fixed.push([x, d, x.toFixed(d)]);
out.toFixed = fixed;

// circuit breaker
{
  const threshold = constants.CIRCUIT_BREAKER_THRESHOLD, resetMs = constants.CIRCUIT_BREAKER_RESET_MS;
  const steps: Array<Record<string, unknown>> = []; const results: unknown[] = [];
  const run = (step: Record<string, unknown>) => {
    clock = step.now as number; steps.push(step); let r: unknown = null;
    const d = step.domain as string;
    switch (step.op) {
      case "open": r = breaker.isCircuitOpen(d); break;
      case "success": breaker.recordSuccess(d); break;
      case "failure": breaker.recordFailure(d); break;
      case "state": r = breaker.getCircuitState(d); break;
      case "reset": breaker.resetCircuit(d); break;
      case "resetAll": breaker.resetAllCircuits(); break;
      case "summary": r = breaker.getCircuitSummary(); break;
    }
    results.push(r);
  };
  let now = 100000;
  const script = (op: string, domain: string, dt = 1) => { now += dt; run({ op, domain, now }); };
  for (let i = 0; i < threshold + 2; i++) { script("failure", "a.example"); script("open", "a.example"); }
  script("summary", "", 10);
  script("open", "a.example", resetMs - 100); script("open", "a.example", 200); script("open", "a.example"); script("summary", "");
  script("failure", "a.example"); script("state", "a.example"); script("open", "a.example", resetMs); script("success", "a.example"); script("state", "a.example");
  script("failure", "b.example"); script("reset", "b.example"); script("state", "b.example"); script("summary", "");
  // eviction: 520 domains, activity times with ties
  for (let i = 0; i < 520; i++) { now += rnd() < 0.3 ? 0 : 1; run({ op: rnd() < 0.5 ? "failure" : "success", domain: "d" + i + ".example", now }); }
  script("summary", "");
  for (let i = 0; i < 1500; i++) {
    now += pick([0, 0, 1, 5, 1000, 31000, 90000]);
    const op = pick(["open", "open", "failure", "failure", "failure", "success", "state", "reset", "summary"]);
    const domain = rnd() < 0.8 ? "d" + Math.floor(rnd() * 540) + ".example" : "h" + Math.floor(rnd() * 5) + ".example";
    run({ op, domain, now });
  }
  script("resetAll", ""); script("summary", "");
  out.circuit = { threshold, resetMs, steps, results };
}

// metrics
{
  const steps: Array<Record<string, unknown>> = []; const results: unknown[] = [];
  const durations = [0, 0.5, 10, 10.0001, 50, 99.99, 100, 500, 1000, 5000, 15000, 30000, 60000, 60001, 33.333, 12345.678, 7, 250, 4999.9];
  const tools = ["gt_resolve", "gt_docs", "gt_search", "gt_audit"];
  const run = (step: Record<string, unknown>) => {
    steps.push(step); let r: unknown = null;
    switch (step.op) {
      case "record": {
        const args: [string, number, boolean, boolean, boolean?] = [step.tool as string, step.ms as number, step.hit as boolean, step.err as boolean];
        if (step.res !== null) args.push(step.res as boolean);
        metrics.recordToolCall(...(args as Parameters<typeof metrics.recordToolCall>)); break;
      }
      case "summary": r = metrics.getMetricsSummary(); break;
      case "prom": clock = step.now as number; r = metrics.formatPrometheus(); break;
      case "reset": metrics.resetMetrics(); break;
    }
    results.push(r);
  };
  clock = 5000;
  run({ op: "prom", now: 5000 });
  for (let i = 0; i < 700; i++) {
    run({ op: "record", tool: pick(tools), ms: rnd() < 0.7 ? pick(durations) : Math.round(rnd() * 70000) / 10, hit: rnd() < 0.4, err: rnd() < 0.15, res: pick([true, true, false, null]) });
    if (i % 97 === 0) run({ op: "summary" });
    if (i % 150 === 0) run({ op: "prom", now: 5000 + i * 1000 + 999 });
  }
  run({ op: "summary" }); run({ op: "prom", now: 99999999 });
  run({ op: "reset" }); run({ op: "prom", now: 100000000 });
  out.metrics = { startTime: 1000, steps, results };
}

// telemetry outcomes
{
  const steps: Array<Record<string, unknown>> = []; const results: unknown[] = [];
  const tools = ["t_a", "t_b", "t_c", "t_d"];
  const run = (step: Record<string, unknown>) => {
    steps.push(step); let r: unknown = null;
    if (step.op === "push") outcomes.pushOutcome(step.outcome as never);
    else if (step.op === "summary") r = outcomes.getInvocationSummary();
    else if (step.op === "recent") { const list = outcomes.getRecentOutcomes(); r = { len: list.length, first: list[0] ?? null, last: list[list.length - 1] ?? null }; }
    else if (step.op === "reset") outcomes.resetTelemetry();
    results.push(r);
  };
  run({ op: "summary" }); run({ op: "recent" });
  for (let i = 0; i < 520; i++) {
    const o: Record<string, unknown> = { tool: pick(tools), requestId: "r" + i, ts: 1000 + i, durationMs: pick([0, 1, 5, 12.5, 100, 250.25, 9999, Math.floor(rnd() * 3000)]), success: rnd() < 0.8, cacheHit: rnd() < 0.5, resolved: rnd() < 0.7 };
    if (!o.success) o.error = "boom " + i;
    run({ op: "push", outcome: o });
    if (i % 23 === 0 || (i > 190 && i < 215)) { run({ op: "summary" }); run({ op: "recent" }); }
  }
  run({ op: "reset" }); run({ op: "summary" });
  out.outcomes = { steps, results };
}

// telemetry: start / end, with the log lines
{
  outcomes.resetTelemetry(); metrics.resetMetrics(); logs.length = 0;
  const steps: Array<Record<string, unknown>> = []; const results: unknown[] = [];
  const mask = (s: string) => s.replace(/req=[0-9a-f]{8}/g, "req=XXXXXXXX");
  const cases = [
    { tool: "gt_x", start: 2000, end: 2050, hit: false, resolved: true, error: null },
    { tool: "gt_x", start: 3000, end: 3000, hit: true, resolved: true, error: null },
    { tool: "gt_y", start: 4000, end: 4999, hit: false, resolved: false, error: null },
    { tool: "gt_y", start: 5000, end: 5100.5, hit: true, resolved: false, error: "bad\nthing: x=1" },
    { tool: "gt_z", start: 6000, end: 16000, hit: false, resolved: true, error: "timeout" },
  ];
  for (const c of cases) {
    steps.push(c);
    clock = c.start; logs.length = 0;
    const ctx = telemetry.startCall(c.tool, c.tool === "gt_y" ? "hash1" : undefined);
    ctx.cacheHit = c.hit; ctx.resolved = c.resolved;
    clock = c.end;
    const result = c.error === null ? telemetry.endCallSuccess(ctx) : telemetry.endCallError(ctx, new Error(c.error));
    const outcome = outcomes.getRecentOutcomes().at(-1);
    results.push({ result, logs: logs.map(mask), outcome: { ...outcome, requestId: "X" }, hasInputHash: ctx.inputHash ?? null });
  }
  out.telemetry = { steps, results, summary: outcomes.getInvocationSummary(), metrics: metrics.getMetricsSummary() };
}

fs.writeFileSync(process.argv[2] as string, JSON.stringify(out));
console.log = console.log;
process.stdout.write(JSON.stringify({ toFixed: fixed.length, circuit: (out.circuit as { steps: unknown[] }).steps.length, metrics: (out.metrics as { steps: unknown[] }).steps.length, outcomes: (out.outcomes as { steps: unknown[] }).steps.length }) + "\n");
