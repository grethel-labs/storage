# Working in storage

- Inspect and preserve existing work before edits. Keep claims aligned with tested behavior;
  "built" means tested, and data-handling code is only done once tested on real machines.
- No storage engine of our own: orchestrate proven software and keep our code to planning,
  orchestration, verification and adapters.
- Resolve secrets only at runtime from protected references; never put them in Git, logs,
  images or IaC state.
- Before every push: `cargo fmt --check`, `cargo clippy --all-targets -- -D warnings` and
  `cargo test --release` (in `planner/`), and `python3 -m unittest discover -s tests`.
- Keep `docs/konzept.md` and `docs/architecture.md` in step.
