# SAKUTEI — Integration research open questions

**Research date:** 2026-12-02  
**Catalog baseline:** 12 checked-in entries before the owner's requested addition; 13 entries after adding WinDynamicDesktop in this change.  
**Decision gate:** these questions must be resolved before Stage 07 release-resolver implementation is considered complete.

## 1. Global decisions

### GitHub-first source policy

- [x] Owner explicitly prioritized GitHub-based automatic installation over WinGet.
- [x] Preferred path: official upstream GitHub repository ID → stable Releases API → exact architecture asset → locally verified SHA-256/signature → fixed documented install adapter.
- [x] WinGet is secondary fallback/corroboration only, not the default release resolver.
- [ ] Decide the exact policy for packages whose official GitHub asset exists but the publisher does not document unattended arguments. Current policy: HOLD unless a verified secondary official package-manager path is used and explicitly disclosed.
- [ ] Define the acceptable use of GitHub's API asset digest when Authenticode is missing. Current approved exception is Oyenza's non-elevated portable ZIP only; elevated execution without a verified signer remains blocked.
- [ ] Define signer identity rotation policy and certificate pin renewal review.
- [ ] Define cache duration and whether an already-reviewed release may be used when GitHub metadata is temporarily unavailable. Current default: no new installation from stale metadata.

### Package identity and release policy

- [ ] Approve a schema for canonical publisher ID, immutable GitHub repository ID, package/product ID, architecture, stable channel, asset allowlist, signer, hash, adapter and installed-state markers.
- [ ] Decide how reviewed repository transfers/renames are proposed and re-approved; no automatic trust migration.
- [ ] Decide whether preview/nightly channels will ever be user-selectable. Stable remains the only default.
- [ ] Decide the minimum publisher-signature policy for per-user/non-elevated portable installs.
- [ ] Confirm exact Windows build support matrix for SAKUTEI and each product.

### Operations and Windows boundary

- [ ] Define the operation states, persistent interrupted-operation record, output retention, cancellation and timeout policy.
- [ ] Confirm the main process remains unelevated and whether Stage 09 needs a narrow helper for the single currently elevated integration (Nilesoft Shell).
- [ ] Approve the exact review screen fields: publisher, repository, release, package asset, architecture, version, hash, signer, install scope, privilege, default tasks, configuration backup, expected restart/sign-out and planned system changes.
- [ ] Establish Windows test machines/VM snapshots for clean and already-installed lifecycle validation.

## 2. Integration-specific unresolved evidence

### Seelen UI — HOLD_FOR_REVIEW
- Verify v2.8.12 latest stable release's exact package/asset identity and expected MSIX Publisher.
- Determine whether the EXE has publisher-documented unattended parameters; do not infer Nullsoft switches.
- Compare latest v2.8.12 release with the older v2.8.11 WinGet manifest and decide whether a current package manifest is required.
- Verify MSIX restricted capabilities, package family, minimum Windows build, install scope and signature on Windows.
- Document exact installed detection, update behavior and user settings/data backup paths.

### Windhawk — HOLD_FOR_REVIEW
- Confirm stable v1.7.3 Authenticode state, expected signer and exact publisher-supported silent switch for direct GitHub installation.
- Inspect platform install side effects, startup/services/tasks and exact stable data locations.
- Determine whether stable v1.7.3 exposes a supported CLI/API for mod installation. The 2.0 CLI source and 2.0.0-beta.1 prerelease must not be treated as stable.
- Decide whether SAKUTEI's first Windhawk integration is platform-only. Recommended safe default: yes.
- Review every future mod independently; no mod is approved by this platform audit.

### Snowhush — HOLD_FOR_REVIEW
- Verify Store product 9P00NQMGBKGP against exact MSIX PackageFamilyName, Publisher and signature.
- Determine whether App Installer/Store deployment supports an unattended per-user installation path through a publisher-documented API.
- The GitHub EXE is described by the publisher as unsigned and per-user, but no silent argument was established. Do not guess.
- Confirm Windows data/config path, backup/export and update/uninstall preservation.

### Skydimo — HOLD_FOR_REVIEW
- Clarify whether Recommended v3.x and Classic v1.x are separate product identities in catalog.
- Request/locate a stable publisher release manifest, feed or documented version endpoint instead of scraping the download page.
- Verify CDN domain ownership, redirect behavior, installer architecture, signer, digest and documented silent arguments.
- Inventory services, drivers, startup entries, hardware access and configuration backup behavior.

### HyperHDR — HOLD_FOR_REVIEW
- Confirm exact Authenticode subject/certificate and revocation behavior for the publisher's SignPath-signed Windows installer.
- Find an upstream-documented silent install and uninstall/upgrade contract. No switch is to be inferred.
- Inventory hardware/USB/serial, capture permissions, service/task and reboot requirements for each installation mode.
- Document location and backup/restore API for LED/device/server settings.

### Crest Dynamic Island — HOLD_FOR_REVIEW
- Owner must confirm the intended official publisher and source repository.
- Do not infer that \`rishii-hub/crest\`, \`Fuwni/dynamic-island-windows\` or another similarly named project is the bundled product.
- Confirm Windows compatibility, package format, release channel, architecture, signatures/hashes and supported automated install procedure.
- If no authoritative source can be identified, classify UNSUPPORTED rather than publishing a manual web link.

### uWidgets — HOLD_FOR_REVIEW
- Owner must confirm whether \`creewick/uWidgets\` is the intended project/source.
- Confirm project maintenance and stable release status; observed v0.6.0 is from 2024-10-03.
- Obtain a trustworthy SHA-256/checksum or signed release provenance for the architecture ZIPs.
- Confirm .NET 8 runtime dependency and whether it can be managed as a prerequisite without unexpected elevation.
- Implement backup/restore for the data stored in the portable application folder before any replacement or uninstall.
- Review CC BY-NC-SA 4.0 license restrictions; do not redistribute without a separate license decision.

### Nilesoft Shell — AUTO_INSTALL_WITH_ELEVATION
- Confirm the current official nilesoft.org MSI hashes against the current release and whether the publisher provides an independent checksum/signature.
- Verify actual MSI signer identity and revocation state before elevated installation.
- Confirm exact install/uninstall side effects on Explorer context-menu registration and whether Explorer restart/sign-out is needed.
- Document exact user configuration path and backup/migration behavior.
- GitHub repository has no current binary release asset; the official versioned website URL and package-manager manifest are the documented secondary source path.

### Rainmeter — AUTO_INSTALL_SUPPORTED
- Windows-test the documented portable command line \`/S /PORTABLE=1 /AUTOSTARTUP=0 /RESTART=0\` on clean and existing installs.
- Confirm the exact per-user portable folder layout, executable file identity, running process behavior and config/skin backup/restore.
- Verify release signer identity and revocation state. Current approval uses the official GitHub asset SHA-256 and documented non-elevated portable mode.
- Ensure no default machine-wide startup or registry mutation occurs in the chosen portable mode.

### Lively Wallpaper — HOLD_FOR_REVIEW
- Find publisher-documented direct-GitHub unattended arguments or a documented official automation API; do not infer Inno defaults.
- Confirm current upstream stable release versus available WinGet manifest and whether its package version lags.
- Verify exact Authenticode signer, package dependencies, product code and install scope.
- Document wallpaper files, playlists, settings/database, import/export and update/uninstall behavior.
- Confirm whether machine install is actually required or a non-elevated official path exists.

### TranslucentTB — HOLD_FOR_REVIEW
- Verify the 2026.4 MSIX bundle's Publisher, PackageFamilyName, architecture, minimum OS and capabilities.
- Confirm Windows validates the package signature and that direct GitHub MSIX deployment is an upstream-supported path.
- Inspect .appinstaller update URI and whether the app supports unattended user-scope deployment.
- Identify exact installed detection and user settings path.
- Verify portable ZIP startup behavior and whether portable update can preserve configuration.

### WinDynamicDesktop — AUTO_INSTALL_SUPPORTED (per-user only)
- Validate the v5.7.0 per-user command line and tasks on Windows without elevation; do not use \`/ALLUSERS\` until signer identity is confirmed.
- Record expected Authenticode signer or document unsigned status for each Setup/Portable asset.
- Confirm Inno default task selection (Start with Windows, .ddw association), close/restart behavior and how to disable tasks in unattended install without inventing arguments.
- Confirm data paths for themes, scripts, \`settings.json\`, logs and .pth pointer across per-user and machine modes.
- Test update preservation and the uninstaller's data-delete prompt. SAKUTEI must preserve user data by default.
- Confirm whether post-install launch runs in silent mode; no user-interface automation may be used.

## 3. Decisions required from the owner before Stage 07

1. Confirm that GitHub Releases remain the default source/resolver even when a WinGet manifest is available. This was explicitly requested and is now the documented direction.
2. Confirm that Nilesoft's official website + verified manifest fallback is acceptable because the GitHub repository has no current installer asset.
3. Confirm Windhawk's initial scope is the platform only, with all mods separately reviewed and no bulk mod installation.
4. Confirm that Crest Dynamic Island and uWidgets stay in the Suggested list only as HOLD_FOR_REVIEW candidates until their canonical sources are explicitly confirmed.
5. Confirm that unsigned Oyenza portable deployment is acceptable only because it is per-user, hash-verified and non-elevated.
6. Confirm whether the proposed WinDynamicDesktop catalog entry and \`appearance\` category are correct. The owner explicitly requested this addition; it has been added to the bundled JSON in this change.

## 4. No manual exception candidates approved

No integration is proposed as OWNER_APPROVED_MANUAL_EXCEPTION. An interactive installer is not a normal fallback. Where no safe automated path is established, the integration remains HOLD_FOR_REVIEW or becomes UNSUPPORTED. A manual exception may be introduced only by an explicit owner decision after the limitation, risks and affected user experience are recorded.

## 5. Stage 07 entry gate

Do not implement a generic installer that accepts arbitrary URLs, shell commands or remote arguments. Before Stage 07 is complete, every AUTO_INSTALL entry must have:
- canonical publisher and immutable upstream source identity;
- stable official GitHub release or documented official fallback endpoint;
- exact package asset, architecture and minimum OS policy;
- SHA-256 and signature/publisher policy;
- documented fixed install procedure and privilege scope;
- exact installed-state detection markers;
- update/uninstall procedure and user-data backup policy;
- an owner-reviewed exception record for any remaining non-standard condition.

All HOLD_FOR_REVIEW entries remain unavailable for fully supported installation until these criteria are met.
