# SAKUTEI — Windhawk platform and mod research

**Research date:** 2026-12-02  
**Separation rule:** Windhawk platform installation and every Windhawk mod are separate integrations and separate trust decisions. Approval of the platform does not approve any mod.

## 1. Platform identity and distribution

- **Publisher:** Ramen Software.
- **Official website:** https://windhawk.net
- **Official platform repository:** https://github.com/ramensoftware/windhawk (GitHub repository ID 448262991).
- **Official mod repository/catalog source:** https://github.com/ramensoftware/windhawk-mods.
- **Release API:** https://api.github.com/repos/ramensoftware/windhawk/releases.
- **Latest stable platform release checked:** v1.7.3, published 2025-12-08. Assets: \`windhawk_setup.exe\`, \`windhawk_setup_offline.exe\`.
- **Prerelease to exclude from stable:** 2.0.0-beta.1, published 2026-11-28. Do not silently select it as a stable update.
- **WinGet identity for fallback/corroboration:** \`RamenSoftware.Windhawk\`, manifest v1.7.3: https://github.com/microsoft/winget-pkgs/tree/master/manifests/r/RamenSoftware/Windhawk/1.7.3.

The manifest declares a Nullsoft x86 setup EXE, \`/S /STANDARD\` for silent install, elevation required, and SHA-256 \`5116CC1703384AAC88B8D7A3B57F172AEA5DA32B6DF7355FB2F8247D23813C8F\`. GitHub Releases remain the preferred release resolver and download origin. The WinGet manifest is secondary corroboration for package identity, digest and silent mode; do not make WinGet search the primary resolver.

### Platform installation decision

**Current classification: HOLD_FOR_REVIEW.**

The release identity and stable assets are established, and the package manifest provides a candidate unattended contract. Before authorizing direct GitHub execution with elevation, record the expected Authenticode publisher/signature state, confirm the exact silent switches against publisher-controlled documentation or a reviewed manifest policy, inspect installer side effects, and test exact post-install detection on Windows. No platform installer was run in this research.

### Automated updates and uninstall

The platform has its own update functionality; SAKUTEI must avoid racing its updater with a SAKUTEI-managed update. Resolve installed platform version first, then use one audited update mechanism. Confirm the platform's exact uninstall registration, data root, service/task/startup behavior and whether removal preserves all mods/settings. Those paths and exact privilege changes remain an implementation gate.

### Security model and privilege boundary

Windhawk enables process modification through mods that compile/load native code into target processes. A mod may affect Explorer, Start menu, search, application UI or other processes. It is not equivalent to a static theme asset. The trust boundary includes:
- the platform binary and its publisher signature;
- the official mod repository and its maintainers;
- each mod source file, author metadata and version;
- compiler/runtime toolchain and architecture;
- process targets declared by \`@include\`;
- mod-specific settings, external dependencies and network access.

A mod's \`@author\`, \`@github\`, \`@version\`, \`@architecture\` and \`@include\` fields are useful identity/compatibility evidence but are source metadata, not cryptographic proof of safety. Verify the repository file at the reviewed commit, record its SHA-256, review the source and target-process list, and require an explicit per-mod decision. Never infer safety from popularity or from the fact that a mod appears in Windhawk's catalogue.

### Mod installation mechanism

Windhawk's normal supported user-facing path is its own mod catalogue and platform UI. The current 2.0 development source tree includes a CLI command surface for listing repositories, showing mod metadata, installing/updating/removing mods and local compilation. However, this research found stable platform v1.7.3 and prerelease v2.0.0-beta.1; the beta CLI must not be treated as a stable v1.7.3 automation contract.

Do not automate UI clicks, scrape arbitrary mod pages, or call an undocumented endpoint. Before implementing mod automation, require a stable publisher-documented CLI/API or a documented platform integration surface. A future adapter must pin exact mod ID, source repository, commit/version, architecture, \`@include\` targets, dependency/compiler metadata and mod settings. It must not install external or user-submitted mods by default.

## 2. Candidate mod shortlist

The following are **research candidates only**. None is approved for automatic installation.

| Mod | Source / author | Current source version and maintenance evidence | Compatibility evidence | Mechanism and risk |
|---|---|---|---|---|
| Windows 11 Taskbar Styler | Official mod file: https://github.com/ramensoftware/windhawk-mods/blob/main/mods/windows-11-taskbar-styler.wh.cpp; author \`m417z\`; author GitHub https://github.com/m417z | \`@id windows-11-taskbar-styler\`, \`@version 1.11.2\`; official commit 6f3d126440ecd46f08e48bec2cd9c1e91d3e2919, 2026-11-17 | \`@architecture x86-64\`; \`@include explorer.exe\`; README describes Windows 11 taskbar themes | Installs through Windhawk mod catalogue. Native code hooks Explorer UI; styles/themes have their own upstream references. Windows build changes can break layout/hooks. |
| Windows 11 Start Menu Styler | Official mod file: https://github.com/ramensoftware/windhawk-mods/blob/main/mods/windows-11-start-menu-styler.wh.cpp; author \`m417z\`; https://github.com/m417z | \`@id windows-11-start-menu-styler\`, \`@version 1.8\`; official commit cc94527af5fd94115d434ee6af3453295ff57a53, 2026-11-01 | \`@architecture x86-64\`; targets \`StartMenuExperienceHost.exe\`, \`SearchHost.exe\`, \`SearchApp.exe\`; README describes Windows 11 Start menu | Windhawk catalogue/platform compile/install. Native injection into Start/Search processes; high compatibility sensitivity after Windows updates. |
| Taskbar Clock Customization | Official mod file: https://github.com/ramensoftware/windhawk-mods/blob/main/mods/taskbar-clock-customization.wh.cpp; author \`m417z\`; https://github.com/m417z | \`@id taskbar-clock-customization\`, \`@version 1.8.1\`; official commit fbcec11c935aeb63203a1f4990a4d76c58525c4c, 2026-09-30 | \`@architecture x86-64\`; targets \`explorer.exe\`; README states Windows 10 64-bit and Windows 11 | Windhawk catalogue/platform compile/install. Adds configurable date/time, weather/news/performance features; check network/data behavior and settings before approval. |
| Taskbar height and icon size | Official mod file: https://github.com/ramensoftware/windhawk-mods/blob/main/mods/taskbar-icon-size.wh.cpp; author \`m417z\`; https://github.com/m417z | \`@id taskbar-icon-size\`, \`@version 1.3.11\`; official commit 3188655e208afff19e3cd85523aaeb949df54315, 2026-10-29 | \`@architecture x86-64\`; targets \`explorer.exe\`; README explicitly says Windows 11 only | Windhawk catalogue/platform compile/install. Hooks taskbar sizing and XAML/Explorer behavior; Windows build compatibility needs explicit validation. |

### Source and version handling for mods

For every mod candidate:
1. Pin the official \`ramensoftware/windhawk-mods\` repository identity and exact source path.
2. Parse metadata and require a unique stable \`@id\`; verify \`@name\`, \`@author\`, \`@version\`, \`@architecture\`, \`@include\` and declared dependencies.
3. Record the exact Git commit SHA, file SHA-256, last update date and upstream change history. A version string alone is not immutable.
4. Review code for target-process hooks, external network access, file/registry writes, process launches, dynamic code loading and privilege assumptions.
5. Compare Windows build and architecture against explicit upstream compatibility evidence. If no supported build range exists, keep it in review.
6. Check mod update source and rollback behavior. Never silently replace a pinned source revision.
7. Present the mod source, author, version, process targets, permissions/behavior and risk before installing.
8. Keep mod settings/source/configuration during platform update and uninstall unless the user separately asks to remove them.

## 3. Security and compatibility concerns

- A signed Windhawk platform does not authenticate every mod in the same way a vendor-signed application installer would.
- A mod's repository can change without its display name changing. Pin commit and file hash.
- \`@include\` is security-relevant: code loaded into Explorer or Start processes can affect highly privileged user-interface workflows.
- Compilation from source is not a sandbox. Compiled native code retains the source's capability to perform process- and user-level actions.
- Mod configuration and third-party theme packs may be separately sourced and should not be conflated with the mod's official source.
- Updates may break after Windows feature updates; require supported-build evidence and post-install smoke tests.
- Do not auto-enable mods or modify mod settings during Windhawk platform installation.
- Do not interpret a mod's catalogue presence, author reputation, download count or a version number as automatic approval.

## 4. Decisions required before Stage 07

1. Confirm the stable Windhawk unattended installer switch and expected Authenticode signer from publisher-controlled evidence.
2. Confirm exact platform installed identity/data paths and update/uninstall behavior for v1.7.3.
3. Wait for a stable, documented mod CLI/API before any SAKUTEI-managed mod installation. Do not build against 2.0 beta CLI.
4. Decide whether SAKUTEI's initial scope is platform-only or includes per-mod operation adapters. The safe default for this stage is platform-only.
5. Create a distinct mod trust/approval model so platform status never propagates to mods.

## 5. Explicit approval statement

**No Windhawk mod in this document is automatically approved, recommended for unattended installation, or authorized for bulk deployment.** Every mod remains a separate review and user-confirmation decision.
