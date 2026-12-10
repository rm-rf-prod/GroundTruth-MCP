#### Summary

What does this PR change, and why?

#### Type

- [ ] Bug fix
- [ ] New feature
- [ ] Library addition
- [ ] Native binary (`rust/`)
- [ ] Documentation

#### Test plan

- [ ] `pnpm run typecheck` and `pnpm run lint` pass
- [ ] `pnpm test` passes
- [ ] New tests added (if applicable)
- [ ] Changes in `rust/`: `cargo fmt --check`, `cargo clippy -- -D warnings` and `cargo test` pass for each changed crate (`--manifest-path rust/<crate>/Cargo.toml`)
- [ ] Changes in `rust/`: the output matches the Node.js implementation, or the difference is added to `rust/BREAKS.md`
