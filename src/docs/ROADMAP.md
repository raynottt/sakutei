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
- Keep the 13 bundled Suggested entries in schema-versioned src/config/default_tools.json; reject unsupported versions, duplicate IDs, and invalid fields.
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
- Audit every current bundled catalog entry against the canonical publisher and immutable official source identity.
- Prefer the official upstream GitHub repository and GitHub Releases API. Record repository numeric ID, canonical owner/name, release API, latest stable release and publication date, exact allowed assets, formats, architecture, SHA-256, signature/provenance and supported Windows versions.
- Use the publisher website only when no suitable GitHub release asset or documented GitHub install path exists. A package-manager manifest such as WinGet is a secondary fallback or corroborating source, not the default resolver.
- For every entry document stable publisher/product identifiers, release channel, package format, exact publisher-documented unattended/portable procedure and arguments, privilege scope, dependencies, registry/startup/task/service/driver/shell changes, reboot/sign-out behavior, update/uninstall, detection and configuration backup.
- Separate source-discovery evidence from installer-procedure evidence. A downloadable EXE, release page, website link or process launch alone does not prove automated installation.
- Record exact repository ID and asset-selection rules. Unknown assets, redirects, owner transfers, publisher changes, package identity mismatches and unsigned/untrusted payloads remain blocked.
- Classify every integration as AUTO_INSTALL_SUPPORTED, AUTO_INSTALL_WITH_ELEVATION, HOLD_FOR_REVIEW, UNSUPPORTED or OWNER_APPROVED_MANUAL_EXCEPTION. Do not silently downgrade to interactive/manual setup.
- Research Windhawk platform separately from each mod; platform approval never approves a mod.
- Date all claims and preserve unknown facts as unknown.

**Exit:** all 13 current bundled entries have a complete evidence-backed source association or are explicitly unresolved; every entry has an automated feasibility assessment, exact path or lack-of-path evidence, integrity/privilege policy, post-install detection, update/uninstall and configuration/backup notes, classification and open questions. Incomplete items remain unavailable as fully supported integrations. No installer adapter is implemented in this stage.

## Stage 07 — GitHub-First Release Discovery & Package Identity
- Implement a resolver over previously audited canonical source associations. Never authorize an executable by display-name match or arbitrary search result.
- Resolve GitHub repositories by audited immutable numeric ID; validate owner/name and any explicitly reviewed aliases. Stop on unreviewed rename, transfer or identity mismatch.
- Query the official Releases API; select only non-draft, non-prerelease stable releases by default. Record tag, version, published_at, created_at, updated_at and metadata retrieval time separately.
- Select only exact allowlisted package assets for the current Windows architecture and supported OS. Reject source archives, unknown assets, preview builds, missing/ambiguous architecture and stale versions.
- Prefer direct download from the exact official GitHub release asset URL. Validate HTTPS, every redirect, final host, expected content, response size and package format.
- Compute SHA-256 locally and compare to the audited GitHub API digest or publisher checksum. Validate Authenticode/MSIX signature and expected publisher where available before execution. Missing or mismatched integrity evidence fails closed unless an exact owner-reviewed exception exists.
- Use official publisher website/feed only when GitHub has no viable documented path. Use WinGet/other package managers only as a verified fallback/corroborating source, with exact package ID, URL, version, architecture, hash, signer and documented arguments.
- Cache bounded metadata with expiry and invalidation; stale cache data does not authorize a new package by default.

**Exit:** every AUTO entry resolves a verified stable package from its audited official source, with exact publisher/repository/package identity, architecture, redirect and integrity checks. HOLD/UNSUPPORTED entries cannot be installed.

## Stage 08 — Reviewable Automated Operations
- Implement one serialized operation queue for install, update and uninstall with duplicate/conflicting resource rejection.
- Model real states: resolving, downloading, verifying, awaiting user approval, installing/updating/uninstalling, verifying installed state, succeeded, failed, cancelled, needs-restart and unverified/partial.
- Resolve the exact publisher, release, version, asset, architecture, digest, signer, install scope, fixed arguments, privileges, dependencies, planned system changes and configuration backup before confirmation.
- Require explicit user review and confirmation after the full plan is resolved. Any package/source/argument change after confirmation invalidates it and requires a new review.
- Stream meaningful progress and bounded logs; distinguish download bytes, integrity result, installer process state and post-install verification.
- Support cancellation only at a safe documented boundary. Report whether cancellation actually stopped the operation; never claim success or cancellation while a child installer may still be mutating.
- Persist interrupted-operation state and per-item results. Crash/close must not convert incomplete work to success.
- Keep all operations outside the UI frame loop and bound concurrency, retries, output, downloads and timeouts.

**Exit:** operations can be planned, reviewed, confirmed, monitored, cancelled where safe, and audited with truthful per-item results; nothing executes before the user approves the exact operation.

## Stage 09 — Automated Installation & Update Adapters
- Implement adapters only for AUTO_INSTALL_SUPPORTED and AUTO_INSTALL_WITH_ELEVATION entries with a verified source, package, integrity, exact documented procedure, privilege plan and post-install identity.
- Make direct official GitHub Release download and verification the default path. Do not make WinGet the normal resolver or executor when a safe GitHub path exists.
- Use official publisher website/feed or a package-manager fallback only where GitHub has no viable documented route; disclose the selected source and package to the user.
- Use fixed, narrowly scoped argument arrays or supported Windows deployment APIs. Never invent switches, simulate installer clicks or run arbitrary scripts from releases.
- Keep the main application unelevated. Isolate only the reviewed machine-scope action behind narrow UAC/helper boundary.
- Verify installed identity, publisher, version, architecture and exact path after every execution. Installer process exit alone is not success.
- Apply the same identity/hash/signature checks to updates; stop if publisher, repository, signer, package format, architecture or product ID unexpectedly changes.
- Manual setup is only an exceptional OWNER_APPROVED_MANUAL_EXCEPTION with exact documented reason and consequences. It is never an ordinary integration mode or automatic fallback.

**Exit:** supported integrations complete end-to-end automatic install and update from verified official sources with review, progress, cancellation, least privilege and post-install verification. Integrations without a safe path remain HOLD_FOR_REVIEW or UNSUPPORTED.

## Stage 10 — Existing Installation & Configuration Management
- Detect existing installations using exact package ID, MSI ProductCode, MSIX package name/Publisher/PFN, verified executable metadata and SAKUTEI-managed portable paths.
- Distinguish multiple copies, x86/x64/arm64, user/machine scope and stable/preview channel. No fuzzy app-name or process-name matching.
- Show whether the operation is new install, repair, update, conflict or unsupported existing variant.
- Back up configuration before schema-changing update/uninstall. Preserve user wallpapers, skins, themes, layouts, presets, scripts, plugins, mod source/settings and imported assets by default.
- Prefer publisher-supported export/import. Keep backups outside install directories and validate the backup before restore.
- Use only audited update/uninstall procedures and re-read inventory after operations.
- Do not remove user configuration during routine uninstall. Data deletion requires a separate explicit user choice.
- Document residual service/task/driver/registry/shell registrations and remove only entries owned by the selected integration.

**Exit:** exact detection works on clean and existing Windows; update/uninstall are tested without loss of user configuration; backups and recovery pass with representative fixtures.

## Stage 11 — Visual Resources
- Add wallpapers, cursors, Windows themes, and other supported visual resources.
- Respect source licenses, attribution, and redistribution restrictions.
- Preview resources safely before applying them.

**Exit:** resource workflows are documented and reversible where Windows permits.

## Stage 12 — Windows Hardening & Release
- Complete threat-model review, dependency audit, static analysis, test coverage and Windows compatibility matrix.
- Validate GitHub repository identity, release filtering, asset allowlist, architecture selection, redirect handling, SHA-256, Authenticode/MSIX signer, package staging, fixed argument policy and narrow UAC boundaries.
- Test the complete lifecycle for every advertised supported integration on clean and already-installed Windows: resolve, review, download, verify, install, detect, update, preserve config, uninstall, retain user data and verify final state.
- Test cancellation, UAC denial, network loss, missing/invalid hash, invalid/revoked/untrusted signature, unexpected signer, redirected host, changed repo ID, unknown asset, stale metadata and fallback source behavior.
- Validate services/tasks/drivers/startup/registry/shell changes and reboot/sign-out behavior on supported OS builds and architectures.
- Validate startup, memory, CPU, stability and recovery on real Windows. Rust CI alone does not establish Windows runtime or installer compatibility.
- Create signed/reproducible release artifacts where feasible and publish source provenance, supported integrations, owner-approved exceptions and known issues.

**Exit:** the full automated lifecycle passes on clean and existing Windows environments for every advertised supported integration; source/security/backup/recovery evidence is recorded; HOLD/UNSUPPORTED items are not marketed as fully supported. No routine manual path is accepted as a substitute for failed automation.

## Working rule

If research disproves an assumption, update evidence and roadmap before coding. Do not hide uncertainty behind a convenient implementation. **Automated installation from verified official sources is the required normal product path.** A website link, download prompt, interactive installer or manual setup wizard is not an acceptable normal delivery path.

Manual installation is permitted only as exceptional fallback when no safe official automated path exists, reason/risks are documented, alternatives researched, and project owner explicitly approves the exact exception. Without approval, the entry remains HOLD_FOR_REVIEW or UNSUPPORTED and is not advertised as fully supported. Never silently downgrade an integration to manual installation.

Never begin a later stage before the current stage's exit criteria and project-owner review are complete.
