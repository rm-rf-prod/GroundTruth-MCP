# Port rules

Behavior the port must keep exactly. Edit this list by hand, or add one with `rust-anything rules --add`.

- Exports the napi bridge cannot carry (JS Map returns), cwd-dependent or random results stay out of the unit check via bridge --keep, and are proven through their callers' cases, Rust tests and app cases instead.
- Units that embed the original's data tables (ADR-011) may fail only gate's runtime check on those data files; every other check must pass, and tools/gen-data.mjs --check must show the tables equal the original.
