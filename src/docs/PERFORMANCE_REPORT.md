# SAKUTEI — Prompt 02 Performance Report

**Status:** PARTIALLY IMPLEMENTED — Windows runtime acceptance remains UNVERIFIED  
**Baseline commit:** `b6e47d2cc77a8cafd3b8bd6270e7a561d5084d0f` (Prompt 01 merge to `main`)  
**Scope:** existing native foundation only. No visual redesign, catalog, installer, or later-stage feature work.

## A. Initial repository assessment

The complete tracked source tree, `README.md`, root `AGENTS.md`, all six documents under `src/docs/`, `Cargo.toml`, `Cargo.lock`, the Prompt 01 workflow, and the current application / database / theme source were inspected.

The application is a small existing eframe/egui shell. It opens one SQLite connection during startup, applies migrations only when `user_version` requires them, runs an integrity check, reads the persisted theme once, applies one of six central theme definitions once, then retains the database connection for the app lifetime. No database calls occur in the per-frame UI method.

There are no application-owned worker pools, polling loops, timers, network requests, image previews, or app-level explicit repaint requests. No custom Glow textures or framebuffer resources are created by SAKUTEI. The UI is static in this milestone.

The `system_fonts` eframe feature is enabled. eframe 0.37 uses this provider to enumerate installed fonts on a background thread and look up missing glyphs on demand; the current UI contains Japanese glyphs (`作庭`), so removing the provider without a replacement would change visible text. It is retained pending a controlled A/B measurement.

## B. Baseline measurements

The project owner reports **100.7 MB idle application memory consumption** after building and launching the current application. This value is recorded as the current real-world baseline as supplied.

The metric source, process counter, exact unit convention, OS build, hardware, settling duration, and sampling window were not supplied with that value. It is therefore not relabelled as Private Working Set, Total Working Set, or Private Bytes without evidence.

| Baseline metric | Result |
|---|---:|
| Owner-reported idle consumption | **100.7 MB** |
| Idle Private Working Set P50 / P95 / maximum | UNVERIFIED |
| Idle Total Working Set P50 / P95 / maximum | UNVERIFIED |
| Idle Private Bytes P50 / P95 / maximum | UNVERIFIED |
| Idle normalized CPU average / P95 / maximum | UNVERIFIED |
| Startup to process / first visible window / usable UI | UNVERIFIED |
| GPU memory | UNVERIFIED |
| Typical interaction / preview-heavy use | NOT APPLICABLE — those workloads do not exist yet |

### Previous Windows CI evidence

The latest Prompt 01 Windows x64 workflow run (`46228332772`) completed the following successfully: Cargo.lock verification, formatting, Windows feature-tree check, `cargo check`, unit tests, Clippy with warnings denied, and release build.

The GUI startup attempt did not provide a usable benchmark. The hosted runner returned `OpenGL(PainterError("egui_glow requires opengl 2.0+."))` when starting the executable. This is a runner OpenGL-context limitation; it does not measure memory and is not evidence of a successful application launch on that runner. The owner-reported local run is kept separate from this CI failure.

## C. Performance findings

| Finding | Severity | Evidence | Action |
|---|---|---|---|
| Styled UI strings were rebuilt during each repaint | Medium | `src/app.rs` called `RichText::new` for static strings inside every draw method. In egui, `RichText::new` accepts `Into<String>`; converting a string literal creates owned text, and `WidgetText` stores styled text in an `Arc<RichText>`. | Cache immutable styled labels once per application instance and pass cloned Arcs to widgets. Implemented. |
| eframe system-font fallback starts a background font-enumeration thread | Medium | eframe 0.37 `system_fonts` source starts `SystemFontProvider` on a background thread; this project displays CJK glyphs. | Keep for text correctness. Measure its real cost before considering a replacement. |
| No SAKUTEI repaint timer, polling loop, or worker loop exists | No action required | The application has no explicit `request_repaint`, timer, or worker. eframe calls `App::ui` when a repaint is needed; its native event loop sleeps when no repaint is scheduled. | Preserve event-driven behavior; verify normalized CPU on Windows. |
| SQLite is not used in the frame loop | No action required | One `Database` is created before `run_native` and retained in `SakuteiApp`. Startup-only theme reads and writes do not repeat each frame. | Keep persistent connection and migrations. No ORM or pool. |
| No application-owned Glow textures or caches exist | No action required | The current source creates no custom texture, preview cache, framebuffer, or GPU asset. | Do not remove renderer functionality or alter the UI without a measured issue. |
| Windows GUI memory baseline was not measured by Prompt 01 CI | High | The hosted runner lacks a compatible OpenGL 2.0+ context; the previous workflow exited before collecting the memory counters. | Added a local Windows PID-based measurement script and a Windows compile/test workflow. Local three-launch evidence is still required. |
| Cargo.lock contains duplicate crate names | Low / informational | Duplicates include platform-specific and transitive crates (for example `windows-sys`, `objc2`, `thiserror`, `syn`). Direct app dependencies remain eframe, rusqlite, serde, and serde_json. | Generate target-specific `cargo tree -d` evidence; do not remove transitive dependencies based on lockfile name counts alone. |

## D. Implemented optimization

### Cache immutable UI text

All fixed and theme-dependent styled labels are now built once in `AppTexts::new` and retained as `Arc<RichText>`. Each draw call clones only the Arc reference; it no longer rebuilds the String and styled-text allocation for those labels on each repaint. Theme colors and visible wording/layout remain unchanged.

This removes recurring per-repaint allocation churn. It is not claimed to explain or eliminate the reported 100.7 MB idle footprint; the change must be measured on Windows before any RAM improvement is claimed.

No allocator, thread pool, cache, renderer, database, or runtime dependency was added.

## E. Files changed

- `src/app.rs` — cache immutable UI text to avoid recreating styled strings on each repaint.
- `scripts/performance/measure-windows.ps1` — new PID-based Windows process measurement utility.
- `.github/workflows/prompt-02-validation.yml` — new Windows compile, test, lint, dependency, and PowerShell syntax validation workflow.
- `src/docs/PERFORMANCE_REPORT.md` — this audit and evidence report.
- `src/docs/ROADMAP.md` — align stage order to the owner's approved sequence.
- `README.md` — reflect Prompt 02 as the next milestone.

## F. Dependencies

No direct or transitive dependency was added, removed, or updated. Rust 2024, eframe/egui, explicit Glow, SQLite, serde, serde_json, and Cargo.lock are preserved. WGPU remains absent from the Windows target feature tree.

## G. Before / after comparison

| Metric | Before | After | Target | Status |
|---|---:|---:|---:|---|
| Idle private working set P95 | UNVERIFIED | UNVERIFIED | ≤ 65 MiB | UNVERIFIED |
| Idle total working set | UNVERIFIED | UNVERIFIED | Informational | UNVERIFIED |
| Idle private bytes | UNVERIFIED | UNVERIFIED | Informational | UNVERIFIED |
| Typical private working set | NOT APPLICABLE | NOT APPLICABLE | ≤ 85 MiB | NOT APPLICABLE |
| Preview-heavy private working set | NOT APPLICABLE | NOT APPLICABLE | ≤ 120 MiB | NOT APPLICABLE |
| Idle normalized CPU average | UNVERIFIED | UNVERIFIED | < 1% | UNVERIFIED |
| Startup duration | UNVERIFIED | UNVERIFIED | Report actual | UNVERIFIED |
| Owner-reported idle memory | 100.7 MB | Not yet remeasured | Informational baseline | Pending |

The Windows script writes one CSV sample series and one JSON summary per launch. It reports P50, P95, maximum, and average for each sampled process metric. Run it after three independent release launches; do not combine child processes with the main process.

## H. Stability

The 15-minute resize/minimize/restore/theme-interaction retention test has not been performed. This milestone's UI has no theme selector, catalog selection, preview, or other stateful interaction to exercise. No memory leak is confirmed or ruled out.

## I. Validation

The previous Prompt 01 CI run's compile/test/lint/release results are listed above. The new Prompt 02 workflow performs:

- `cargo fmt --all -- --check`
- `cargo tree --locked --target x86_64-pc-windows-msvc`
- `cargo tree -d --locked --target x86_64-pc-windows-msvc`
- `cargo tree -e features --locked --target x86_64-pc-windows-msvc`
- `cargo check --locked --target x86_64-pc-windows-msvc`
- `cargo test --locked --target x86_64-pc-windows-msvc`
- `cargo clippy --locked --all-targets --target x86_64-pc-windows-msvc -- -D warnings`
- `cargo build --locked --release --target x86_64-pc-windows-msvc`
- PowerShell parser validation for the measurement script.

This report must be updated with the actual result of that workflow after it finishes. Windows runtime measurements remain a separate acceptance gate. The owner-reported baseline stays unchanged until a comparable post-change run is recorded.

## J. Remaining issues

1. Obtain the formal Windows Private Working Set, Total Working Set, and Private Bytes baseline over three independent launches.
2. Measure normalized idle CPU over each 60-second window.
3. Obtain real Windows startup timings and a 15-minute stability trace.
4. Attribute the majority of the 100.7 MB owner-reported footprint using Windows process and GPU diagnostics before attempting larger architectural changes.
5. Keep the system-font fallback until its CJK behavior and measured resource cost can be compared with a visually equivalent alternative.

## K. Final acceptance

| Area | Status |
|---|---|
| Architecture / required technologies | PASS — preserved by source inspection |
| Build | Pending Prompt 02 Windows workflow |
| Tests | Pending Prompt 02 Windows workflow |
| Memory | UNVERIFIED — three-run Windows P95 not yet collected |
| CPU | UNVERIFIED — Windows samples not yet collected |
| Stability | UNVERIFIED — 15-minute test not run |
| Windows compatibility | PARTIALLY VERIFIED — Windows x64 compile pipeline passed previously; hosted GUI startup lacked OpenGL 2.0+ |

**Overall:** PARTIALLY PASSED. Source-level allocation churn has been removed and reproducible Windows measurement tooling has been added. The 65 MiB memory and 1% CPU acceptance targets are not claimed as passed.

Prompt 03 source implementation is present on its review branch. Owner visual review is still required before the next milestone.


## Prompt 03 visual-system impact

The visual redesign uses vector painting for the brand mark and editorial landscape motif. It adds no image assets, font packages, renderer, or runtime dependency. Theme palettes are static registry data; changing a theme applies the selected style and performs one SQLite preference write. Static labels are reused through a finite UI-thread `Arc<RichText>` cache keyed by text, size, emphasis, and semantic color. Static decoration does not schedule continuous repaints.

No post-redesign Windows memory or CPU measurement is recorded here. The owner-reported 100.7 MB idle baseline remains the comparison point; the Prompt 02 targets and Prompt 03 regression acceptance are not claimed as achieved.


## PROMPT 03.5 stabilization addendum

- Rendering iterates borrowed slices of bundled or user entries instead of cloning the full selected collection each frame.
- The inspector borrows the selected `LibraryEntry`; it only creates an owned URL string when the user activates the website action.
- Program removal uses a single removed-record value for rollback rather than cloning the full user collection.
- User Programs continue to use SQLite preference key `library_user_entries` and the unchanged serde representation.
- Profile management is no longer active application functionality. Existing external profile files are left untouched.
- No Windows runtime profiler execution or controlled memory capture was available during this source-only stabilization pass. Private Working Set, total Working Set, and Private Bytes remain **UNVERIFIED**; no memory improvement is claimed.
- GPU visual regression screenshots and interactive Windows runtime checks remain **UNVERIFIED**. Renderer initialization, WGPU feature selection, PrismGlass installation, and six-theme definitions were preserved in source, but source inspection is not a substitute for runtime visual verification.
