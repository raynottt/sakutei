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

- The main workspace is one continuous list; do not create category-based navigation or separate category pages.
- The left rail is Quick Access. Its curated suggestions are loaded from the bundled configuration, and user-added entries are persisted locally.
- Selecting an entry opens the contextual Inspector. Quick Access is a navigation aid, not a second catalog.
- User-added entries are references/bookmarks until their source, compatibility, and installation behavior have been audited. Saving a link does not install or manage the app.
- Full desktop profiles, profile switching, and automatic configuration snapshots remain deferred. A user-maintained list of app references is not a desktop profile.
- Do not add a general-purpose archive.

## 8. Definition of done for an integration

An integration is not complete until source provenance, license, compatibility, installation behavior, detection, verification, failure handling, and user-data safety are documented and tested.
