# SAKUTEI — Development Roadmap

This roadmap defines implementation order. Complete and validate each stage before moving to the next. Do not implement multiple stages in one pass.

## Stage 00 — Project charter
- Establish product scope, non-goals, safety rules, visual identity, and technical constraints.
- Treat the six documents in this directory as the project baseline.
- Record any proposed change to scope before implementation.

**Exit:** product boundaries and engineering constraints are understood.

## Stage 01 — Native application foundation
- Create the Rust 2024 native application shell using eframe / egui with Glow explicitly selected.
- Establish SORA as the initial default and register all six approved semantic themes centrally.
- Add persistent SQLite storage under the current user's LocalAppData directory on Windows, with transactional versioned migrations.
- Establish the compact initial workspace shell without catalog or installer functionality.
- Validate formatting, compilation, database migrations, tests, and the dependency feature tree.
- Attempt a release-build startup and reproducible private-working-set measurement on Windows.

**Exit:** the application builds and launches on supported Windows versions; SQLite initialization and migration tests pass; the initial memory baseline is measured and reported honestly.

## Stage 02 — Upstream research and integration audit
Research each initial catalog target using official repositories, vendor documentation, and release pages.
For every item record: canonical source, license, supported Windows versions, release format, architecture, install/update/uninstall method, silent-install support (if any), dependencies, privilege requirements, configuration locations, detection strategy, checksums/signatures, known limitations, and source date.
Mark unknowns explicitly. Do not infer that a package manager or unattended installer exists.

**Exit:** an evidence-backed integration matrix and a list of unresolved questions. No application integration code yet.

## Stage 03 — Architecture and threat model
- Define module boundaries, SQLite schema, operation state machine, source metadata model, and bounded background work.
- Define trust boundaries for downloads, archives, installers, and elevated operations.
- Specify cancellation, rollback limits, logging, and backup lifecycle.

**Exit:** reviewed architecture decision records and test strategy.

## Stage 04 — Catalog experience
- Implement the single main catalog page, categories, search, filters, item details, explicit checkboxes, and selection summary.
- Use real, attributed product imagery/screenshots only when licensing and source permit.
- Clearly label preview placeholders; never fabricate screenshots or endorsements.

**Exit:** catalog can be browsed and selected without installation functionality.

## Stage 05 — Release discovery and installation queue
- Implement official-source release discovery and metadata caching.
- Add queue review, progress, cancellation, and per-item operation logs.
- Add checksum/signature verification only when authoritative upstream metadata exists.
- Verify installed state after execution.

**Exit:** a small, audited set of integrations can be installed safely end-to-end.

## Stage 06 — Existing installation and configuration handling
- Detect existing supported applications and versions.
- Offer explicit configuration import where technically supported.
- Back up before edits; never silently overwrite user files.
- Document what cannot be restored automatically.

**Exit:** detection/import paths are tested with existing user data.

## Stage 07 — Personalization resources
- Add wallpapers, cursors, Windows themes, and other supported visual resources.
- Respect source licenses, attribution, and redistribution restrictions.
- Preview resources safely before applying them.

**Exit:** resource workflows are documented and reversible where Windows permits.

## Stage 08 — Security, compatibility, and performance
- Threat-model review, dependency audit, static analysis, tests, and Windows compatibility matrix.
- Measure idle and peak private working set on documented hardware/build configurations.
- Tune bounded queues, caches, image decoding, and database access based on measurements.

**Exit:** no known critical safety issue; performance report includes reproducible measurements.

## Stage 09 — Packaging and release
- Create signed/reproducible release artifacts where feasible.
- Publish installation, update, uninstall, and recovery guidance.
- Prepare release notes, known issues, and provenance information.

**Exit:** a clean-machine installation and upgrade test passes.

## Working rule

If research disproves an assumption, update the relevant document and roadmap before coding. Do not hide uncertainty behind a convenient implementation.
