# SAKUTEI — Architecture Baseline

## 1. Mandatory stack

- Language: Rust, edition 2024.
- Desktop UI: eframe / egui.
- Renderer: WGPU, used by eframe and egui-prismglass for the shared backdrop / blur pipeline.
- Local database: SQLite, mandatory.
- Target: native Windows desktop application.

Do not introduce Tauri, Electron, or a WebView shell. Keep WGPU isolated behind the existing renderer and PrismGlass integration; do not add a second renderer without an explicit architecture decision and user approval.

## 2. Proposed boundaries

Keep responsibilities separated; exact module names may evolve after Stage 02.

- **app.rs:** application construction, theme switching, shared Liquid Glass backdrop setup, and theme-material configuration.
- **app/state.rs:** application state, active destination, Inspector program ID, search/filter state, derived visible keys, origin-qualified multi-selection, theme and transient dialog/preview state.
- **app/shell.rs:** native eframe shell, top-level panel composition, window controls and resize handling.
- **app/navigation.rs:** the two approved destinations and navigation interactions.
- **app/library_view.rs:** Suggested/User Programs lists and compact horizontal program rows.
- **app/inspector.rs:** selected program details and contextual actions; selected records are borrowed during rendering.
- **app/dialogs.rs:** manual program creation, optional category selection, validation and persistence interaction.
- **app/catalog_state.rs:** active-destination search/filter refresh over the derived in-memory index.
- **app/selection.rs:** selection preference updates, stable selection bounds, and the Review Selection dialog.
- **app/design_preview.rs:** development-only component and six-theme showcase.
- **catalog:** typed CatalogEntry, explicit serializable EntryOrigin, fixed category taxonomy, reusable validation, search index, category filters, and origin-qualified selection keys.
- **library.rs:** versioned bundled catalog decoder and legacy LibraryEntry shape used only for migration compatibility.
- **db/catalog.rs:** typed repository operations for normalized User Programs; no raw SQL escapes into UI modules.
- **ui:** egui views, widgets, theme tokens, accessibility and input handling.
- **catalog:** catalog records, categories, search, filtering, source references.
- **sources:** official upstream metadata and release discovery.
- **install:** planning, queue, installer adapters, verification and cancellation.
- **detection:** installed application discovery and version detection.
- **config:** safe configuration discovery, import, backup and restore.
- **resources:** wallpapers, cursors, themes, previews and local asset metadata.
- **db:** SQLite connection management, migrations, repositories.
- **platform/windows:** Windows-specific APIs, registry inspection, shell integration and narrowly scoped elevation.
- **telemetry/logging:** local diagnostics; no undisclosed telemetry.

Avoid circular dependencies. UI code must not own installation logic or perform blocking I/O.

## 3. SQLite responsibilities

SQLite is the source of truth for the currently implemented persistent state:
- app_metadata — application metadata and schema version;
- user_preferences — theme and other genuine application preferences;
- catalog_categories — the seven fixed category identifiers, display labels, and stable ordering;
- user_programs — normalized User Programs records with optional category foreign keys and stable sort order.

Bundled Suggested records remain in the versioned JSON resource and are never copied into user_programs. The current website value is only a user/bundled reference; it does not imply publisher identity, source verification, licensing, Windows compatibility, or installer availability. Future installation and operation tables are not implemented in this stage.

Large downloads, archives, images, and backup payloads belong in managed files on disk; store paths, hashes when verified, sizes, and metadata in SQLite. Use migrations and transactional updates. Never store secrets or installer credentials in the database.

## 4. Concurrency and responsiveness

- No network, disk-heavy archive extraction, or installer work on the UI thread.
- Use bounded worker pools and bounded channels.
- Make cancellation cooperative and report when an operation cannot be safely interrupted.
- Cache with explicit size and age limits.
- Decode previews lazily and at bounded dimensions.
- Avoid repeated database queries and allocations inside every UI frame.
- Keep backdrop rendering shared; content cards must not request independent GPU blur passes.
- Keep UI state snapshots cheap to clone and update.

## 5. Installation state machine

At minimum represent: queued, validating, downloading, verifying, awaiting-approval, installing, checking, succeeded, failed, cancelled, and skipped/already-installed.

Transitions must be explicit and logged. A successful process exit is not sufficient proof of installation; perform an appropriate post-install check. Never report success before verification.

## 6. Trust and privilege boundaries

- Prefer official GitHub releases and vendor download pages.
- Use WinGet only when the package identity and source are verified.
- Validate download origin, expected file type, size limits, and archive paths.
- Verify signatures/checksums when provided by an authoritative source. Never invent expected values.
- Do not execute arbitrary scripts or commands supplied by catalog metadata.
- Use documented, fixed installer arguments; do not interpolate untrusted input into command lines.
- Run unprivileged by default. Request UAC only for a specific operation that genuinely requires elevation.
- Never disable Windows security controls or bypass SmartScreen.
- Do not silently change startup, services, registry, firewall, or system-wide settings.

## 7. Failure and recovery

- Preserve original files before modifying configuration.
- Make backups before changes and record their location and restore instructions.
- Treat rollback as best-effort unless the operation is demonstrably reversible.
- Surface partial failure and manual recovery steps.
- Keep operation logs useful but avoid collecting sensitive user content.

## 8. Performance targets

Initial targets (to be validated, not advertised as achieved):
- Idle private working set: <= 65 MiB.
- Typical interactive use: <= 85 MiB.
- Peak with several selected components and active previews/build operations: <= 120 MiB.

Record OS version, build profile, hardware, measurement method, and workload. Do not claim compliance without repeatable measurements.

## 9. Testing baseline

Unit-test parsers, state transitions, path validation, version comparison, and database migrations. Integration-test detection and installer adapters using fixtures or safe test packages. Test cancellation, interrupted downloads, corrupt archives, missing signatures, insufficient privileges, and existing user configurations.


## 10. Stabilization baseline — PROMPT 03.5

The current implementation remains a native eframe/egui application. The native renderer is **WGPU** (eframe with the `wgpu` feature), and the Liquid Glass backdrop/blur integration is provided by **egui-prismglass** through its WGPU blur provider. This is intentionally preserved because it is the functioning renderer behind the approved visual implementation.

### Renderer architecture decision

The current approved renderer is WGPU through eframe with egui-prismglass providing the shared backdrop/blur path. This is the owner-approved implementation retained by PROMPT 03.5 and PROMPT 04. Do not replace it with Glow/OpenGL, add a second renderer, or reopen the renderer choice as part of catalog work. Any future migration requires an explicit project-owner request and a separately reviewed architectural change.

### Current source ownership

- `app.rs`: application state, lifecycle, top-level shell coordination, window behavior, theme/backdrop integration.
- `app/navigation.rs`: the two approved destinations and navigation interactions.
- `app/library_view.rs`: Suggested/User Programs lists and compact horizontal program rows.
- `app/inspector.rs`: selected program details and contextual actions; selected records are borrowed during rendering.
- `app/dialogs.rs`: manual program creation and persistence interaction.
- `library.rs`: `LibraryEntry` data representation and bundled suggestions.
- `theme.rs`: six theme definitions and semantic theme tokens.
- `ui.rs`: reusable egui components and glass-aware component styling.
- `db/`: SQLite connection, preference storage, and migrations.

The profile-management module and its UI/state have been removed from the active application. Existing profile files, if present in a user's configuration directory, are not opened, modified, or deleted by this change.

### User Programs persistence (interim)

User-added programs continue to be serialized as `Vec<LibraryEntry>` under SQLite preference key `library_user_entries`. The `LibraryEntry` fields and serde representation remain `id`, `name`, `description`, and optional `website`. Bundled suggestions remain compiled from `config/default_tools.json` and are not written into the user collection. This preference-blob implementation is retained for compatibility and is explicitly interim; PROMPT 04 may replace it only through a reviewed, non-destructive migration.


## 11. Catalog domain — PROMPT 04

The catalog-facing model is CatalogEntry with a stable string ID, display name, description, optional HTTPS website, optional CategoryId, and explicit EntryOrigin. The origin is either BundledSuggested or UserOwned; ownership is never inferred from a display name or prefix.

The seven CategoryId values are registered centrally in src/catalog/category.rs, including stable machine keys, labels, and display order. They are descriptive metadata only and do not add sidebar destinations. Validation lives in src/catalog/validation.rs and returns typed errors.

### Bundled catalog

src/config/default_tools.json is a schema-versioned object with schema_version: 1 and an entries array. It preserves all 12 curated IDs and deterministic source order. Unsupported versions, duplicate IDs, invalid required fields, invalid HTTPS websites, and invalid category identifiers are rejected during application initialization. Bundled records are not editable or deletable through User Programs repository operations.

### Normalized User Programs persistence

Migration 0002_catalog.sql creates:

- catalog_categories(id, display_name, sort_order) — exactly seven seeded stable category keys.
- user_programs(id, name, description, website, category_id, sort_order) — user-owned records only.

The primary key and unique ordering constraint are database-authoritative. The optional category references catalog_categories(id) with foreign-key enforcement enabled on each connection. Program order is persisted via sort_order; removed positions are not renumbered as a side effect.

### Legacy migration v2

When a version-1 database is opened, migration v2 executes as one SQLite transaction. It creates the schema, inserts the fixed category rows, reads the exact legacy library_user_entries JSON value, deserializes it using the prior serde-compatible LibraryEntry field shape, validates every entry and detects duplicate IDs, then imports records in source-array order. It stores the original unmodified JSON under library_user_entries_legacy_v1, removes the old active key, updates the application metadata schema version, sets SQLite user_version, and commits.

A missing legacy key produces an empty User Programs table. Any malformed JSON, duplicate ID, invalid field, backup-key collision, or SQL failure aborts the transaction; the original preference and schema version remain unchanged. The legacy backup is retained and is not automatically deleted.

### Repository ownership

Database::catalog() exposes a concrete CatalogRepository. Its methods list, retrieve, add, and remove User Programs. The UI does not receive a raw SQLite connection and does not execute SQL. Database work occurs at startup or on explicit add/remove actions, never from per-frame rendering. The generic preference API remains for theme and other application preferences, not program records.

### Renderer and interface preservation

PROMPT 04 retains the approved WGPU + egui-prismglass rendering path and all six themes. The central workspace scroll area uses a solid egui scrollbar, which allocates a separate right-side lane instead of drawing over text and program rows. Track and thumb use theme-controlled extreme_bg_color and widget-state fills; the scrollbar uses the existing theme style and does not introduce separate hard-coded palette values.


## 12. Main catalog experience — PROMPT 05

### Search index and filtering

`CatalogSearchIndex` is derived from the currently loaded Suggested and User Programs sources. It stores stable origin-qualified keys and normalized name, description, website, and category-label strings; it does not clone CatalogEntry collections. Unicode lowercase normalization runs when the index is built or when the query changes. The active destination chooses the corresponding index slice. Category filtering is applied in memory and retains index/source order.

The UI stores the raw header query and its normalized form separately. The derived visible key list is refreshed only when the query, active destination, category filter, or catalog contents change. Per-frame UI rendering only resolves borrowed entries from the source vectors; it does not query SQLite or rebuild normalized text.

### Inspector and multi-selection separation

`selected_item_id` remains the Inspector selection. Multi-selection is an independent ordered vector of `CatalogSelectionKey { id, origin }`. `EntryOrigin` has explicit serde kebab-case values `bundled-suggested` and `user-owned`. A key can therefore distinguish identical IDs across the two source collections. The selection is bounded to 128 keys and persisted in `user_preferences.catalog_selection_v1`; it is not a catalog table or an operation queue.

At startup, stored keys are checked against both currently loaded sources. Stale keys and duplicates are pruned in first-seen order. A normalized preference is written only when it differs from the stored value. Search, category, and destination changes do not mutate selection.

### Atomic User Program deletion

When a User Program is selected, Inspector deletion computes the next selection and calls `CatalogRepository::remove_user_program_and_update_preference`. This method uses one SQLite transaction for the row deletion and preference upsert. Any failure rolls the transaction back; the UI commits its in-memory removal only after SQLite confirms success.

### Add Program and review

Add Program writes the optional CategoryId through the existing normalized repository. On success, the in-memory search index is rebuilt, the new item is available for inspection/search/filtering, and no multi-selection is added automatically.

Review Selection borrows currently resolved entries by origin-qualified key and displays their origin/category in persisted order. It permits removal from selection only. Installation remains explicitly unimplemented.
