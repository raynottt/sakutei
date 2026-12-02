<!-- SAKUTEI — 作庭 | SORA repository identity -->

<div align="center">

<img src="docs/badges/sakutei.svg" alt="SAKUTEI — 作庭" width="420" />

### Create your own digital landscape.

**Discover · Choose · Personalize**

<p>
  <img src="docs/badges/rust.svg" alt="Rust 2024" />
  <img src="docs/badges/egui.svg" alt="egui" />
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

> **Project status:** The native foundation, six-theme Liquid Glass design system, SQLite catalog, searchable/category-filtered collections, and persistent multi-program selection are implemented. The current catalog supports inspection and selection review only; upstream research, compatibility evaluation, and installation integrations remain later stages.

## The idea

**SAKUTEI (作庭)** takes its name from the art of creating and arranging a garden. A garden takes shape through deliberate choices: selecting elements, understanding how they coexist, and arranging them into a coherent whole.

SAKUTEI brings that philosophy to Windows personalization. It is a native Windows Personalization Studio for discovering, selecting, installing, and maintaining desktop customization applications and visual resources.

**The user remains the designer.** SAKUTEI presents choices, explains what they do, detects supported existing installations, and performs only the operations the user explicitly selects.

## Two destinations. Your desktop.

SAKUTEI has exactly two top-level destinations:

1. **Suggested** — the 12 owner-curated program references loaded from the versioned bundled catalog.
2. **User Programs** — program references personally added by the user and stored in normalized SQLite tables.

Categories are optional metadata for in-page filtering and search, never sidebar destinations. Search and category filters apply to the active destination; they do not alter or clear selected programs. Suggested data remains bundled and is not copied into the user's database. Desktop profile management is outside the approved product scope; legacy profile files are left untouched and are not loaded.

## Catalog data architecture

The catalog domain distinguishes BundledSuggested from UserOwned entries. The bundled configuration uses schema version 1 and preserves the 12 curated IDs. User Programs are stored in the normalized user_programs SQLite table; migration v2 imports the earlier library_user_entries JSON preference transactionally and preserves its exact serialized value under library_user_entries_legacy_v1. Seven fixed category IDs are optional metadata, not navigation. Multi-selection is persisted separately under catalog_selection_v1 as an ordered list of stable (origin, ID) keys and reconciled against current records at startup. A website is only a reference and does not certify publisher identity or source authenticity.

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
| Renderer | WGPU (egui-prismglass backdrop) |
| Local database | SQLite |
| Platform | Native Windows |

The project is intentionally Rust-first. Tauri, Electron, and WebView are outside the approved stack. The existing WGPU path is used for native glass backdrop rendering.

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
- **Prompt 03.5 — Codebase Stabilization:** active navigation and application state are limited to Suggested and User Programs; profile functionality is out of scope.
- **Prompt 04 — Catalog Domain & SQLite Architecture:** versioned bundled catalog, typed domain model, normalized User Programs persistence, and transactional legacy-data migration are implemented in source.
- **Prompt 05 — Main Catalog Experience:** active-destination Unicode-aware search, seven category filters plus User Programs Uncategorized, independent row checkboxes, origin-qualified persistent selection, and a review dialog are implemented. Installation is intentionally not available. Windows runtime, accessibility, and visual review remain owner acceptance gates.

Launch the component showcase with `cargo run -- --design-preview`. The preview includes a six-theme swatch gallery and illustrative component fixtures only. The main application uses a single-list collection with a versioned bundled Suggested catalog and normalized SQLite User Programs. Search and filters operate on an in-memory derived index; selection is reviewed locally and is not an installation request.

A successful compilation alone does not establish Windows runtime, visual, accessibility, or performance acceptance. See [Roadmap](src/docs/ROADMAP.md), [Design System](src/docs/DESIGN_SYSTEM.md), and the [Performance Report](src/docs/PERFORMANCE_REPORT.md).

## License

Original SAKUTEI code and documentation are licensed under the [MIT License](LICENSE). Third-party applications, screenshots, fonts, and visual assets retain their own licenses and terms. The SAKUTEI license does not relicense upstream projects.

---

<div align="center">

**作庭 — Create your own digital landscape.**

*Choose with intention. Compose with care.*

</div>
