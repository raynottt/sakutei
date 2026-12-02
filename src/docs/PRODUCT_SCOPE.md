# SAKUTEI — Product Scope and Catalog Rules

## 1. Primary workflow

1. Choose one of the two destinations: Suggested or User Programs.
2. Search the active destination and optionally narrow the current list by category.
3. Open a row to inspect its details; use its separate checkbox to add/remove the program from multi-selection.
4. Add or remove personal program references in User Programs.
5. Review the ordered selection and remove individual entries as needed.

This milestone ends at selection review. It does not create an operation queue, install software, or claim compatibility. The user chooses between alternatives. Never automatically select a competing product or silently resolve a subjective choice.

## 2. Catalog item requirements

Every item should have, where known:
- stable internal ID and display name;
- concise purpose and category;
- official project/vendor URL and release URL;
- license and redistribution notes;
- supported Windows versions and architectures;
- latest verified version and verification timestamp;
- installation/update/uninstall approach;
- dependencies and conflicts;
- privilege requirements;
- detection strategy;
- configuration discovery/import support;
- signature/checksum availability;
- known limitations and evidence links.

Unknown fields must be labelled unknown or not yet researched. Do not fill gaps with guesses.

## 3. Initial research list

- Seelen UI
- Crest Dynamic Island
- Oyenza Studio Dynamic Island
- Windhawk and individually reviewed mods
- Snowhush
- uWidgets
- Nilesoft Shell
- Skydimo
- HyperHDR
- Wallpapers, cursors, Windows themes, and other visual resources

This list is a research scope, not a promise that every item will be supported. Each integration must pass source, license, safety, compatibility, and maintenance review.

## 4. Selection and queue rules

- Checkboxes are explicit user intent.
- Show selected count and exact item names before execution.
- Explain required dependencies and conflicts before confirmation.
- Do not auto-install optional dependencies.
- Detect already-installed items and offer skip/update/repair only when those actions are supported and clearly described.
- Cancellation must stop future work and safely interrupt current work where possible.
- Keep per-item progress and final outcome visible.

## 5. Existing installations and user data

- Detect existing installations before attempting installation.
- Never overwrite an existing configuration without explicit consent.
- Offer import only when the format and location are understood.
- Back up before edits and provide restore guidance.
- Do not claim an automatic rollback if an upstream installer does not support it.

## 6. Resource and licensing rules

- Prefer linking to and downloading from the original author or vendor.
- Do not re-host or bundle third-party assets unless their license explicitly permits it.
- Preserve attribution and license notices.
- Preview assets without applying them.
- Explain when a resource changes system-wide appearance or behavior.

## 7. UI boundaries

The application has exactly two top-level destinations:
- **Suggested:** the 12 owner-curated records decoded from schema-versioned src/config/default_tools.json.
- **User Programs:** user-owned records loaded from the normalized SQLite user_programs table.

Individual program names and catalog categories must never become top-level navigation items. Suggested records are not duplicated into the user database and cannot be edited or deleted via User Programs operations. The Inspector is contextual and reflects the selected program. Desktop profile management is outside the approved product scope. Legacy profile files, if present, are not loaded, modified, or deleted by the application.

## 8. Definition of done for an integration

An integration is not complete until source provenance, license, compatibility, installation behavior, detection, verification, failure handling, and user-data safety are documented and tested.


## 9. Catalog persistence boundaries — PROMPT 04

The shared CatalogEntry model explicitly records whether an entry is BundledSuggested or UserOwned. Bundled records remain in the versioned JSON resource; User Programs are stored as individual normalized SQLite rows. The old library_user_entries preference is a one-time migration source only. Migration v2 imports it transactionally and preserves the exact serialized value as library_user_entries_legacy_v1.

The fixed seven-category taxonomy is optional metadata. Categories are not navigation destinations and no user-defined category management is part of this stage. A missing category is valid. Website values are references only and are not proof of an official or verified source.

Validation constraints: name is required and at most 64 characters; description may be empty and is normalized to the existing default in the add flow, with a maximum of 180 characters; website is optional HTTPS up to 512 characters; IDs are non-empty and database-unique. Category references, when present, must belong to the approved taxonomy.


## 10. Main catalog interaction — PROMPT 05

### Search and filtering

The header search applies only to the active destination. It matches program name, description, optional website reference, and optional category display name. Matching is trimmed, Unicode-aware, and case-insensitive. Clearing the query restores the current destination/category result set. The query survives theme and destination changes.

The central filter row contains All plus CategoryId::ALL in canonical order. User Programs additionally exposes Uncategorized, which matches only records with no category. Search and category filters combine as an intersection; filtering is entirely client-side and preserves source order.

### Row responsibilities

The existing horizontal row remains the interaction surface. Its checkbox toggles multi-program selection; the rest of the row opens the Inspector. These hit targets do not overlap. Inspector selection remains separate from multi-selection. Suggested records are read-only; user records retain Add/Remove management.

### Persistent multi-selection

The ordered selection is stored in SQLite user_preferences under catalog_selection_v1. Each key has a stable program ID and an explicit serialized origin (bundled-suggested or user-owned). The selection is bounded to 128 records. The order is insertion order.

At startup, selection keys are reconciled against the current bundled and user-owned collections. Stale and duplicate keys are removed, preserving the first occurrence and original order; the normalized value is saved only when it differs from the stored value. A read/write failure is reported rather than silently claiming the selection was saved. Filters and destination changes never clear valid selection.

Deleting a User Program and clearing its selection key share one SQLite transaction. If either the delete or preference write fails, both database changes roll back and the UI retains the previous in-memory state.

### Review and installation boundary

The bottom operation area displays the selected count and opens a compact Review Selection dialog. Review shows name, origin, category when available, and removal controls in selection order. Missing records caused by a failed startup reconciliation remain visible as unavailable until removed. No Install control, operation queue, progress UI, or installer process is part of PROMPT 05.

### Add Program and Inspector

Add Program offers Uncategorized and the seven CategoryId values from the central taxonomy. The new record is persisted through the existing SQLite repository and is immediately added to the search index. Adding a program does not add it to multi-selection.

Inspector displays origin, category, website, version status, compatibility status, and Installation: Not implemented. Unknown version and compatibility remain explicit.
