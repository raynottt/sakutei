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
- Provide the development-only component showcase through \`--design-preview\`.
- Validate text/status/focus contrast with actual token combinations; retain the Windows visual, DPI, and memory review as explicit acceptance gates.

**Exit:** all six themes and the component system are implemented; the owner has reviewed the running application across themes and sizes. The main screen may show config-backed app references, but upstream catalog discovery, release metadata, compatibility evaluation, and installer functionality belong to later stages.

## Stage 04 — Catalog Domain & SQLite Architecture
- Define the shared catalog entry model with explicit BundledSuggested and UserOwned origins, stable IDs, optional category metadata, and structured validation errors.
- Keep the bundled Suggested entries in schema-versioned src/config/default_tools.json; reject unsupported versions, duplicate IDs, and invalid fields.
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

## Stage 06 — Official Source & Installation Feasibility Research
- Audit every current bundled catalog entry against its canonical publisher and immutable official source identity.
- Prefer the official upstream GitHub repository and GitHub Releases API. Record numeric repository ID, canonical owner/name, release API, latest stable release, publication date, allowed asset names, formats, architectures, SHA-256, signature/provenance and supported Windows versions.
- Use official publisher sites only when no suitable GitHub release asset/path exists. A verified package-manager manifest is a secondary fallback or corroborating source, not the default resolver.
- For every entry, document exact publisher identity, package/product identifier, release channel, install format, documented unattended or portable procedure, exact arguments, elevation, machine changes, dependencies, reboot/sign-out behavior, update/uninstall, detection and configuration backup.
- Separate source-discovery evidence from install-procedure evidence. A downloadable EXE, website, release page, package name or process launch alone does not prove automated installation.
- Record the exact GitHub repository ID and asset-selection policy. Unknown assets, redirects, publisher changes and unreviewed repository transfers remain blocked.
- Classify each integration as AUTO_INSTALL_SUPPORTED, AUTO_INSTALL_WITH_ELEVATION, HOLD_FOR_REVIEW, UNSUPPORTED or OWNER_APPROVED_MANUAL_EXCEPTION. Never silently downgrade to interactive installation.
- Research Windhawk as a platform separately from every mod. Mod approval must not inherit platform approval.
- Keep all unknowns explicit and attach source URLs and research dates.

**Exit:** every bundled entry has an evidence-backed source association, release-discovery mechanism, full automated feasibility assessment, integrity and privilege policy, installed-state strategy, configuration/backup notes, classification and unresolved questions. Entries without a complete safe automated path remain unavailable as fully supported integrations. No installer adapters are implemented in this stage.

## Stage 07 — GitHub-First Release Discovery & Package Identity
- Implement a resolver over previously audited canonical source associations; never authorize a binary from a name search or arbitrary URL.
- Resolve GitHub repositories by audited immutable repository ID, validate owner/name and reviewed aliases, and stop on unreviewed transfer/rename/identity mismatch.
- Query the official Releases API and select only non-draft, non-prerelease stable releases by default. Record tag, version, published_at, created_at and updated_at independently.
- Select exact allowlisted release assets for Windows architecture and minimum OS. Reject unknown asset names, source archives, preview builds, missing architecture and ambiguous candidates.
- Prefer direct downloads from the official GitHub release asset URL. Validate HTTPS redirects, host allowlists, response size and final URL.
- Verify local SHA-256 against upstream release digest or an audited publisher checksum before any execution. Validate Authenticode/MSIX signature and expected publisher where available. Missing/mismatched integrity evidence blocks execution unless a specific owner-reviewed exception exists.
- Use the official publisher website only if GitHub has no viable documented path. Use WinGet or another package manager only as a verified fallback or corroborating manifest, with exact package ID and upstream/hash/switch matching.
- Persist a bounded metadata cache with explicit expiry and invalidation. Stale or unavailable metadata must not authorize an unreviewed package.

**Exit:** each AUTO_INSTALL integration resolves a stable official release and exact architecture-specific package identity from its audited source; redirects, channel, publisher, assets and integrity evidence are validated. HOLD/UNSUPPORTED entries cannot be installed.

## Stage 08 — Reviewable Operation Queue
- Implement one serialized operation queue for install, update and uninstall with duplicate/conflicting-resource rejection.
- Model explicit states for resolving, downloading, verifying, awaiting user approval, installing, post-install verification, success, failure, cancellation and restart-required.
- Resolve the exact release/package, version, architecture, publisher, signer, SHA-256, installation scope, fixed arguments, privilege requirement, dependencies, startup/registry/service/task changes and data backup plan before confirmation.
- Require explicit user confirmation after presenting the complete operation plan. A source or package change after confirmation invalidates the review and requires a new confirmation.
- Stream meaningful progress and bounded output; distinguish bytes downloaded, verification passed, process exit and installed-state verification.
- Support cancellation safely. Never claim cancellation until the operation has stopped or reached a documented safe boundary.
- Persist interrupted-operation information and per-item results. A crash or close must never convert incomplete work into success.
- Keep all execution outside the UI frame loop and bound work, output, retries, downloads and timeouts.

**Exit:** operations are reviewable, serialized, observable, cancellable where safe, auditable and fail closed; nothing executes before the user approves the exact plan.

## Stage 09 — Automated Installation & Update Adapters
- Implement adapters only for AUTO_INSTALL_SUPPORTED and AUTO_INSTALL_WITH_ELEVATION integrations with fully audited source, package, hash/signature, exact documented procedure and post-install identity.
- Make direct official GitHub Release download and verification the default path. Do not use WinGet as the normal resolver or executor when an approved GitHub path exists.
- Use official website or package-manager fallback only where the GitHub path is not viable, and show the selected channel/source to the user.
- Use fixed, narrowly scoped argument arrays or supported Windows package APIs. Do not infer silent switches, simulate clicks or run arbitrary scripts.
- Keep the main process unelevated. Isolate only the documented machine-scope operation behind a reviewed UAC/helper boundary.
- Verify installed identity/version/architecture/path after every execution. Process exit alone is never success.
- Apply the same source and integrity checks to updates; stop if publisher, repository, signer, product identity, package format or architecture unexpectedly changes.
- Manual installation is permitted only as a rare OWNER_APPROVED_MANUAL_EXCEPTION, with reason and consequences documented. It is not an ordinary adapter or an automatic fallback.

**Exit:** supported integrations complete end-to-end automatic install and update from verified official sources with review, progress, cancellation, narrow privilege, configuration preservation and reliable post-install verification. Entries without a safe automated path remain HOLD_FOR_REVIEW or UNSUPPORTED.

## Stage 10 — Existing Installation & Configuration Management
- Detect existing applications before installation using exact package IDs, MSI ProductCodes, MSIX package identities, verified executable metadata and SAKUTEI-managed portable paths.
- Distinguish multiple copies, architecture, installation scope and stable/preview channels. Do not use fuzzy app-name or process-name matching.
- Show whether the operation installs new, repairs, updates or conflicts with an existing installation.
- Back up supported user configuration before update, schema migration or uninstall; preserve wallpapers, skins, themes, layouts, mod sources, scripts and imported user assets by default.
- Support publisher-documented export/import where available. Keep backups outside install directories and validate before restore.
- Execute only audited update/uninstall procedures and re-check installed inventory after each operation.
- Do not delete user data as a side effect of routine uninstall. Removing user data requires a separate explicit user choice.

**Exit:** existing installations and versions are detected exactly; update/uninstall are tested without losing user configuration; backups and recovery behavior are demonstrated with clean and populated fixtures.

## Stage 11 — Visual Resources
- Add wallpapers, cursors, Windows themes, and other supported visual resources.
- Respect source licenses, attribution, and redistribution restrictions.
- Preview resources safely before applying them.

**Exit:** resource workflows are documented and reversible where Windows permits.

## Stage 12 — Windows Hardening & Release
- Complete threat-model review, dependency audit, static analysis, test coverage, and Windows compatibility matrix.
- Validate GitHub repository identity, release filtering, architecture selection, redirect handling, SHA-256, Authenticode/MSIX signer validation, package staging, argument allowlists, UAC boundaries and source-change failure behavior.
- Test complete clean-machine and already-installed lifecycles for supported integrations: resolve, review, download, verify, install, detect, update, preserve configuration, uninstall, retain user data and verify final state.
- Test cancellation before/during execution, UAC denial, network loss, missing/invalid hash, invalid/untrusted signer, unexpected publisher, redirected host, changed repository ID, unknown asset, package-manager fallback and interrupted process.
- Validate startup, memory, CPU, stability, privilege boundaries, update, uninstall and recovery paths on supported Windows versions and architectures.
- Create signed/reproducible release artifacts where feasible and publish provenance and known issues.
- Keep Windows runtime acceptance separate from documentation and cross-platform Rust checks. Do not claim installer compatibility without Windows lifecycle tests.

**Exit:** the complete automated lifecycle passes on clean and existing Windows environments for every advertised supported integration; security and recovery evidence is recorded; HOLD/UNSUPPORTED entries are not advertised as fully supported. No manual workflow is used as a substitute for failed automated validation.

## Working rule

If research disproves an assumption, update the relevant document and roadmap before coding. GitHub Releases are the preferred source; official publisher endpoints and exact package-manager fallbacks are used only when needed and must be separately audited. Do not hide uncertainty behind a convenient implementation. An integration without a safe automated path is not fully supported. Manual installation may exist only as an exceptional, explicit, owner-approved fallback. Never begin a later stage before the current stage's exit criteria and project-owner review are complete.
