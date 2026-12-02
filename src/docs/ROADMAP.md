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

## Stage 06 — Official Source and Automated-Path Research
- Research every actual entry in src/config/default_tools.json against official publisher site, canonical repository/repository ID, official release feed, signed package or exact WinGet/package-manager manifest. A catalog title/search result alone never establishes publisher identity.
- For each entry, prove viable unattended installation/deployment or explicitly classify `HOLD_FOR_REVIEW` / `UNSUPPORTED`. An interactive setup wizard, website link or launch of downloaded installer is not automated integration.
- Record stable publisher/package IDs, repository IDs, stable release API, version/publication date, allowed assets, OS and x64/ARM64 compatibility, format, documented exact install args/API, privilege scope, dependencies, services/tasks/drivers/startup/registry/Explorer changes, reboot/sign-out requirements, update/uninstall, detection and configuration backup.
- Record SHA-256, Authenticode/MSIX signer identity, provenance/attestation and source/date. Distinguish release date from research date; keep unknown facts unknown.
- Manual installation is exceptional fallback only when no safe official automated path exists and project owner explicitly approves a documented exception. No item is supported merely because it has a website or interactive installer.
- Keep Windhawk platform research separate from every individual mod. Mod approval is a separate publisher/code/compatibility decision.

**Exit:** every current bundled item has audited canonical source association and classification. Every AUTO status has complete evidence for package discovery, identity, integrity, documented unattended install and post-install detection; incomplete items remain HOLD/UNSUPPORTED. Owner reviews research and any requested manual exception before Stage 07.

## Stage 07 — Verified Release and Package Discovery
- Implement source resolution only from Stage 06 approved immutable catalog-to-publisher mappings. Persist canonical publisher, official domain, numeric repo ID, exact WinGet/package ID, upstream package ID, release channel and supported architectures.
- Resolve stable release metadata from audited publisher APIs/package manifests. Reject drafts, prereleases, nightlies, unknown repos, renamed/transferred repos not re-approved, unexpected owners, stale manifests, unknown architectures and unrecognized assets.
- Select exact package only after OS, architecture, format, version, dependencies, publisher identity, manifest URL and allowed redirect host checks.
- Verify version, size, SHA-256, Authenticode/MSIX signature, signer identity and provenance before executable state. Missing/invalid evidence or identity/redirect mismatch fails closed.
- Do not scrape arbitrary pages or authorize executables from search results. Website distribution is usable only through publisher-documented stable release/metadata endpoint with allowlisted host/redirect contract.
- Cache bounded release metadata with expiry/invalidation, immutable source IDs and audit logs. Re-resolve on repo identity, manifest or publisher key changes.

**Exit:** each Stage 06 approved integration resolves a verified stable package for current architecture, with publisher identity, exact package ID, dependencies, signature and hash evidence. No unreviewed download reaches execution.

## Stage 08 — Reviewable Automated Operations
- Build typed plans for install/update/uninstall: publisher, package/source, version, architecture, format, integrity, exact documented procedure, privileges, prerequisites, system changes and config backup.
- Require explicit user review and confirmation before execution. Selection or queueing is not consent.
- Run outside UI frame loop with bounded concurrency, actual download/verify/install progress, per-item results, logs and clear states.
- Support cancellation before mutation and while safe. Distinguish successful cancel, cleanup, installer continuing/unknown, rollback success/failure and post-install verification failure. Never claim a third-party installer stopped if it may still mutate.
- Show UAC and expected service/task/driver/startup/Explorer/reboot changes before confirm. Do not elevate whole SAKUTEI.
- Keep per-item audit trail; redact secrets/credentials.

**Exit:** supported install/update/uninstall operations can be planned, reviewed, confirmed, monitored, safely cancelled where possible and audited with truthful per-item outcomes. No adapter bypasses Stage 07.

## Stage 09 — End-to-End Automated Installation and Update Adapters
- Implement adapters only for entries classified `AUTO_INSTALL_SUPPORTED` or `AUTO_INSTALL_WITH_ELEVATION` in reviewed Stage 06/07 matrix.
- Use fixed, versioned, source-controlled adapter definitions and publisher-documented arguments/APIs only. Never infer flags, execute arbitrary release scripts, simulate installer UI or silently downgrade to manual.
- Download to controlled staging, verify digest/signature/publisher/architecture, validate dependencies and archive contents, then execute exact reviewed procedure.
- Keep elevation narrowly scoped; use per-user deployment when supported and disclose machine-wide changes.
- Implement in-place updates only when upstream documents compatibility/config preservation. Never force uninstall/reinstall unless required and backup/recovery is planned.
- Verify installed package/product identity, publisher, version, architecture, expected files/registration and required components after execution. Exit code alone is not success.
- Entries without safe audited automated path remain HOLD/UNSUPPORTED and are not marketed fully supported. Manual fallback requires written owner-approved exception.

**Exit:** supported integrations install/update from verified official sources end-to-end; post-install state independently verified; failure/cancel/recovery tested. No generic interactive-installer success path.

## Stage 10 — Existing Installation Detection and Configuration Management
- Detect exact installs by package identity/product code, publisher, architecture, version and scope; distinguish official install from portable copy, fork and unknown publisher.
- Show installed version/source provenance/update availability; prevent downgrade/channel switch unless reviewed.
- Detect config/user data separately. Support documented export/import/backup/restore only when format/version compatibility known.
- Back up before update/uninstall that may mutate user data. Preserve skins, themes, profiles, layouts, device presets, mod settings and credentials by default; never silently delete on uninstall.
- Document/test app-specific paths, ACLs, package data, shared components and config migrations. Unknown behavior is blocker, not guessed path.
- Verify uninstall removes only audited app and owned integrations; detect residual service/task/driver/startup/Explorer hooks without deleting unrelated system/user state.

**Exit:** detection reliable on clean/existing Windows; update/uninstall retains user config as promised; backup/recovery tests pass with representative fixtures.

## Stage 11 — Visual Resources
- Add wallpapers, cursors, Windows themes, and other supported visual resources.
- Respect source licenses, attribution, and redistribution restrictions.
- Preview resources safely before applying them.

**Exit:** resource workflows are documented and reversible where Windows permits.

## Stage 12 — Windows Hardening & Release
- Complete source threat-model review, dependency audit, static analysis, test coverage and documented Windows compatibility matrix.
- Validate every approved adapter on clean and existing Windows across supported x64/ARM64 and OS versions. Test identity, redirect, checksum/signature failure, missing dependencies, privilege denial, install, update, uninstall, cancellation, rollback, detection and config preservation.
- Test account contexts/least privilege; verify UAC only for documented item and no hidden SYSTEM task/service/driver.
- Verify data survives upgrade/uninstall; test backup/restore and recovery after network/process interruption.
- Create signed/reproducible SAKUTEI artifacts where feasible and publish provenance, supported integrations, exceptions and known issues.
- Windows visual/DPI/startup/memory/CPU/stability claims tied to actual Windows runs. Installer is not validated solely by Rust tests.

**Exit:** clean-machine and existing-install lifecycle tests pass for every integration advertised automated; signature/hash and publisher identity evidenced; recovery and privilege boundaries pass; release evidence and known unsupported/held items published.

## Working rule

If research disproves an assumption, update evidence and roadmap before coding. Do not hide uncertainty behind a convenient implementation. **Automated installation from verified official sources is the required normal product path.** A website link, download prompt, interactive installer or manual setup wizard is not an acceptable normal delivery path.

Manual installation is permitted only as exceptional fallback when no safe official automated path exists, reason/risks are documented, alternatives researched, and project owner explicitly approves the exact exception. Without approval, the entry remains HOLD_FOR_REVIEW or UNSUPPORTED and is not advertised as fully supported. Never silently downgrade an integration to manual installation.

Never begin a later stage before the current stage's exit criteria and project-owner review are complete.
