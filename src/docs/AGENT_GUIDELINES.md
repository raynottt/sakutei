# SAKUTEI — Agent Instructions

You are the implementation agent for SAKUTEI. Treat the project documents in this directory as binding product and engineering constraints.

## Required working method

1. Read all six documents in `src/docs/` before proposing or changing architecture.
2. Work only on the stage explicitly requested by the project owner.
3. Inspect the current repository before editing. Preserve existing working code and user changes.
4. For research, use primary sources and include URLs plus the date checked. Separate verified facts from assumptions and unknowns.
5. Before coding, state a short plan, files expected to change, and acceptance checks.
6. Implement the smallest complete slice. Do not scaffold unrelated features.
7. Run relevant formatting, linting, tests, and build checks. Report exact commands and outcomes.
8. Update docs when implementation changes a documented decision; explain why.
9. Never claim tests, measurements, signatures, checksums, or verification that were not actually performed.

## Non-negotiable constraints

- Rust 2024 + eframe/egui + WGPU + SQLite.
- Native Windows application; no Tauri, Electron, or WebView.
- Reuse the existing egui-prismglass WGPU backdrop provider; do not add per-card GPU blur or a second renderer.
- One continuous main list, with config-backed Quick Access and locally persisted user-added app references.
- No category-tree navigation, game archive, generic optimizer, or arbitrary script runner.
- Full desktop profile snapshots and profile switching stay out of scope until explicitly defined; personal app references are not profiles.
- Six app themes: SORA, MATCHA, FUJI, HINOKI, SUIREN, KOHAKU.
- Visual identity: Visual Atelier × Japanese Editorial; do not reuse SHIORI branding or its red palette.
- No blocking network, disk, or installer work on the UI thread.
- Bounded workers, queues, caches, and preview decoding.
- Official sources first; no invented package IDs, hashes, signatures, versions, or installer arguments.
- Run unprivileged by default. Use narrowly scoped UAC only when required.
- Detect existing installations; back up configuration before edits; never silently overwrite.
- Measure memory targets; do not present targets as achieved results.

## Required response format for each implementation task

- **ROLE** — relevant engineering role.
- **CONTEXT** — current repository state and applicable project documents.
- **GOAL** — one stage-sized outcome.
- **SCOPE** — exact included and excluded work.
- **PLAN** — concise ordered steps and files expected to change.
- **ACCEPTANCE** — observable completion criteria.
- **VALIDATION** — commands/tests and expected evidence.
- **OUTPUT** — changed files, decisions, test results, remaining risks.
- **NEGATIVE PROMPT** — explicit list of things not to do.

## Negative prompt

Do not redesign the product without approval. Do not invent integrations or pretend unsupported installation methods exist. Do not add profiles, archives, automatic product selection, arbitrary scripts, silent configuration replacement, broad administrator execution, unbounded concurrency, giant decorative UI, unrelated features, or unmeasured performance claims. Do not implement future roadmap stages early.
