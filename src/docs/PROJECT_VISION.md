# SAKUTEI — Project Vision

> **作庭 · Create your own digital landscape.**

## 1. Purpose

SAKUTEI is a native Windows Personalization Studio. It helps people discover, select, install, inspect, and maintain software and resources that shape their Windows environment.

The garden metaphor is intentional: SAKUTEI provides a curated set of tools; the user decides what belongs in their own digital landscape.

## 2. Product principles

1. **User authorship.** Users explicitly choose every component. SAKUTEI never silently chooses between competing alternatives.
2. **One continuous collection.** The primary experience is one searchable list. Curated starting points come from a bundled configuration; users can add their own entries. The left rail is Quick Access, not a category tree.
3. **Local-first.** Keep the catalog state, preferences, operation history, and resource metadata locally. Network access is only used when the user requests discovery, verification, or installation.
4. **Native and focused.** A Windows desktop application built with Rust, egui, and the existing WGPU rendering path.
5. **Safe by default.** Prefer official upstream releases and vendor sources, verify provenance where possible, explain changes, and preserve user data.
6. **Honest status.** Distinguish verified facts, inferred compatibility, and unknown information. Never invent versions, checksums, signatures, or installation outcomes.
7. **Craft over decoration.** A distinctive Japanese Editorial / Visual Atelier identity must remain readable, compact, and useful.

## 3. Intended experience

A user opens SAKUTEI and sees one continuous list of tools and resources. The left rail surfaces curated starting points and the user's own additions; selecting an entry opens its contextual inspector. When audited installation support is available, users can explicitly select items, review the exact operations, and start the queue. SAKUTEI checks whether each item is already present, explains dependencies and required privileges, performs only approved actions, then verifies the resulting state.

Existing supported configurations should be discoverable and importable without overwriting them. Before changing a configuration, create a recoverable backup and explain what will change.

## 4. Initial catalog areas

- Desktop environments and shell experiences
- Dynamic Island-style desktop components
- Taskbar customization and Windows tweaks
- Widgets
- Explorer and context-menu extensions
- Appearance: wallpapers, cursors, themes, visual resources
- Ambient lighting and hardware integrations

Initial research targets include Seelen UI, Crest Dynamic Island, Oyenza Studio Dynamic Island, Windhawk and selected mods, Snowhush, uWidgets, Nilesoft Shell, Skydimo, and HyperHDR. Their availability, licensing, installation methods, and compatibility must be audited before implementation.

## 5. Non-goals

SAKUTEI is not:
- a generic Windows optimizer or debloater;
- a game/mod archive or general-purpose file library;
- a package manager replacement;
- an arbitrary script runner;
- an automatic desktop-layout decision engine.

A user-maintained list of app references is part of the product. Full desktop profiles and automatic configuration snapshots remain deferred until there is a concrete, recoverable data model for the Windows changes they represent.

## 6. Success criteria

- Users understand what each catalog item does and where it comes from.
- Selection is explicit and reversible before execution.
- Installation status is verified rather than assumed.
- Existing installations are detected where technically possible.
- Configuration changes are backed up and never silently overwritten.
- The interface remains responsive during network and installation work.
- Memory targets are measured on representative Windows systems, not merely claimed.

## 7. Product identity

**Name:** SAKUTEI (作庭)  
**Meaning:** the art of creating and arranging a garden.  
**Tagline:** Create your own digital landscape.  
**Visual direction:** Visual Atelier × Japanese Editorial. Avoid clichés and avoid borrowing SHIORI's visual identity.
