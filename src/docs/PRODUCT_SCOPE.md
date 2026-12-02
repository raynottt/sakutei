# SAKUTEI — Product Scope and Catalog Rules

## 1. Primary workflow

1. Browse one continuous, vertically ordered list.
2. Search and inspect an item; category metadata may support future filters but does not create separate navigation sections.
3. Add an item to the explicit selection when installation support exists.
4. Review the exact selection, dependencies, privileges, and planned actions.
5. Confirm the queue and run it.
6. Review per-item verification results and any required next steps.

The user chooses between alternatives. Never automatically select a competing product or silently resolve a subjective choice.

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
