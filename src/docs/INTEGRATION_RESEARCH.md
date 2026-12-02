# SAKUTEI — Official source discovery and automated installation research

**Research date:** 2026-12-02  
**Repository:** raynottt/sakutei, branch main at audit baseline  
**Catalog source:** `src/config/default_tools.json`  
**Research scope:** 12 entries found in the initial checked-in JSON, plus WinDynamicDesktop added at the owner's request in this change. Total after this change: 13 bundled entries.  
**Execution boundary:** no installers or packages were downloaded or run; no Windows system state was inspected or modified.

## 1. Catalog reconciliation

The configuration at audit start contained 12 entries. It included Rainmeter, omitted from the prompt's numbered list, and did not include the three named repositories `Fuwni/dynamic-island-windows`, `Hirtou/liquid-desktop`, and `Ayoub-Yone/WinGlass`. Those three are not added because they are not current bundled entries and name/theme similarity is not source identity.

The checked-in catalog's two identity-incomplete records are Crest Dynamic Island and uWidgets (`website: null`). The owner subsequently requested WinDynamicDesktop; it is added to `src/config/default_tools.json` as ID `windynamicdesktop`, category `appearance`, website `https://windd.info/`. It is now the thirteenth bundled entry and is researched below.

## 2. Source and classification policy

**Preferred installation source: official upstream GitHub Releases.** SAKUTEI should first use the audited repository's immutable GitHub repository ID and its official Releases API, then download the exact architecture-specific release asset directly from that repository. The publisher website is next where no suitable GitHub package exists. An audited package-manager manifest (including WinGet) is a secondary fallback/corroborating record, not the default resolver or an automatic substitute for a missing GitHub install procedure. The Microsoft Store or another channel is usable only when the publisher documents it and the package identity can be independently verified.

GitHub is not trusted solely because it is GitHub. A release asset must match the audited repository ID, stable release, exact asset allowlist, architecture and expected publisher/product identity, and its bytes must pass SHA-256 and signature policy before execution.

Status definitions:
- `AUTO_INSTALL_SUPPORTED`: a safe, documented, verified automated path exists without mandatory elevation.
- `AUTO_INSTALL_WITH_ELEVATION`: an automated path exists but needs a narrowly scoped, documented elevated operation.
- `HOLD_FOR_REVIEW`: source identity, signature/integrity, documented procedure, compatibility or lifecycle evidence is not sufficient.
- `UNSUPPORTED`: no acceptable source or automated path can be established.
- `OWNER_APPROVED_MANUAL_EXCEPTION`: only after the owner explicitly approves an exceptional manual fallback and its risk/limitation is recorded.

Method labels:
- `OFFICIAL_SILENT_INSTALLER`
- `OFFICIAL_PACKAGE_MANAGER`
- `OFFICIAL_PORTABLE_DEPLOYMENT`
- `OFFICIAL_AUTOMATION_API`
- `NO_SAFE_AUTOMATED_PATH`

An observed method candidate does not by itself qualify an integration as fully supported. Interactive setup windows, website links, or opening a downloaded file are not automated installation.

### Current classification summary

| Status | Count | Entries |
|---|---:|---|
| AUTO_INSTALL_SUPPORTED | 2 | TranslucentTB, WinDynamicDesktop |
| AUTO_INSTALL_WITH_ELEVATION | 1 | Rainmeter |
| HOLD_FOR_REVIEW | 10 | Seelen UI, Windhawk, Oyenza Studio, Snowhush, Nilesoft Shell, Skydimo, HyperHDR, Crest Dynamic Island, uWidgets, Lively Wallpaper |
| UNSUPPORTED | 0 | — |
| OWNER_APPROVED_MANUAL_EXCEPTION | 0 | — |

No manual exception was approved. Counts refer to the documented installation path; they do not claim an installer was executed or Windows runtime validated.

## 3. Complete integration matrix

| Catalog ID / app | Canonical publisher and immutable source | Latest stable / identifiers checked | Automated path and evidence | Current classification |
|---|---|---|---|---|
| `seelen-ui` — Seelen UI | Seelen / Eythaan; `eythaann/Seelen-UI`, GitHub repo ID **758623687**; https://github.com/eythaann/Seelen-UI | v2.8.12, published 2026-12-02; x64/arm64 setup EXEs only. WinGet ID `Seelen.SeelenUI` manifest v2.8.11 has older MSIX and EXE entries. | No publisher-documented silent setup arguments for current v2.8.12 EXEs. The older manifest's MSIX/PFN and signature fields do not authenticate the newer setup files. | HOLD_FOR_REVIEW |
| `windhawk` — Windhawk | Ramen Software; `ramensoftware/windhawk`, repo ID **448262991**; https://github.com/ramensoftware/windhawk | Stable v1.7.3, published 2025-12-08; setup/offline EXEs. v2.0.0-beta.1 (2026-11-28) is prerelease. | Maintainer documents `/S /STANDARD` (or `/PORTABLE`); standard mode is all-users and has protected ProgramData ACL plus elevated UI scheduled-task behavior. Stable update/uninstall and signer lifecycle remain open. | HOLD_FOR_REVIEW |
| `oyenza-studio` — Oyenza Studio | Lucas Cadalora / Oyenza; `lucacadalora/oyenza-studio`, repo ID **1431613937**; https://github.com/lucacadalora/oyenza-studio | v0.2.30, published 2026-11-10; Setup EXE and portable ZIP. GitHub API digest exists for the portable ZIP. | Publisher describes portable deployment and per-user setup, but Windows binary is unsigned. Hash-only non-elevated portable deployment is a candidate requiring an explicit trust-policy decision; no documented quiet setup switch. | HOLD_FOR_REVIEW |
| `snowhush` — Snowhush | mbezruchko; `mbezruchko/Snowhush`, repo ID **1432136829**; https://github.com/mbezruchko/Snowhush | v0.14.0, published 2026-11-25; `Snowhush-Setup.exe`, GitHub API digest. Store product candidate: `9P00NQMGBKGP`. | Publisher describes per-user, unsigned Windows setup; no unattended switch. `Snowhush.exe --uninstall` is documented but is not a silent installation contract. Store package identity still requires verification. | HOLD_FOR_REVIEW |
| `nilesoft-shell` — Nilesoft Shell | Nilesoft / Mahmoud Gomaa; `moudey/Shell`, repo ID **400920341**; official site https://nilesoft.org | GitHub release v1.9.15 is old/no assets. Official website and WinGet manifest v1.9.18 provide versioned x64/x86/arm64 MSI. WinGet ID `Nilesoft.Shell`. | v1.9.18 manifest maps to official nilesoft.org MSI URLs, WiX type, machine scope, `/qn` and `/q`, ProductCode, SHA-256 and self-elevation. Expected Authenticode signer and uninstall/config behavior still need verification. | HOLD_FOR_REVIEW |
| `skydimo` — Skydimo | Shenzhen Light Universe Technology Co., Ltd. per publisher-site footer; https://skydimo.com | Download page lists Recommended v3.0.2 (notes dated 2026-05-19) and Classic v1.2.1.526; dynamic CDN endpoints. No verified GitHub repo/package ID. | No stable release API/feed, verified checksum/signer, or publisher-documented silent procedure located. Driver/service/startup and preset preservation are unresolved. | HOLD_FOR_REVIEW |
| `hyperhdr` — HyperHDR | HyperHDR project; `awawa-dev/HyperHDR`, repo ID **284335610**; https://github.com/awawa-dev/HyperHDR | Stable v22.0.0.0, published 2026-09-01; Windows AMD64 EXE and GitHub digest. Project says Windows EXE is signed by SignPath Foundation. | Official Windows guide describes uninstalling the previous version and running the setup wizard; no publisher-confirmed unattended switch. Exact signer subject, service/device/port side effects, update/uninstall and configuration migration remain open. | HOLD_FOR_REVIEW |
| `crest-dynamic-island` — Crest Dynamic Island | **Unresolved in catalog** (`website: null`). Similar candidates include `andrealo20/crest` (repo ID 1441776857) and `rishii-hub/crest` (repo ID 1467781978); neither is linked by catalog metadata. | Candidate release metadata cannot be treated as the catalog product's release identity. | No canonical publisher binding. Do not download from a candidate, fork or similarly named project based on name match. | HOLD_FOR_REVIEW |
| `uwidgets` — uWidgets | **Ambiguous** (`website: null`). Candidates include `creewick/uWidgets` (repo ID 819272160) and a separate NeoSparkX product claiming Store ID `9NDGKTPBF48G`. | Candidate creewick release v0.6.0 published 2024-10-03; ZIPs for x86/x64/arm64, API digest absent. | Different publishers/products/technology and data lifecycle. No owner-approved source binding; candidate ZIP README says .NET 8 and data is in the portable directory. | HOLD_FOR_REVIEW |
| `rainmeter` — Rainmeter | Rainmeter Project; `rainmeter/rainmeter`, repo ID **3887375**; https://github.com/rainmeter/rainmeter; https://www.rainmeter.net | Stable v4.5.28.3936, published 2026-10-12; `Rainmeter-4.5.28.exe`, GitHub SHA-256. | Official docs document `/S`, `/PORTABLE=1`, `/AUTOSTARTUP=0|1`, `/RESTART=0|1`, `/VERSION=32|64`, and `/D=path` (last). Fully silent install requires an elevated command prompt. | AUTO_INSTALL_WITH_ELEVATION |
| `lively-wallpaper` — Lively Wallpaper | rocksdanister / lively-community; repo ID **201188122**, current path https://github.com/lively-community/lively; former path https://github.com/rocksdanister/lively. | Stable v2.2.1.0, published 2025-09-18; x64 Inno EXE. WinGet ID `rocksdanister.LivelyWallpaper`, manifest v2.2.1.0 gives machine scope, Inno silent modes, `/ALLUSERS`, SHA-256 and dependencies. | GitHub package is discoverable and manifest corroborates the package, but a publisher-documented direct-GitHub silent argument contract and configuration preservation/uninstall path are not yet sufficiently established. | HOLD_FOR_REVIEW |
| `translucenttb` — TranslucentTB | TranslucentTB project; `TranslucentTB/TranslucentTB`, repo ID **78483432**; https://github.com/TranslucentTB/TranslucentTB. Publisher feed repository: https://github.com/TranslucentTB/TranslucentTB.github.io | Stable 2026.4, published 2026-11-25; bundle MSIX and AppInstaller file. Package identity `28017CharlesMilette.TranslucentTB`, Publisher `CN=04797BBC-C7BB-462F-9B66-331C81E27C0E`, version 2026.4.0.0. | Official publisher AppInstaller feed points to the GitHub bundle, defines exact package Publisher/version, x64/arm64 VCLibs and UI.Xaml dependencies, and OnLaunch/AutomaticBackgroundTask update settings. Microsoft documents `Add-AppxPackage -AppInstallerFile`. Validate every package signature and dependency before deployment. | AUTO_INSTALL_SUPPORTED |
| `windynamicdesktop` — WinDynamicDesktop | Timothy Johnson; `t1m0thyj/WinDynamicDesktop`, repo ID **136674885**; https://github.com/t1m0thyj/WinDynamicDesktop; official site https://windd.info | Stable v5.7.0, published 2026-06-16; x86/x64/arm64 Setup and Portable EXEs with GitHub SHA-256 digests. WinGet corroboration ID `t1m0thyj.WinDynamicDesktop`, version 5.7.0. | Publisher repo includes Inno installer source with `PrivilegesRequired=lowest` and a Chocolatey helper documenting `/VERYSILENT /SUPPRESSMSGBOXES /NORESTART /SP-`. WinGet manifest documents per-user `/CURRENTUSER`, architecture hashes and ProductCode. Review default startup/file-association tasks; preserve user data. | AUTO_INSTALL_SUPPORTED |

## 4. Detailed integration evidence

### 4.1 Seelen UI

Canonical publisher/site: Seelen, https://seelen.io/apps/seelen-ui. Official repository: https://github.com/eythaann/Seelen-UI, ID 758623687. Release API: https://api.github.com/repos/eythaann/Seelen-UI/releases/latest. Stable v2.8.12 published 2026-12-02. Assets: `latest.json`, `Seelen.UI_2.8.12_arm64-setup.exe`, `Seelen.UI_2.8.12_arm64-setup-fixed.exe`, `Seelen.UI_2.8.12_x64-setup.exe`, `Seelen.UI_2.8.12_x64-setup-fixed.exe`. The API exposes SHA-256 per asset. Do not treat “fixed” as an approved alternative without upstream explanation.

WinGet fallback/corroboration ID `Seelen.SeelenUI`, manifest v2.8.11: https://github.com/microsoft/winget-pkgs/tree/master/manifests/s/Seelen/SeelenUI/2.8.11. That older manifest includes MSIX package family `Seelen.SeelenUI_p6yyn03m1894e`, minimum Windows build 10.0.17763.0, architecture and signature/hash fields; capabilities include `runFullTrust` and `unvirtualizedResources`. It does not establish the identity or install procedure of the newer v2.8.12 EXEs. No publisher-documented quiet arguments for the current EXEs were verified; do not infer NSIS or other generic flags. Detect a future approved MSIX by exact PFN, Publisher, version and architecture. Exact config/export paths, dependencies, update migration and uninstall behavior need further evidence. **HOLD_FOR_REVIEW.** Sources checked 2026-12-02: https://github.com/eythaann/Seelen-UI/releases/tag/v2.8.12 ; https://github.com/microsoft/winget-pkgs/tree/master/manifests/s/Seelen/SeelenUI/2.8.11 .

### 4.2 Windhawk platform (mods are separate)

Publisher: Ramen Software. Official site https://windhawk.net. Repository ID 448262991. Stable release v1.7.3 published 2025-12-08. Stable assets: `windhawk_setup.exe` SHA-256 `5116cc1703384aac88b8d7a3b57f172aea5da32b6df7355fb2f8247d23813c8f`; `windhawk_setup_offline.exe` SHA-256 `4d93016570f982326eebdfc9068e924ff21f6448534ea32672bb4c1d52a8193b`. v2.0.0-beta.1 was published 2026-11-28 and is a prerelease; exclude from stable.

The upstream maintainer confirms the exact NSIS command in https://github.com/ramensoftware/windhawk/discussions/868: `windhawk_setup.exe /S /STANDARD`; the maintainer also documents `/PORTABLE` as an alternative and `/D=PATH` as the last argument (unquoted). This is application-specific maintainer evidence, not a generic NSIS inference. Standard mode is all-users. Publisher issue responses describe protected ACLs under `C:\\ProgramData\\Windhawk` and an elevated UI launched through scheduled task `WindhawkRunUITask` (https://github.com/ramensoftware/windhawk/issues/1126 and https://github.com/ramensoftware/windhawk/issues/108).

Stable unattended update/uninstall arguments, stable expected signer identity and full cleanup lifecycle were not established. Windhawk 2.0 beta contains a CLI for mod installation/update/remove/enable/disable and repository operations; do not claim those operations are supported by stable 1.7.3. Detect exact installed product/version, ProgramData, engine and scheduled-task state; preserve mod sources/settings. **HOLD_FOR_REVIEW.** Research checked 2026-12-02.

### 4.3 Oyenza Studio

Publisher: Lucas Cadalora / Oyenza. Website https://studio.oyenza.com. Repo https://github.com/lucacadalora/oyenza-studio, ID 1431613937. Stable v0.2.30 published 2026-11-10. Windows assets include `Oyenza-Studio-Setup.exe` and `Oyenza-Studio-0.2.30-portable.zip`; portable ZIP API digest `83bd2db4be18480a179fa14883cc182cf29378d1b5e51f84225241ea586e312f`. Publisher docs describe portable use and per-user setup. The Windows build is explicitly unsigned; no Authenticode publisher identity exists for that binary. Do not run the interactive Setup EXE and do not bypass SmartScreen.

Publisher identifies user data under `%APPDATA%\\Poni` and cache/logs under `%LOCALAPPDATA%\\Poni`; release notes say updates preserve user data. A non-elevated exact-release portable ZIP path is technically possible if the unsigned trust policy is explicitly approved, hash verification passes, architecture is checked and the directory is managed safely. Hash-only trust is not publisher authentication. Until that policy and update/detection behavior are reviewed, **HOLD_FOR_REVIEW**. Sources checked 2026-12-02: https://github.com/lucacadalora/oyenza-studio/releases/tag/v0.2.30 ; https://github.com/lucacadalora/oyenza-studio .

### 4.4 Snowhush

Publisher account: mbezruchko. Official site https://snowhush.app. Repository https://github.com/mbezruchko/Snowhush, ID 1432136829. Stable v0.14.0 published 2026-11-25. Windows `Snowhush-Setup.exe` GitHub API SHA-256 `b24de67957f9036ed4d706e46126d28baca4a951bac3ccff747e933cb5ce25cf`. Linux-only `SHA256SUMS-linux` is not a Windows checksum. Publisher RELEASING.md describes the Windows installer as unsigned/per-user; no silent argument is documented. `Snowhush.exe --uninstall` is documented, but not a silent installer/uninstaller contract. The publisher website points to Store product `9P00NQMGBKGP`; package Publisher, PFN, signature and automated Store deployment need verification. Windows config path and backup/restore are unknown. **HOLD_FOR_REVIEW.** Sources checked 2026-12-02: https://github.com/mbezruchko/Snowhush/releases/tag/v0.14.0 ; https://github.com/mbezruchko/Snowhush/blob/main/RELEASING.md ; https://snowhush.app .

### 4.5 Nilesoft Shell

Publisher: Nilesoft / Mahmoud Gomaa. Official site https://nilesoft.org; download page https://nilesoft.org/download; repository https://github.com/moudey/Shell, ID 400920341. GitHub release v1.9.15 (published 2024-02-14) has no binary assets. Current official website version and v1.9.18 manifest are newer.

WinGet ID `Nilesoft.Shell`, manifest v1.9.18: https://github.com/microsoft/winget-pkgs/tree/master/manifests/n/Nilesoft/Shell/1.9.18. It maps to publisher-hosted versioned WiX MSI URLs:
- x64 `https://nilesoft.org/download/shell/1.9.18/setup-x64.msi`, SHA-256 `06a44d6831e2aab27d8913b312ab65c3e0b1be739d02f6f88edfb8747c74d8a4`
- x86 `https://nilesoft.org/download/shell/1.9.18/setup-x86.msi`, SHA-256 `4e1f8f3dd4b39bd9c08b9443c1260fea069e1ce827eaaa312be3d657aaecee96`
- arm64 `https://nilesoft.org/download/shell/1.9.18/setup-arm64.msi`, SHA-256 `46b64b58efd34af8139e3bb64ae02a6964a4e80d792be72abb3bca54db1edeff`

The manifest declares machine scope, `InstallerType: wix`, `/qn` silent, `/q` silent-with-progress, `ElevationRequirement: elevatesSelf`, ProductCode `{3025C475-D665-4288-99A8-3382654F7E11}`, minimum OS Windows 7. This is a useful package-manager fallback/corroboration, not a GitHub download path. Expected Authenticode signer identity, exact registry/shell integration, Explorer restart, silent uninstall and configuration backup still require verification. **HOLD_FOR_REVIEW** until signer and full lifecycle evidence are recorded. Sources checked 2026-12-02: https://nilesoft.org/download ; https://github.com/microsoft/winget-pkgs/tree/master/manifests/n/Nilesoft/Shell/1.9.18 .

### 4.6 Skydimo

Publisher footer identifies Shenzhen Light Universe Technology Co., Ltd. Official download page https://skydimo.com/en/download. The page lists Recommended v3.0.2 (release-note date 2026-05-19; Windows 10+) and Classic v1.2.1.526 (Windows 8+), with CDN URLs selected by a dynamic page. No canonical GitHub repo, stable release JSON/feed, WinGet package ID, upstream checksum, expected Authenticode signer or documented silent installer switch was verified. Treat Recommended and Classic as distinct product channels unless the publisher says otherwise. The guide recommends admin in some contexts; exact services, driver/device access, startup changes, uninstall and preset backup are unknown. **HOLD_FOR_REVIEW.** Sources checked 2026-12-02: https://skydimo.com/en/download ; https://skydimo.com/en/user-guide .

### 4.7 HyperHDR

Project: HyperHDR. Official repository https://github.com/awawa-dev/HyperHDR, ID 284335610. Stable v22.0.0.0 published 2026-09-01. Windows asset `HyperHDR-22.0.0-Windows-AMD64.exe`, SHA-256 `f9bb3681875a31ca584d6f279e1f3d6248bdf17c0ce8d4157efbcf301811cc98`. Upstream CODE_SIGNING_POLICY.md says stable and test Windows installers are signed with SignPath Foundation certificate; the expected Authenticode subject/thumbprint/chain must still be pinned and checked at install time.

The official Windows installation guide instructs uninstalling the previous version and using the setup wizard; no publisher-confirmed unattended switches were found. Do not apply community-suggested `/S`. Inventory service/port/firewall, capture, USB/serial hardware, drivers, startup and reboot behavior on Windows. Detect exact product registration/version and signed binary. LED layouts, device/server settings and config-safe upgrade are unresolved. **HOLD_FOR_REVIEW.** Sources checked 2026-12-02: https://github.com/awawa-dev/HyperHDR/releases/tag/v22.0.0.0 ; https://github.com/awawa-dev/HyperHDR/blob/master/CODE_SIGNING_POLICY.md ; https://awawa-dev.github.io/wiki/Installation.html .

### 4.8 Crest Dynamic Island

The bundled catalog has no website or repository ID. Similar candidates have been found but are not authorized source associations: `andrealo20/crest` (repo ID 1441776857) and `rishii-hub/crest` (repo ID 1467781978). The owner-provided `Fuwni/dynamic-island-windows` is also not a current bundled record. Do not infer the intended project by name. Until the owner binds the catalog ID to an exact publisher/repo and verifies Windows compatibility, release, architecture, signatures, installation procedure, detection and config lifecycle, no package may be downloaded. **HOLD_FOR_REVIEW.** Sources checked 2026-12-02: https://github.com/raynottt/sakutei/blob/main/src/config/default_tools.json ; candidates: https://github.com/andrealo20/crest ; https://github.com/rishii-hub/crest .

### 4.9 uWidgets

Bundled catalog has no website/repository identity. Distinct candidates include `creewick/uWidgets` (repo ID 819272160; beta default branch; stable v0.6.0 published 2024-10-03) and a separate NeoSparkX product with claimed Store ID `9NDGKTPBF48G`. The candidate creewick release includes `win-x86.zip`, `win-x64.zip`, `win-arm64.zip`; GitHub API asset digest is absent. README says .NET 8 prerequisite and data is stored in the portable folder; deleting that folder may delete user data. It also states CC BY-NC-SA 4.0, requiring a separate redistribution/license review. Owner must identify the intended product. **HOLD_FOR_REVIEW.** Sources checked 2026-12-02: https://github.com/creewick/uWidgets/releases/tag/v0.6.0 ; https://neosparkx.com/products/uwidgets .

### 4.10 Rainmeter

Publisher/project Rainmeter Project. Official site https://www.rainmeter.net; repository https://github.com/rainmeter/rainmeter, ID 3887375. Stable v4.5.28.3936 published 2026-10-12; GitHub asset `Rainmeter-4.5.28.exe`, SHA-256 `de6e010f8c28882bc28dcd8f319c899f34dfddec51e1e4dd4e7a23f68ebfe14d`. README credits SignPath Foundation/SignPath.io for code signing; exact signer certificate subject/thumbprint must be pinned and verified.

Official installation docs https://docs.rainmeter.net/manual/installing-rainmeter/ explicitly document `/S` for silent install, `/PORTABLE=1`, `/AUTOSTARTUP=0|1`, `/RESTART=0|1`, `/VERSION=32|64`, and `/D=path` (must be last). The docs say fully silent install requires an elevated command prompt; otherwise UAC is displayed. Therefore classification is elevated even if portable mode is selected. A no-startup plan should explicitly use `/AUTOSTARTUP=0`; don't let the default create a startup registration without showing it to the user.

Official update documentation https://docs.rainmeter.net/manual/installing-rainmeter/auto-update/ describes SHA-256 checking and UAC for Program Files. Standard uninstall is through Windows Add/Remove Programs; a silent uninstall contract was not established. Detect by exact product code/version and file path; portable installs require path identity. Default config paths: program `C:\\Program Files\\Rainmeter`, skins `%USERPROFILE%\\Documents\\Rainmeter\\Skins`, settings/layouts `%APPDATA%\\Rainmeter`; portable installs keep configuration in the chosen folder. Back up layouts, skins and settings before update/uninstall. Skins may contain executable code and require separate review. **AUTO_INSTALL_WITH_ELEVATION** (automated install/update path; silent uninstall remains a Stage 10/adapter gate). Sources checked 2026-12-02: https://github.com/rainmeter/rainmeter/releases/tag/v4.5.28.3936 ; https://docs.rainmeter.net/manual/installing-rainmeter/ ; https://docs.rainmeter.net/manual/installing-rainmeter/auto-update/ .

### 4.11 Lively Wallpaper

Publisher/project rocksdanister / lively-community. The original and current repository path refers to GitHub repository ID 201188122; current path https://github.com/lively-community/lively, prior owner path https://github.com/rocksdanister/lively. Stable v2.2.1.0 was published 2025-09-18; x64 asset `lively_setup_x86_full_v2210.exe`. WinGet ID `rocksdanister.LivelyWallpaper`, manifest v2.2.1.0: https://github.com/microsoft/winget-pkgs/tree/master/manifests/r/rocksdanister/LivelyWallpaper/2.2.1.0. The manifest identifies Inno, x64, machine scope, silent and silent-with-progress modes, Custom `/ALLUSERS`, ProductCode `{E3E43E1B-DEC8-44BF-84A6-243DBA3F2CB1}_is1`, SHA-256 `98F4E96BB8E2C416384EEAF48016EADAEA9DCE8263B8D212052775EBCF2D7E34`, VC++ 2015+ x64 and Edge WebView2 dependencies, and self-elevation.

The GitHub release remains the preferred source; the manifest is corroboration for this exact version. However, publisher-authored direct-GitHub switch guidance, exact package signer, data paths/export/backup and update/uninstall preservation were not sufficiently established. Lively offers in-app beta/testing channels; stable channel must exclude them. Do not infer generic Inno switches or silently switch release channel. **HOLD_FOR_REVIEW.** Sources checked 2026-12-02: https://github.com/lively-community/lively/releases/tag/v2.2.1.0 ; https://github.com/microsoft/winget-pkgs/tree/master/manifests/r/rocksdanister/LivelyWallpaper/2.2.1.0 .

### 4.12 TranslucentTB

Publisher/project TranslucentTB. App repository https://github.com/TranslucentTB/TranslucentTB, ID 78483432; official feed repository https://github.com/TranslucentTB/TranslucentTB.github.io. Stable release 2026.4 published 2026-11-25. GitHub assets include `bundle.msixbundle` digest `3d89c83636f5d8ac127b7dd754686957bf86dbf3dbd5d12cb3021d7d7d768d41`, `TranslucentTB.appinstaller` digest `e4cd53be878a90d93748fdebd7f5c202143c7c594eb58a4b6bb1915b671e470e`, and portable x64/arm64 ZIPs with separate digests.

The publisher's feed https://raw.githubusercontent.com/TranslucentTB/TranslucentTB.github.io/master/TranslucentTB.appinstaller identifies bundle `28017CharlesMilette.TranslucentTB`, Publisher `CN=04797BBC-C7BB-462F-9B66-331C81E27C0E`, version 2026.4.0.0 and GitHub release bundle URI. It declares Microsoft VCLibs/UWPDesktop dependencies for x64 and arm64 and Microsoft.UI.Xaml 2.8 x64/arm64 dependencies. Update settings include OnLaunch (24 hours), AutomaticBackgroundTask and ForceUpdateFromAnyVersion=true; the latter must be considered explicitly in SAKUTEI's package version policy rather than allowed to downgrade arbitrarily.

Microsoft documents the `Add-AppxPackage -AppInstallerFile` procedure; direct GitHub bundle deployment with verified dependencies is also possible after validating package signature, identity and dependency set. Detection is exact AppX package name, Publisher, PFN, version and architecture via Get-AppxPackage. User settings/export path and uninstall-data preservation still need Windows tests. **AUTO_INSTALL_SUPPORTED** for the official AppInstaller/MSIX deployment path, with publisher/package signature verification mandatory and a data-preservation test required before advertising the full lifecycle. Sources checked 2026-12-02: https://github.com/TranslucentTB/TranslucentTB/releases/tag/2026.4 ; https://github.com/TranslucentTB/TranslucentTB.github.io/blob/master/TranslucentTB.appinstaller ; https://learn.microsoft.com/en-us/powershell/module/appx/add-appxpackage?view=windows-11 .

### 4.13 WinDynamicDesktop — owner-requested catalog addition

Publisher: Timothy Johnson. Official website https://windd.info/. Official repository https://github.com/t1m0thyj/WinDynamicDesktop, repository ID 136674885. README states Windows 7 or newer and links to GitHub Releases, Microsoft Store product `9NM8N7DQ3Z5F` and WinGet. Stable v5.7.0 published 2026-06-16. v5.7.0-beta.1 published 2025-11-18 is prerelease and excluded from stable.

Stable release assets and GitHub API SHA-256:
- `WinDynamicDesktop_5.7.0_x86_Setup.exe`: `55947227a89ae254635aa0e1c1387b7f364bdb35aeb826bef7573f7e8ba40752`
- `WinDynamicDesktop_5.7.0_x64_Setup.exe`: `b3ff905d5fd7036542e11b04c0fd80daed0a0c80377fcce6ad240351e948205d`
- `WinDynamicDesktop_5.7.0_arm64_Setup.exe`: `32fdbb64bf4881a3f3abd58041bc52b6aa7d6faf1e0032a52250d6de06977707`
- release also provides per-architecture Portable EXEs and `checksums.txt`.

Upstream installer source `scripts/installer.iss` documents `PrivilegesRequired=lowest`, current-user install default, ProductCode `{D457A4A2-5B1B-4767-97DF-F8F4FD36875E}_is1`, optional tasks for Start with Windows and .ddw file association, and post-install app launch. The upstream Chocolatey helper `scripts/tools/chocolateyInstall.ps1` documents silent arguments `/VERYSILENT /SUPPRESSMSGBOXES /NORESTART /SP-`. WinGet fallback/corroboration ID `t1m0thyj.WinDynamicDesktop`, manifest v5.7.0: https://github.com/microsoft/winget-pkgs/tree/master/manifests/t/t1m0thyj/WinDynamicDesktop/5.7.0. The manifest maps the exact GitHub release assets/hashes and documents the per-user custom switch `/CURRENTUSER /NORESTART /RESTARTAPPLICATIONS`; it also identifies the ProductCode and per-architecture scope. Preferred SAKUTEI path is the direct GitHub asset, with only reviewed per-user/silent arguments and exact asset hash. The all-users `/ALLUSERS` path is not approved until expected signer and elevation are separately reviewed.

The Inno script declares Start with Windows and .ddw association tasks without an unchecked flag, so these are default-selected; the desktop shortcut is unchecked. The [Run] section launches the app after install. The review plan must disclose startup registration, .ddw association and post-install launch; do not suppress or simulate user choices. The uninstaller offers a prompt that can delete scripts, themes, `settings.json`, logs and the .pth marker. SAKUTEI must preserve data by default and never auto-answer Yes. Per-user data roots and exact portable config semantics require Windows validation. The MSIX manifest declares package identity `38719TimothyJohnson.WinDynamicDesktop`, Publisher `CN=3C822DA5-D64C-40A9-A84A-5502C3EDD8CD`, minimum Windows Desktop build 10.0.14393.0 and `runFullTrust`/location capabilities; Store route is separate and must validate package signature.

**AUTO_INSTALL_SUPPORTED** for exact release per-user install path, conditional on asset hash and signature policy; do not use all-users install by default. Sources checked 2026-12-02: https://github.com/t1m0thyj/WinDynamicDesktop/releases/tag/v5.7.0 ; https://github.com/t1m0thyj/WinDynamicDesktop/blob/main/scripts/installer.iss ; https://github.com/t1m0thyj/WinDynamicDesktop/blob/main/scripts/tools/chocolateyInstall.ps1 ; https://github.com/microsoft/winget-pkgs/tree/master/manifests/t/t1m0thyj/WinDynamicDesktop/5.7.0 .

## 5. GitHub-first release and package identity contract

For every catalog integration, store an audited association keyed by stable SAKUTEI catalog ID:
- canonical publisher and publisher-domain identity;
- immutable GitHub repository numeric ID and current owner/name (plus reviewed aliases only);
- exact upstream product ID, WinGet ID or Store product ID, when applicable;
- stable release channel, supported Windows builds and architectures;
- exact allowed package formats, asset names and selection rules;
- expected MSI ProductCode, MSIX identity/Publisher/PFN, EXE product metadata or SAKUTEI portable path;
- expected signer/publisher and certificate rollover policy;
- checksum source, algorithm and expected digest;
- fixed documented install/update/uninstall procedure, scope and privilege;
- detection markers, configuration paths and backup/restore behavior;
- research date, evidence URLs, confidence and owner review.

GitHub resolver:
1. Query only the audited repository ID/association. Compare the numeric repository ID and owner. An unreviewed transfer/rename or changed ID is a hard stop.
2. Read official Releases API metadata. Select only `draft=false` and `prerelease=false` for stable. Record tag/version, `published_at`, `created_at`, `updated_at` and retrieval time separately.
3. Select an exact allowlisted asset for architecture/OS. Reject source archives, unrecognized assets, test variants, duplicate candidates and preview builds.
4. Use the exact asset URL from release metadata. Require HTTPS; validate redirect hops and final hosts against the reviewed GitHub release-asset allowlist. Reject downgrade or unrelated redirect.
5. Download into a protected SAKUTEI-owned staging directory. Compute SHA-256 and compare with the expected GitHub asset digest or publisher checksum. Check Authenticode/MSIX signature and expected publisher identity; a digest is integrity evidence, not a publisher signature.
6. Use only the fixed source-controlled procedure associated with that exact package/version. No arguments come from user-provided catalog text or release notes.
7. Re-read installed Windows inventory and verify exact identity, version, architecture and path before reporting success.

Fallbacks:
- If the publisher has no suitable GitHub release asset, use an official publisher endpoint/feed with documented metadata and a reviewed domain/redirect allowlist.
- If GitHub and official website do not provide a viable unattended route, evaluate a verified package-manager manifest as a secondary path. Check exact package ID/version, Publisher, upstream URL, InstallerUrl host, format, arch, scope, switches, dependencies, ProductCode/PFN, hash and signer. A manifest is not a publisher signature.
- Never authorize an executable from arbitrary search results, display-name similarity, mirrors or a guessed URL.

## 6. Detection, updates, uninstall and configuration

Prefer exact Windows identities:
- MSI: ProductCode, DisplayVersion, exact scope and install location.
- MSIX: PackageName, Publisher, PFN, version, architecture and dependencies.
- EXE: uninstall registration/ProductCode plus executable file version and validated signature.
- Portable: SAKUTEI-managed path plus executable identity/hash/version.
- Package manager: exact approved package ID/version only as a corroborating inventory source.

Do not detect by fuzzy display-name or process-name match. Distinguish stable/beta channel, x86/x64/arm64 and per-user/machine installations. A zero exit code or existing process is not sufficient.

Before update/uninstall, enumerate program files separately from user configuration. Back up data before schema migration or destructive change. Preserve wallpapers, skins, themes, presets, layouts, scripts, mod source/settings and user files by default. Uninstall removes the application only; user-data deletion requires a separate explicit user choice. For any integration whose uninstaller can delete user data, use an audited preservation procedure or do not automate uninstall.

## 7. TSUGU implementation reference

The owner supplied https://github.com/raynottt/tsugu-windows-toolkit as an existing project reference. Source reviewed on 2026-12-02:
- serialized operation queue and progress/cancel behavior: https://github.com/raynottt/tsugu-windows-toolkit/blob/main/src/TSUGU.Core/Packages/Operations/PackageOperationQueue.cs
- exact installed inventory: https://github.com/raynottt/tsugu-windows-toolkit/blob/main/src/TSUGU.Core/Packages/Operations/InstalledInventory.cs
- install/update/uninstall operations: https://github.com/raynottt/tsugu-windows-toolkit/blob/main/src/TSUGU.Core/Packages/Operations/InstallationService.cs
- exact source/package matching: https://github.com/raynottt/tsugu-windows-toolkit/blob/main/src/TSUGU.Core/Repair/InstallerSources.cs
- Authenticode/revocation/publisher checks: https://github.com/raynottt/tsugu-windows-toolkit/blob/main/src/TSUGU.Core/Repair/InstallerTrust.cs
- non-elevated app plus narrow AdminHost: https://github.com/raynottt/tsugu-windows-toolkit/blob/main/docs/architecture.md

Useful design precedents are one FIFO queue with duplicate-resource rejection, exact installed inventory rather than fuzzy name matching, per-item progress/results/cancel state, package/hash/signature/publisher verification, and a narrowly scoped helper for operations requiring UAC. SAKUTEI should reuse principles, not add TSUGU dependencies or copy implementation in this documentation-only phase. Keep Rust 2024, eframe/egui, WGPU/egui-prismglass and the existing SQLite/catalog architecture.

## 8. Conclusion

The normal SAKUTEI path is direct official GitHub Releases discovery and download, followed by publisher/source identity, package, architecture, SHA-256 and signature validation, fixed documented automated execution, and installed-state verification. Official publisher website or package-manager fallback is only used where GitHub does not provide a viable documented route. Rainmeter requires narrow elevation for fully silent install; TranslucentTB and WinDynamicDesktop have non-machine-scope automated candidates. All other integrations remain HOLD_FOR_REVIEW. No entry may silently become an interactive installer or manual website link.
