# SAKUTEI — Project Vision

> **作庭 · Create your own digital landscape.**

## 1. Purpose

SAKUTEI is a native Windows Personalization Studio. It helps people discover, select, inspect, and eventually install and maintain software and resources that shape their Windows environment.

The garden metaphor is intentional: SAKUTEI provides a curated set of tools; the user decides what belongs in their own digital landscape.

## 2. Product principles

1. **User authorship.** Users explicitly choose every component. SAKUTEI never silently chooses between competing alternatives.
2. **Two clear destinations.** Suggested contains owner-curated program references; User Programs contains locally owned entries. Program names and categories are never top-level navigation items.
3. **Local-first.** User-owned program data and preferences remain in local SQLite. Network access is reserved for later, explicit discovery, verification, or installation workflows.
4. **Native and focused.** A Windows desktop application built with Rust, egui, and the approved WGPU rendering path.
5. **Safe by default.** Prefer official upstream releases and vendor sources, verify provenance where possible, explain changes, and preserve user data.
6. **Honest status.** Distinguish verified facts, inferred compatibility, and unknown information. Never invent versions, checksums, signatures, publisher identities, or installation outcomes.
7. **Craft over decoration.** A distinctive Japanese Editorial / Visual Atelier identity must remain readable, compact, and useful.

## 3. Intended experience

A user opens SAKUTEI and chooses one of two destinations: Suggested or User Programs. Selecting a program opens its contextual Inspector. Suggested records come from the versioned bundled catalog and are not copied into the user's database. User-owned records are persisted in normalized SQLite tables. The user's program list remains separate from curated references.

Categories are optional catalog metadata for future search and filtering; they are not navigation destinations. The website field is a reference only and does not establish an official publisher, verified source, license, compatibility, or installation support.

Installation, applying system changes, release discovery, and compatibility verification remain later capabilities. Existing supported configurations must never be overwritten without explicit consent and a recoverable backup.

## 4. Initial catalog areas

- Desktop environments and shell experiences
- Dynamic Island-style desktop components
- Taskbar customization and Windows tweaks
- Widgets
- Explorer and context-menu extensions
- Appearance: wallpapers, cursors, themes, visual resources
- Ambient lighting and hardware integrations

The bundled Suggested list is a curated set of 12 references. Availability, licensing, installation methods, and compatibility remain unverified until researched against authoritative upstream sources.

## 5. Non-goals

SAKUTEI is not:
- a generic Windows optimizer or debloater;
- a game/mod archive or general-purpose file library;
- a package manager replacement;
- an arbitrary script runner;
- an automatic desktop-layout decision engine;
- a desktop-profile manager.

The application has exactly two top-level destinations: Suggested and User Programs. Legacy profile files, if present, remain untouched and are not loaded by the active application.

## 6. Success criteria

- Users understand what each catalog item does and where its information comes from.
- Selection is explicit and reversible before execution.
- Installation status is verified rather than assumed.
- Existing installations are detected where technically possible.
- Configuration changes are backed up and never silently overwritten.
- The interface remains responsive during network and installation work.
- Memory targets are measured on representative Windows systems, not merely claimed.
- Existing User Programs survive schema upgrades without loss or silent alteration.

## 7. Product identity

**Name:** SAKUTEI (作庭)  
**Meaning:** the art of creating and arranging a garden.  
**Tagline:** Create your own digital landscape.  
**Visual direction:** Visual Atelier × Japanese Editorial. Avoid clichés and avoid borrowing SHIORI's visual identity.
