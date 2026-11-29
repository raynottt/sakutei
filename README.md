<!-- SAKUTEI — 作庭 -->

<div align="center">

<img src="docs/badges/sakutei.svg" alt="SAKUTEI — Create your own digital landscape" width="420" />

### Create your own digital landscape.

**Discover. Choose. Personalize.**

<p>
  <img src="docs/badges/rust.svg" alt="Rust" />
  <img src="docs/badges/egui.svg" alt="egui" />
  <img src="docs/badges/glow.svg" alt="OpenGL glow renderer" />
  <img src="docs/badges/sqlite.svg" alt="SQLite" />
</p>
<p>
  <img src="docs/badges/windows.svg" alt="Windows 10 and 11" />
  <img src="docs/badges/local-first.svg" alt="Local first" />
  <img src="docs/badges/sora.svg" alt="Sora design system" />
  <img src="docs/badges/mit.svg" alt="MIT license" />
</p>
<p>
  <img src="docs/badges/development.svg" alt="In development" />
  <img src="docs/badges/memory.svg" alt="Performance targets" />
</p>

**Japanese Editorial · Visual Atelier · Native Rust**

*A considered space for shaping the Windows desktop.*

</div>

---

> **Project status:** SAKUTEI is in its foundation and design stage. The documentation defines the intended product and engineering constraints; a documented capability must not be treated as implemented until it exists in a verified release.

## Vision

SAKUTEI takes its name from **作庭 (sakutei)** — the art and practice of creating a garden. A garden is not assembled by adding everything available. It takes shape through deliberate choices: selecting elements, understanding how they coexist, and arranging them into a coherent whole.

SAKUTEI brings that idea to the Windows desktop.

It is a native Windows Personalization Studio for discovering, selecting, installing, and configuring desktop customization applications and visual resources. Users can bring together tools such as desktop environments, Dynamic Island components, taskbar modifications, widgets, cursors, wallpapers, and ambient-lighting software through one clear catalog.

**The user remains the designer.** SAKUTEI presents available choices, explains what they do, detects what is already installed, and performs only the operations the user selects.

## What is SAKUTEI?

SAKUTEI is a visual catalog and installation companion for Windows personalization.

Its central experience is one main catalog page:

1. Discover applications and visual resources.
2. Search and filter by category.
3. Inspect screenshots, descriptions, sources, and compatibility notes.
4. Select the components to install.
5. Review the selected operations and any known conflicts.
6. Install through a visible, cancellable operation queue where safe.
7. Detect existing installations and offer supported configuration actions.

The catalog should feel like a **Visual Atelier** shaped by **Japanese Editorial** design: expressive previews, careful typography, a strong grid, and a compact working layout.

SAKUTEI is not intended to become a generic Windows optimizer, unrestricted script runner, desktop shell replacement, or profile-management platform.

## Product principles

| Principle | Meaning |
|---|---|
| **Personal choice** | The user explicitly chooses what to install and configure. |
| **Visual discovery** | Real previews and clear descriptions matter more than opaque package rows. |
| **Composition** | Independent tools can be selected together, with known dependencies and conflicts explained. |
| **Transparency** | Every installation source, operation, and result is visible. |
| **Respect for existing setups** | Detect existing applications and preserve user configuration. |
| **Local ownership** | The catalog, preferences, and operation history work locally. |
| **Performance first** | Startup, idle memory, cache sizes, and worker counts are engineering requirements. |

## The catalog

The initial catalog is planned around these areas:

| Category | Examples |
|---|---|
| **Desktop Environment** | Seelen UI |
| **Dynamic Island** | Crest Dynamic Island, Oyenza Studio |
| **Taskbar & Tweaks** | Windhawk and curated modifications |
| **Widgets & Desktop Components** | Snowhush, uWidgets |
| **Explorer & Context Menu** | Nilesoft Shell |
| **Appearance** | Wallpapers, cursor packs, Windows themes |
| **Ambient Lighting** | Skydimo, HyperHDR |

The catalog is data-driven. Each entry must declare its official source, installation method, detection strategy, supported configuration actions, compatibility notes, and verification approach. Availability and implementation status are tracked separately.

SAKUTEI must not bundle third-party applications merely because it can install them. Where permitted, it retrieves official releases or invokes supported package sources at the user's request. Upstream licenses remain applicable.

## The SAKUTEI visual identity

**Visual Atelier × Japanese Editorial**

SAKUTEI is intentionally more expressive than a conventional system utility. It uses editorial composition, visual previews, balanced asymmetry, restrained geometry, and carefully selected color.

The Japanese influence should be present in the design discipline—not in decorative clichés.

### Six official interface themes

| Theme | Japanese | Character | Mode |
|---|---|---|---|
| **SORA** | 空 | Deep sky blue, calm and technical | Dark |
| **MATCHA** | 抹茶 | Botanical green, organic and grounded | Dark |
| **FUJI** | 藤 | Wisteria and lavender, artistic | Light |
| **HINOKI** | 檜 | Warm wood and natural amber | Dark |
| **SUIREN** | 睡蓮 | Aquatic teal, fresh and atmospheric | Dark |
| **KOHAKU** | 琥珀 | Amber, warm paper, muted gold | Light |

Theme definitions are centralized and semantic. Switching themes must not reload catalog data or recreate the application.

SORA is the initial default theme. The other five are equally first-class themes, not recolors of a single accent.

See [Theme System](src/docs/THEME_SYSTEM.md).

## Technical direction

SAKUTEI is designed as a native Rust desktop application.

| Layer | Technology | Responsibility |
|---|---|---|
| Language | Rust 2024 | Application and domain logic |
| Desktop framework | eframe | Native window and application lifecycle |
| UI | egui | Immediate-mode desktop interface |
| Renderer | glow / OpenGL | Explicit native rendering backend |
| Database | SQLite | Persistent catalog metadata and application state |
| Serialization | serde | Structured data and settings |
| Platform | Windows 10 / 11 x64 | Primary desktop target |

The intended architecture is a modular monolith. Domain and application logic must remain independent from egui. UI rendering must not perform SQL, filesystem traversal, image decoding, downloads, or process execution.

The resolved dependency graph must be checked to ensure that glow is selected and WGPU is not pulled in unintentionally.

See [Architecture](src/docs/ARCHITECTURE.md).

## Performance is a product requirement

SAKUTEI has explicit memory acceptance targets:

| Scenario | Target |
|---|---:|
| Idle after startup and settling | **≤ 65 MiB** |
| Typical catalog use | **≤ 85 MiB** |
| Several selected components and loaded previews | **≤ 120 MiB** |

These are engineering targets, not measured results or guarantees for every device. The primary metric is Windows private working set; total working set and private committed bytes must be reported separately.

The implementation is expected to use lazy image loading, bounded thumbnail and texture caches, bounded worker queues, minimal idle activity, paginated database reads, and no expensive work in the UI frame loop.

See [Performance & Security](src/docs/PERFORMANCE_AND_SECURITY.md).

## Safety and integration

SAKUTEI follows an explicit, reviewable operation model:

- Prefer official vendor sources and official GitHub Releases.
- Use package managers only through supported, documented interfaces.
- Verify checksums and digital signatures when publishers provide verifiable values.
- Never invent verification data or claim an unsigned download is verified.
- Pass process arguments directly; never concatenate untrusted data into shell commands.
- Run with ordinary user privileges and request UAC only for a narrowly scoped operation that genuinely requires it.
- Detect existing installations using exact identifiers and supported evidence.
- Back up existing configuration before changing it.
- Never silently overwrite a user's settings.
- Explain known incompatibilities before the user starts an installation.

No catalog entry may execute arbitrary commands supplied by remote metadata.

See [Installation & Integrations](src/docs/INSTALLATION_AND_INTEGRATIONS.md) and [Performance & Security](src/docs/PERFORMANCE_AND_SECURITY.md).

## Documentation

| Document | Description |
|---|---|
| [Product Specification](src/docs/PRODUCT_SPEC.md) | Product scope, main experience, catalog model, and non-goals |
| [Architecture](src/docs/ARCHITECTURE.md) | Modules, boundaries, lifecycle, and technology decisions |
| [Roadmap](src/docs/ROADMAP.md) | Staged implementation plan and acceptance criteria |
| [Theme System](src/docs/THEME_SYSTEM.md) | Six themes, semantic tokens, and visual rules |
| [Installation & Integrations](src/docs/INSTALLATION_AND_INTEGRATIONS.md) | Catalog adapters, discovery, installation, and configuration |
| [Performance & Security](src/docs/PERFORMANCE_AND_SECURITY.md) | Memory budgets, safe execution, recovery, and validation |

Additional project policies: [Security](SECURITY.md), [Privacy](PRIVACY.md), [Accessibility](ACCESSIBILITY.md), [Contributing](CONTRIBUTING.md), and [Third-party notices](THIRD_PARTY_NOTICES.md).

## Current status

The repository begins with product, architecture, design, and engineering documentation. It does not yet claim a working application, installer, integration adapter, or measured memory result.

Implementation should begin with the native application foundation only after the repository and toolchain prerequisites are available. Follow the milestones in the [Roadmap](src/docs/ROADMAP.md); do not skip ahead.

## Build status

Build instructions will be added with the first verified native application foundation. Until then, there is no executable build to run.

## License

SAKUTEI's original source code and project-authored documentation are licensed under the **MIT License**. See [LICENSE](LICENSE).

Third-party applications, assets, screenshots, fonts, and other resources retain their own licenses and terms. The SAKUTEI license does not relicense upstream projects.

---

<div align="center">

<img src="docs/badges/sakutei.svg" alt="SAKUTEI" width="220" />

**作庭 — Create your own digital landscape.**

*Choose with intention. Compose with care.*

</div>
