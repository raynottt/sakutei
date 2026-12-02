# SAKUTEI — Development Roadmap

This roadmap defines the approved implementation order. Complete and validate each stage before moving to the next. Do not implement multiple stages in one pass.

## Stage 00 — Project charter
- Establish product scope, non-goals, safety rules, visual identity, and technical constraints.
- Treat the six documents in this directory as the project baseline.
- Record any proposed change to scope before implementation.

**Exit:** product boundaries and engineering constraints are understood.

## Stage 01 — Native Rust Foundation
- Create the Rust 2024 native application shell using eframe / egui with WGPU explicitly selected for the PrismGlass backdrop pipeline.
- Establish SORA as the initial default and register all six approved semantic themes centrally.
- Add persistent SQLite storage under the current user's LocalAppData directory on Windows, with transactional versioned migrations.
- Establish the compact initial workspace shell without catalog or installer functionality.

**Exit:** native foundation builds and launches; SQLite initialization and migration tests pass.

## Stage 02 — Performance Engineering & Memory Optimization
- Establish reproducible Windows measurements for private working set, total working set, private bytes, normalized CPU, and startup.
- Audit allocations, repaint scheduling, fonts, WGPU resources, SQLite lifecycle, threads, dependencies, and resource retention.
- Implement only evidence-backed optimizations without changing visual behavior or removing functionality.
- Measure three independent idle launches and compare P50, P95, and maximum values.
- Keep all Windows acceptance claims tied to real Windows measurements.

**Exit:** Windows idle private-working-set P95 is measured against the 65 MiB target; CPU, startup, stability, and memory results are documented honestly.

## Stage 03 — Complete Visual Redesign & Design System
- Implement the approved Visual Atelier × Japanese Editorial direction.
- Complete all semantic surface, text, border, accent, interaction, and status tokens for the six registered themes.
- Implement immediate theme switching and persist stable theme IDs through the existing SQLite preference.
- Establish reusable typography, button, input, navigation, card, status, divider, empty-state, and inspector styles.
- Implement the responsive shell with exactly two destinations: Suggested and User Programs.
- Keep program names inside their pages, never in the sidebar; keep the sidebar footer anchored and content scrolling independent.
- Keep list-row geometry stable: consistent height, baselines, and spacing independent of text wrapping.
- Implement MATCHA as a distinct light botanical theme while preserving FUJI and KOHAKU.
- Provide the development-only component showcase through `--design-preview`.
- Validate text/status/focus contrast with actual token combinations; retain the Windows visual, DPI, and memory review as explicit acceptance gates.

**Exit:** all six themes and the component system are implemented; the owner has reviewed the running application across themes and sizes. The main screen may show config-backed app references, but upstream catalog discovery, release metadata, compatibility evaluation, and installer functionality belong to later stages.

## Stage 04 — Catalog Domain & SQLite Architecture
- Define the shared catalog entry model with explicit BundledSuggested and UserOwned origins, stable IDs, optional category metadata, and structured validation errors.
- Keep the 12 bundled Suggested entries in schema-versioned src/config/default_tools.json; reject unsupported versions, duplicate IDs, and invalid fields.
- Store User Programs in normalized SQLite user_programs; seed the seven fixed categories in catalog_categories and enforce optional category references with foreign keys.
- Apply migration v2 transactionally. Import legacy library_user_entries in its existing order, preserve all fields and the exact source JSON backup, remove the old active key only after successful import, and advance the schema version last.
- Keep SQL behind src/db/catalog.rs; UI code receives typed domain records and never issues raw catalog queries.
- Preserve the current WGPU / egui-prismglass renderer and the approved interface geometry; scrollbar placement and colors follow the active egui theme.
- Keep all data tests isolated in temporary databases. Never reset, write to, or migrate the owner's production database during validation.

**Exit:** the catalog domain, bundled loader, schema v2, repository operations, rollback guarantees, and Windows validation are tested; user-data preservation is demonstrated with fixtures.

## Stage 05 — Main Catalog UI
- Integrate compact search into the existing header. Search the active destination across name, description, website reference, and category display name using Unicode-aware case-insensitive substring matching.
- Build a derived in-memory search index from stable IDs and normalized searchable fields. Refresh it only when the query, destination, category filter, or source catalog changes; never query SQLite in the frame loop.
- Add the seven fixed category filters in CategoryId::ALL order and a User Programs-only Uncategorized filter. Combine search and category filters without changing the two-destination navigation or the source display order.
- Preserve the existing horizontal Liquid Glass program rows. Keep the row content/Inspector action separate from the explicit keyboard-accessible multi-selection checkbox.
- Persist an ordered, bounded set of origin-qualified keys under user_preferences key catalog_selection_v1. Reconcile stale/duplicate keys at startup and preserve the user's insertion order.
- Keep Inspector selection separate from multi-program selection. Search, filters, and navigation must not clear multi-selection.
- Turn the existing bottom operation area into a selected-count summary and Review Selection dialog. Review may remove individual keys but must not expose an Install action or fake progress.
- Extend Add Program with optional CategoryId selection. Keep the existing validation and normalized SQLite repository; new records are immediately indexed and are never auto-selected.
- Show origin, category, website, version/compatibility status, and the explicit not-implemented installation state in Inspector.
- Preserve exactly two destinations, the WGPU/PrismGlass renderer, all six themes, and the approved geometry.
- Keep GUI runtime, accessibility, DPI, Liquid Glass visual, and memory acceptance claims unverified until they have actual Windows evidence.

**Exit:** users can browse, inspect, search, filter, add, select, and review entries; selection persists and is reconciled safely; installation remains unavailable. The owner reviews the running application before Stage 06.

## Stage 06 — Upstream Integration Research
- Research each initial catalog target using official repositories, vendor documentation, and release pages.
- Record canonical source, license, supported Windows versions, release format, architecture, install/update/uninstall method, dependencies, privilege requirements, configuration locations, detection strategy, checksums/signatures, limitations, and source date.
- Mark unknowns explicitly. Do not infer that a package manager or unattended installer exists.

**Exit:** an evidence-backed integration matrix and unresolved-question list exist. No installation adapters yet.

## Stage 07 — Release Discovery
- Implement official-source release discovery and metadata validation.
- Record release provenance, version, architecture, assets, publication date, and available integrity metadata.
- Cache only bounded metadata with explicit invalidation rules.

**Exit:** supported catalog entries can resolve current releases from audited official sources.

## Stage 08 — Operation Queue
- Implement reviewable operations, progress, cancellation, state transitions, and per-item logs.
- Show the exact planned actions and required privileges before execution.
- Bound concurrency and queued work; do not execute work from the UI frame loop.

**Exit:** operations can be planned, reviewed, monitored, cancelled where safe, and audited.

## Stage 09 — Installation Adapters
- Implement narrowly scoped adapters only for integrations that passed upstream research.
- Use fixed, documented installer arguments and official release assets.
- Verify installed state after execution; process exit alone is not proof of success.
- Keep privilege elevation narrow and explicit.

**Exit:** the audited initial integrations install, update, and report failures safely end-to-end.

## Stage 10 — Existing Installation & Configuration Management
- Detect existing supported applications and versions.
- Offer explicit configuration import where technically supported.
- Back up before edits; never silently overwrite user files.
- Document what cannot be restored automatically.

**Exit:** detection/import paths are tested with existing user data and recovery guidance.

## Stage 11 — Visual Resources
- Add wallpapers, cursors, Windows themes, and other supported visual resources.
- Respect source licenses, attribution, and redistribution restrictions.
- Preview resources safely before applying them.

**Exit:** resource workflows are documented and reversible where Windows permits.

## Stage 12 — Windows Hardening & Release
- Complete threat-model review, dependency audit, static analysis, test coverage, and Windows compatibility matrix.
- Validate startup, memory, CPU, stability, privilege boundaries, update, uninstall, and recovery paths.
- Create signed/reproducible release artifacts where feasible and publish provenance and known issues.

**Exit:** clean-machine installation, upgrade, uninstall, and recovery tests pass; release evidence is complete.

## Working rule

If research disproves an assumption, update the relevant document and roadmap before coding. Do not hide uncertainty behind a convenient implementation. Never begin a later stage before the current stage's exit criteria and project-owner review are complete.
