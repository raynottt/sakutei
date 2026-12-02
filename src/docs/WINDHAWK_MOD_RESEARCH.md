# Windhawk Platform and Mod Research

**Research date: 2026-12-02.** Platform research only. No installer or mod downloaded, built, installed or executed. **No mod is automatically approved.**

## 1. Platform identity and distribution

- Publisher/project: Windhawk / ramensoftware.
- Official site: https://windhawk.net
- Canonical repo: https://github.com/ramensoftware/windhawk (repository ID 448262991).
- Stable release: v1.7.3, published 2025-12-08. API: https://api.github.com/repos/ramensoftware/windhawk/releases/tags/v1.7.3.
- v2.0.0-beta.1, published 2026-11-28, is prerelease and must not be selected by default.
- Stable assets: `windhawk_setup.exe`, `windhawk_setup_offline.exe`; release API exposes SHA-256 digests. Filename does not establish architecture, which must be independently verified.

### Automated install

The upstream maintainer confirms the exact NSIS command in https://github.com/ramensoftware/windhawk/discussions/868:

~~~text
windhawk_setup.exe /S /STANDARD
~~~

Maintainer says `/PORTABLE` can replace `/STANDARD`; optional `/D=PATH` is last and unquoted. This is publisher-maintainer evidence, not a generic NSIS guess. Standard mode installs for all users. Publisher issue responses describe restricted ACLs on `C:\ProgramData\Windhawk` and an elevated UI; scheduled task `WindhawkRunUITask` launches the UI elevated (https://github.com/ramensoftware/windhawk/issues/1126 and https://github.com/ramensoftware/windhawk/issues/108). The operation plan must disclose these system/privilege effects.

Stable unattended update/uninstall arguments, stable signer identity and complete cleanup behavior were not established. Windhawk 2.0 beta introduces `windhawk-cli.exe` functions for mod install/update/remove/enable/disable, repository query, platform updates, backup/restore; these must not be assumed for stable 1.7.3. Standard mode and portable mode have different data locations. Do not elevate the whole SAKUTEI process.

### Security boundary

Windhawk hooks/injects mods into other processes. A mod runs with the rights of the target process and can do what that process can do. This is a high-trust code-execution platform, not a harmless theme manager. External/unreviewed mods are pending review/disabled by default in the upstream UX; SAKUTEI must not enable them automatically.

## 2. Separate mod approval model

Curated upstream source: https://github.com/ramensoftware/windhawk-mods. Every mod must be pinned by exact ID, author account, version, architecture, process targets, official source path and commit, licence, review/maintenance state, OS build compatibility, source digest and rollback/backup plan. Display-name match is insufficient. A mod update changes injected code and is a new trust decision.

## 3. Shortlist — research candidates only

### Taskbar Labels for Windows 11
- Mod ID: `taskbar-labels`; display name: Taskbar Labels for Windows 11.
- Author: m417z (https://github.com/m417z); official source: https://github.com/ramensoftware/windhawk-mods/blob/main/mods/taskbar-labels.wh.cpp.
- Version observed: 1.5.1; architecture x86-64; target `explorer.exe`; metadata says Windows 11 only.
- Install mechanism: curated Windhawk mod repository. Automated CLI management is not established for stable 1.7.3; v2 CLI remains beta.
- Risk: Explorer injection can crash/restart shell and conflict with Windows cumulative updates or other taskbar modifiers. Must test each supported Windows build. Not approved.

### Windows 11 Start Menu Styler
- Mod ID: `windows-11-start-menu-styler`; author m417z; source: https://github.com/ramensoftware/windhawk-mods/blob/main/mods/windows-11-start-menu-styler.wh.cpp.
- Version observed in official metadata referenced by an issue: 1.7; architecture x86-64; targets `StartMenuExperienceHost.exe`, `SearchHost.exe`, `SearchApp.exe`.
- Compatibility evidence: Windows 11 processes; issue https://github.com/ramensoftware/windows-11-start-menu-styling-guide/issues/451 (2026-09-01) reports theme/layout regression after Windhawk/mod update. Compatibility is build-sensitive.
- Install via curated mod repository; no approved stable CLI command. Risk: multiple shell/search hooks and theme assets can break after Windows updates. Not approved.

### Win10 taskbar on Win11 24H2 or later — high risk, not a recommendation
- Mod ID: `win10-taskbar-on-win11-24h2`; author Anixx (https://github.com/Anixx); source: https://github.com/ramensoftware/windhawk-mods/blob/main/mods/win10-taskbar-on-win11-24h2.wh.cpp.
- Version observed: 0.4.0; x86-64; target `userinit.exe`.
- README claims Windows 11 24H2/25H2/26H2, Server 2025 and Windows 11 IoT Enterprise LTSC 2024; explicitly excludes Windows 11 21H2–23H2.
- Requires a separate Fake Explorer path mod and internet on first boot. Downloads Explorer from Microsoft's symbols server and checks SHA-256, with fallback on mismatch.
- Risk: userinit/shell startup path and taskbar replacement can impair shell/boot experience. Multi-mod dependency chain is not approved for automation.

## 4. Platform exit gates for integration

Before Windhawk adapter: verify stable 1.7.3 signer, Windows architecture/OS matrix, exact ProgramData ACL/task behavior, stable unattended update/uninstall, post-install detection and cleanup. Before any mod adapter: separate owner approval of exact mod/author, immutable source reference, source review, OS-build compatibility, target-process list, signature/hash policy, backup/rollback and separate user confirmation. Installing Windhawk must never silently install or enable a mod.

## 5. Sources checked 2026-12-02

- https://windhawk.net
- https://github.com/ramensoftware/windhawk
- https://api.github.com/repos/ramensoftware/windhawk/releases/tags/v1.7.3
- https://github.com/ramensoftware/windhawk/discussions/868
- https://github.com/ramensoftware/windhawk/issues/1126
- https://github.com/ramensoftware/windhawk/issues/108
- https://github.com/ramensoftware/windhawk-mods
- https://github.com/ramensoftware/windhawk-mods/blob/main/mods/taskbar-labels.wh.cpp
- https://github.com/ramensoftware/windhawk-mods/blob/main/mods/windows-11-start-menu-styler.wh.cpp
- https://github.com/ramensoftware/windows-11-start-menu-styling-guide/issues/451
- https://github.com/ramensoftware/windhawk-mods/blob/main/mods/win10-taskbar-on-win11-24h2.wh.cpp

## 6. Additional current mod candidates verified from upstream source

These are additive candidates, not automatic approvals. Source metadata was checked directly in the official ramensoftware/windhawk-mods repository on 2026-12-02.

### Windows 11 Taskbar Styler
- Exact mod ID: windows-11-taskbar-styler.
- Author: m417z; author profile: https://github.com/m417z.
- Official source: https://github.com/ramensoftware/windhawk-mods/blob/main/mods/windows-11-taskbar-styler.wh.cpp.
- Metadata version 1.11.2; official repository commit 6f3d126440ecd46f08e48bec2cd9c1e91d3e2919, dated 2026-11-17.
- Architecture: x86-64. Target: explorer.exe.
- Install mechanism: Windhawk's curated mod repository/UI in stable 1.7.3; no supported stable CLI install API was confirmed.
- Risk: native code hooks Explorer/taskbar. Windows cumulative updates or conflicting shell mods can break the taskbar. Its integrated themes are separate configuration/content inputs and need their own source review.

### Windows 11 Start Menu Styler
- Exact mod ID: windows-11-start-menu-styler.
- Author: m417z.
- Official source: https://github.com/ramensoftware/windhawk-mods/blob/main/mods/windows-11-start-menu-styler.wh.cpp.
- Metadata version 1.8; repository commit cc94527af5fd94115d434ee6af3453295ff57a53, dated 2026-11-01.
- Architecture: x86-64. Targets: StartMenuExperienceHost.exe, SearchHost.exe, SearchApp.exe.
- Install mechanism: Windhawk curated mod source; stable 1.7.3 CLI automation not established.
- Risk: hooks Start/Search processes. Windows build changes can invalidate UI assumptions and interfere with Start/search behavior; test each target Windows build.

### Taskbar Clock Customization
- Exact mod ID: taskbar-clock-customization.
- Author: m417z.
- Official source: https://github.com/ramensoftware/windhawk-mods/blob/main/mods/taskbar-clock-customization.wh.cpp.
- Metadata version 1.8.1; repository commit fbcec11c935aeb63203a1f4990a4d76c58525c4c, dated 2026-09-30.
- Architecture: x86-64. Target: explorer.exe. README declares Windows 10 64-bit and Windows 11.
- Install mechanism: Windhawk curated mod source; no stable CLI automation confirmed.
- Risk: modifies Explorer taskbar clock and may display network/weather/news/performance data; review network behavior and settings before approval.

### Taskbar height and icon size
- Exact mod ID: taskbar-icon-size; display name: Taskbar height and icon size.
- Author: m417z.
- Official source: https://github.com/ramensoftware/windhawk-mods/blob/main/mods/taskbar-icon-size.wh.cpp.
- Metadata version 1.3.11; repository commit 3188655e208afff19e3cd85523aaeb949df54315, dated 2026-10-29.
- Architecture: x86-64. Target: explorer.exe. README states Windows 11 only.
- Install mechanism: Windhawk curated mod source; no stable CLI automation confirmed.
- Risk: hooks taskbar sizing/XAML layout. Windows feature updates and taskbar layout changes require a fresh compatibility test.

Every listed mod is not approved. A mod update that changes version, source commit, author, architecture, dependencies or process targets is a new trust and compatibility review. Mod installation, enabling and settings import must require separate explicit confirmation.
