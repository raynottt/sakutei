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

## Stage 07 — Audited GitHub-First Release Discovery

- Maintain a versioned, strict source registry containing exactly the 13 bundled catalog IDs. Validate schema, completeness, duplicate/unknown IDs, immutable repository identity, endpoint shape, exact asset policy and classification consistency at startup.
- Only Rainmeter, TranslucentTB and WinDynamicDesktop are eligible for read-only release resolution. Keep the other ten integrations in HOLD_FOR_REVIEW; do not resolve their releases or offer package candidates.
- Verify GitHub repository numeric ID, canonical owner, repository name and full name before calling the release endpoint. Stop on any mismatch; do not follow unreviewed renames or transfers.
- Query only the official GitHub Releases API. Retain stable non-draft/non-prerelease releases with valid numeric version and valid created/published/updated timestamps. Record metadata retrieval time separately.
- Select exact release assets by the detected native Windows architecture. Rainmeter uses its documented installer naming rule; TranslucentTB uses the exact \`bundle.msixbundle\` plus its reviewed AppInstaller feed; WinDynamicDesktop accepts only the exact x86/x64/arm64 Setup assets, never Portable builds.
- Parse GitHub SHA-256 release asset digests as expected integrity metadata. Validate the official TranslucentTB feed's package name, Publisher, version, package URL and dependency identities/architectures. Preserve \`ForceUpdateFromAnyVersion\` as publisher metadata only; it never overrides SAKUTEI's version policy.
- Keep the bounded blocking HTTP client on a dedicated worker thread. Restrict HTTPS to the approved GitHub API/raw hosts; validate redirects, response limits and timeouts; support ETag/Last-Modified, 304, rate limiting, bounded retry and offline errors. Never make network requests from an egui frame callback.
- Cache release metadata only, with architecture/repository/channel-aware keys, six-hour TTL, 16-entry bound and LRU eviction. Distinguish fresh/cached/stale/unavailable. Expired data may be displayed as stale but cannot yield an installable candidate.
- Integrate read-only metadata and a Check for updates action into Inspector for the three eligible entries. Show latest version/tag, release dates, native architecture, exact asset/format, canonical repository, expected digest availability, retrieval time and freshness. Show pending review for the other ten.
- Keep User Programs outside the resolver entirely. Do not send user-provided names, URLs, paths, database values or personal data to external hosts.
- Do not download packages, compute local file hashes, verify Authenticode/MSIX signatures, execute installers, mutate Windows state, elevate or change SQLite in Stage 07.

**Exit:** the running application asynchronously discovers and displays validated stable release metadata for exactly the three approved integrations; ten HOLD entries and all User Programs remain excluded from release resolution. Deterministic registry, resolver, asset, integrity-metadata, feed, cache, worker and UI-state tests pass. The Windows UI/runtime still requires real Windows validation.

## Stage 08 — Reviewable Operations & Verified Package Acquisition

- Build typed, validated install-operation plans only from a freshly force-refreshed Stage 07 candidate and the audited Stage 06 source association. Only Rainmeter, TranslucentTB and WinDynamicDesktop may receive a plan; all ten HOLD integrations and all User Programs remain blocked. Stage 08 supports only a new Install preflight. Update and Uninstall stay blocked until reliable installed-state evidence and audited lifecycle procedures exist in Stage 10.
- Bind each reviewed plan to the exact catalog ID, publisher, canonical repository and immutable repository ID, stable release tag/ID/version, publication/retrieval timestamps, native architecture, exact asset URL/name/size, expected SHA-256 provenance, package identity, dependencies, expected signer policy, scope, privilege requirements, known system effects and configuration concerns. Refresh and compare every field again after consent and before acquisition; changed metadata invalidates the review.
- Require an explicit Download & Verify confirmation before any package network request. Confirmation authorizes acquisition and verification only; installer execution, UAC, deployment APIs and all Windows system mutation remain out of scope.
- Execute through one bounded FIFO worker: at most eight queued operations plus one active download, one active item per catalog ID, duplicate/conflict rejection, bounded channels, throttled real byte progress and cancellation at safe boundaries. No network or database work runs from an egui repaint callback.
- Stream only the exact reviewed HTTPS GitHub release asset through a narrow explicit download-host allowlist and manually validated redirects. Enforce TLS, default port, redirect, timeout, response, package-size and total-staging limits, Content-Length/actual-byte equality, bounded retries, rate-limit handling and exclusive operation-specific LocalAppData .part files. Never use credentials, browser cookies, arbitrary mirrors or shell-based downloaders.
- Compare a streaming/local SHA-256 against the publisher-provided Stage 07 digest. Verify Authenticode with the audited safe Rust WinTrust wrapper and explicit certificate-chain revocation policy; verify MSIX bundle/inner package identity, publisher, version, architecture and every dependency independently. An unresolved signer identity, missing digest, failed revocation check, changed package or unverified dependency remains Blocked/Failed. A digest alone is not publisher authenticity.
- Persist the operation, reviewed metadata, dependencies, explicit confirmation, bounded transition/event history, digest/signature evidence and safe staged-artifact references in SQLite schema v3. On restart, nonterminal operations and formerly Ready artifacts become Interrupted and are never resumed or trusted automatically; a new explicit review is required. Keep 512 terminal operation records and at most 128 events per operation.
- Extend Review Selection without changing the visual design. Display every selected entry, including every blocked reason; show the complete package plan before confirmation, real downloaded/expected bytes, phase, cancellation and truthful terminal result. Show Ready only after all verification evidence has been durably journaled, with the exact notice that no installation has been performed.
- Do not execute installers, extract arbitrary archives, invoke AppInstaller/deployment APIs, elevate, modify registry/startup/services/tasks/drivers/Explorer, or change third-party application data in Stage 08.

**Exit:** the acquisition/verification pipeline is reviewable, serialized, bounded, cancellable and journaled. A package is marked READY_FOR_INSTALLATION only when its exact reviewed source, downloaded bytes, publisher signature, package identity, architecture and dependencies all pass and the evidence is durably stored. Any missing expected signer identity remains blocked; current Stage 06 evidence does not yet pin the Rainmeter or WinDynamicDesktop signer, so these plans are review-only until that evidence is independently established. No installer has run and no Windows system state has changed.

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
