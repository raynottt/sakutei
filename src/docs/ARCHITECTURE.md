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
- **app/state.rs:** application state, active destination, selected program, theme and transient dialog/preview state.
- **app/shell.rs:** native eframe shell, top-level panel composition, window controls and resize handling.
- **app/navigation.rs:** the two approved destinations and navigation interactions.
- **app/library_view.rs:** Suggested/User Programs lists and compact horizontal program rows.
- **app/inspector.rs:** selected program details and contextual actions; selected records are borrowed during rendering.
- **app/dialogs.rs:** manual program creation, validation and persistence interaction.
- **app/design_preview.rs:** development-only component and six-theme showcase.
- **library:** bundled suggested app references and locally persisted user additions.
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

SQLite is the source of truth for structured application state:
- catalog metadata and source references;
- user preferences and selected theme;
- installed-state snapshots and detection timestamps;
- operation queue/history and verification outcomes;
- resource metadata and preview references;
- configuration backup metadata.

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

### Renderer architecture decision (ADR — pending owner approval)

The original product specification called for Glow/OpenGL, while the shipped implementation and current dependency configuration use WGPU. This discrepancy is unresolved. PROMPT 03.5 does not migrate either direction: WGPU and PrismGlass remain in place. Any future renderer migration requires a separate explicit decision and project-owner approval.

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
