# Contributing

Thanks for your interest in SAKUTEI.

Before proposing changes, read the six project documents in [src/docs](src/docs/) and check the [roadmap](src/docs/ROADMAP.md).

## Expectations

- Keep each change focused on one roadmap stage.
- Use official upstream sources and document evidence, licenses, and unknowns.
- Preserve the Rust 2024 + eframe/egui + Glow + SQLite baseline.
- Keep blocking I/O and process execution off the UI thread.
- Add tests for parsing, state transitions, path validation, and failure cases.
- Run `cargo fmt --check`, `cargo clippy --all-targets --all-features`, and `cargo test` when a Cargo project exists and the commands apply.

Never add arbitrary remote script execution, silent configuration replacement, broad elevation, fabricated source metadata, or unverified installation success.

Pull requests should describe scope, user impact, tests run, and remaining risks.
