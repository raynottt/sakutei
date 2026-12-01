<!-- SAKUTEI — 作庭 | SORA repository identity -->

<div align="center">

<img src="docs/badges/sakutei.svg" alt="SAKUTEI — 作庭" width="420" />

### Create your own digital landscape.

**Discover · Choose · Personalize**

<p>
  <img src="docs/badges/rust.svg" alt="Rust 2024" />
  <img src="docs/badges/egui.svg" alt="egui" />
  <img src="docs/badges/glow.svg" alt="Glow renderer" />
  <img src="docs/badges/sqlite.svg" alt="SQLite" />
</p>
<p>
  <img src="docs/badges/windows.svg" alt="Windows" />
  <img src="docs/badges/local-first.svg" alt="Local-first" />
  <img src="docs/badges/sora.svg" alt="SORA identity" />
  <img src="docs/badges/mit.svg" alt="MIT license" />
</p>
<p>
  <img src="docs/badges/development.svg" alt="In development" />
  <img src="docs/badges/memory.svg" alt="Idle memory target" />
</p>

**Japanese Editorial · Visual Atelier · Native Rust**

*A considered space for shaping your Windows desktop.*

</div>

---

> **Project status:** The native foundation and initial performance optimization are in place. The complete visual redesign establishes the application shell and design system; catalog and integration functionality remain later, separately approved stages.

## The idea

**SAKUTEI (作庭)** takes its name from the art of creating and arranging a garden. A garden takes shape through deliberate choices: selecting elements, understanding how they coexist, and arranging them into a coherent whole.

SAKUTEI brings that philosophy to Windows personalization. It is a native Windows Personalization Studio for discovering, selecting, installing, and maintaining desktop customization applications and visual resources.

**The user remains the designer.** SAKUTEI presents choices, explains what they do, detects supported existing installations, and performs only the operations the user explicitly selects.

## One catalog. Your choices.

The central experience is one continuous, visual list:

1. Browse curated starting points loaded from the bundled configuration.
2. Add your own app references; they are stored locally.
3. Search and inspect descriptions, source links, and compatibility status.
4. Keep Quick Access focused on suggested and personally added tools; no category tree fragments the main list.
3. Select desired components with explicit checkboxes.
4. Review dependencies, conflicts, privileges, and planned operations.
5. Install through a visible, cancellable queue.
6. Verify results and protect existing configurations.

Initial research targets include **Seelen UI**, **Crest Dynamic Island**, **Oyenza Studio**, **Windhawk**, **Snowhush**, **uWidgets**, **Nilesoft Shell**, **Skydimo**, and **HyperHDR**, alongside wallpapers, cursors, and Windows themes. These are research targets, not a claim that every integration is implemented or supported.

## Product principles

| Principle | What it means |
|---|---|
| **User authorship** | Users choose every component; no silent selection between alternatives. |
| **Visual discovery** | Real previews and clear descriptions, not opaque package rows. |
| **Transparency** | Sources, operations, privileges, and results remain visible. |
| **Respect for existing setups** | Detect installations; back up before configuration changes. |
| **Local-first** | Preferences, catalog state, and operation history are stored locally. |
| **Safe by default** | Official sources, bounded operations, least privilege, honest verification. |

## Visual identity

**Visual Atelier × Japanese Editorial.** Expressive previews, deliberate typography, a composed grid, refined surfaces, and a compact working layout.

Six official **SAKUTEI application UI themes**:

| Theme | Japanese | Character | Mode |
|---|---|---|---|
| **SORA** | 空 | Deep sky blue, calm and technical | Dark |
| **MATCHA** | 抹茶 | Botanical green, fresh | Light |
| **FUJI** | 藤 | Wisteria and lavender, artistic | Light |
| **HINOKI** | 檜 | Warm wood and amber, tactile | Dark |
| **SUIREN** | 睡蓮 | Aquatic teal, atmospheric | Dark |
| **KOHAKU** | 琥珀 | Warm paper and muted gold | Light |

SORA is the recommended initial default. MATCHA is a light botanical theme. Normal text, status, focus, and strong-boundary combinations are checked against WCAG contrast thresholds. These themes style the SAKUTEI interface; they are not Windows theme packs. See [Design System](src/docs/DESIGN_SYSTEM.md).

## Technology

| Layer | Choice |
|---|---|
| Language | Rust 2024 |
| Desktop framework / UI | eframe / egui |
| Renderer | Glow (OpenGL) |
| Local database | SQLite |
| Platform | Native Windows |

The project is intentionally Rust-first. Tauri, Electron, WebView, and WGPU are outside the approved stack.

## Performance targets

| Scenario | Initial target |
|---|---:|
| Idle private working set | **≤ 65 MiB** |
| Typical interactive use | **≤ 85 MiB** |
| Peak with several selections and previews | **≤ 120 MiB** |

These are targets, not measured results or guarantees. The project must publish reproducible measurements with OS, build profile, workload, and measurement method before claiming compliance.

## Safety commitments

- Prefer official vendor sources and official GitHub Releases.
- Verify signatures and checksums when authoritative values are published; never invent them.
- Never execute arbitrary scripts supplied by catalog metadata.
- Run unprivileged by default; request UAC only for narrowly scoped operations that require it.
- Detect existing installations before installing or updating.
- Back up configuration before edits; never silently overwrite user data.
- Treat successful process exit as insufficient proof of successful installation.

## Project documentation

The six project documents under `src/docs/` are the working source of truth:

| Document | Purpose |
|---|---|
| [Project Vision](src/docs/PROJECT_VISION.md) | Product philosophy, principles, and non-goals |
| [Roadmap](src/docs/ROADMAP.md) | Staged development plan and exit criteria |
| [Architecture](src/docs/ARCHITECTURE.md) | Stack, modules, SQLite, security, performance |
| [Design System](src/docs/DESIGN_SYSTEM.md) | Six themes, semantic colors, visual rules |
| [Product Scope](src/docs/PRODUCT_SCOPE.md) | Catalog behavior, selection, integrations |
| [Agent Guidelines](src/docs/AGENT_GUIDELINES.md) | Rules and required workflow for coding agents |

Also see [Contributing](CONTRIBUTING.md), [Security](SECURITY.md), [Code of Conduct](CODE_OF_CONDUCT.md), and [Changelog](CHANGELOG.md).

## Development status

- **Prompt 01 — Native Rust Foundation:** implemented.
- **Prompt 02 — Performance Engineering & Memory Optimization:** source-level allocation optimization implemented. The owner-reported idle memory baseline is 100.7 MB; formal Windows process-counter acceptance remains unverified.
- **Prompt 03 — Complete Visual Redesign & Design System:** the six-theme semantic system, responsive application shell, component styles, and design preview are implemented. Visual and Windows runtime acceptance remain subject to project-owner review.

Launch the component showcase with `cargo run -- --design-preview`. The preview includes a six-theme swatch gallery and illustrative component fixtures only. The main application uses a single-list collection with config-backed suggestions and locally saved user entries; these are references, not installation integrations.

A successful compilation alone does not establish Windows runtime, visual, accessibility, or performance acceptance. See [Roadmap](src/docs/ROADMAP.md), [Design System](src/docs/DESIGN_SYSTEM.md), and the [Performance Report](src/docs/PERFORMANCE_REPORT.md).

## License

Original SAKUTEI code and documentation are licensed under the [MIT License](LICENSE). Third-party applications, screenshots, fonts, and visual assets retain their own licenses and terms. The SAKUTEI license does not relicense upstream projects.

---

<div align="center">

**作庭 — Create your own digital landscape.**

*Choose with intention. Compose with care.*

</div>
