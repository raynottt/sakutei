# SAKUTEI — Official source discovery and automated installation research

**Research date:** 2026-12-02  
**Repository:** raynottt/sakutei, main branch at audit start  
**Catalog file:** \`src/config/default_tools.json\`  
**Scope at audit start:** 12 bundled entries. At the owner's request, WinDynamicDesktop is added to the bundled catalog in this change, making 13 audited entries. The three extra names in the original prompt (dynamic-island-windows, liquid-desktop and WinGlass) were not in the checked-in catalog and are not added.

## 1. Executive decision

SAKUTEI's preferred installation channel is **the official upstream GitHub Releases page and release API**, with download of the exact release asset directly from the audited repository. A package-manager manifest may corroborate a package identity, digest or documented installer mode; WinGet is not the default resolver or installer. If the publisher does not publish a usable GitHub release, consult its official website/documented endpoint next. A verified package-manager distribution is a fallback, not the assumed primary path.

This preference does not lower the verification standard. A direct GitHub download is not trusted merely because it comes from GitHub. The repository ID, upstream publisher association, stable release, exact asset, architecture, integrity evidence, installation procedure and resulting installed identity must all match the audited record.

| Classification | Count | Integrations |
|---|---:|---|
| AUTO_INSTALL_SUPPORTED | 3 | Oyenza Studio, Rainmeter, WinDynamicDesktop |
| AUTO_INSTALL_WITH_ELEVATION | 1 | Nilesoft Shell |
| HOLD_FOR_REVIEW | 9 | Seelen UI, Windhawk, Snowhush, Skydimo, HyperHDR, Crest Dynamic Island, uWidgets, Lively Wallpaper, TranslucentTB |
| UNSUPPORTED | 0 | — |
| OWNER_APPROVED_MANUAL_EXCEPTION | 0 | — |

The statuses are scoped to the exact path described for each row. They do not mean that an installer has been executed or runtime behavior validated. No installer was downloaded or executed in this stage. No owner-approved interactive fallback was granted. An entry on HOLD must not be displayed as fully supported and must not be silently redirected to an interactive installer.

### Current catalog reconciliation

The original checked-in catalog held Seelen UI, Windhawk, Oyenza Studio, Snowhush, Nilesoft Shell, Skydimo, HyperHDR, Crest Dynamic Island, uWidgets, Rainmeter, Lively Wallpaper and TranslucentTB. Rainmeter was present but omitted from the supplied list. The supplied list also named dynamic-island-windows, liquid-desktop and WinGlass, none of which was in the checked-in configuration. WinDynamicDesktop is now added as a requested thirteenth bundled entry.

## 2. Research method and channel priority

Sources were checked on 2026-12-02. Release publication dates below are GitHub \`published_at\` values, not repository commit dates. A manifest version date is not described as a GitHub release date. For GitHub projects, the immutable numeric repository ID is recorded where available; a changed owner/name path or repository ID is an identity event requiring review.

Channel priority for SAKUTEI:

1. Official GitHub repository and its stable GitHub Releases API. Download the exact asset from that release, not from a search result, fork or mirror.
2. Official publisher website and documented versioned endpoint or feed, where the upstream project does not provide a usable GitHub package asset.
3. An officially maintained and identity-matched package-manager manifest, such as WinGet. Use only as fallback or corroborating evidence; never let an arbitrary package ID replace the audited upstream identity.
4. Another publisher-documented channel such as Microsoft Store.

Stable means \`draft=false\` and \`prerelease=false\`. Alpha, beta, nightly, development and test releases are excluded from the normal release channel unless a user explicitly selects a separately approved preview channel. A repository archive ZIP is not automatically a distributable application package.

A GitHub release asset's \`digest\` is useful for byte-integrity validation but is not a publisher signature. If GitHub does not expose a digest, SAKUTEI needs an upstream-published checksum or another audited source, such as a matching official manifest. Hashes hosted beside the same asset do not independently establish publisher identity.

## 3. Integration matrix

| Catalog entry | Canonical upstream source / stable identity | Release and package evidence | Installation assessment | Status |
|---|---|---|---|---|
| Seelen UI | Seelen; \`eythaann/Seelen-UI\`, repo ID 758623687; https://github.com/eythaann/Seelen-UI | Stable release API; v2.8.12 (2026-12-02), x64/arm64 setup EXEs and MSIX assets; WinGet \`Seelen.SeelenUI\` manifest v2.8.11 is behind | Package and signatures/hashes are discoverable, but a publisher-documented unattended EXE procedure and a verified current MSIX identity/capability path are not yet established | HOLD_FOR_REVIEW |
| Windhawk | Ramen Software; \`ramensoftware/windhawk\`, repo ID 448262991; https://github.com/ramensoftware/windhawk | Stable v1.7.3 (2025-12-08); setup and offline setup EXEs. v2.0.0-beta.1 (2026-11-28) is a prerelease and excluded. WinGet ID \`RamenSoftware.Windhawk\` | WinGet manifest corroborates \`/S /STANDARD\`, x86 installer and SHA-256, but stable upstream publisher documentation/signature and direct-GitHub unattended procedure are not sufficiently evidenced for an elevated run. Stable mod automation is also not available from the beta CLI evidence | HOLD_FOR_REVIEW |
| Oyenza Studio | Lucas Cadalora / Oyenza; \`lucacadalora/oyenza-studio\`, repo ID 1431613937; https://github.com/lucacadalora/oyenza-studio | v0.2.30 (2026-11-10); official portable ZIP and setup EXE; portable asset has GitHub SHA-256 digest | Deploy only the official x64 portable ZIP, verify digest, inspect executable architecture, and place in a SAKUTEI-owned per-user app directory. Do not run its interactive setup EXE | AUTO_INSTALL_SUPPORTED |
| Snowhush | mbezruchko; \`mbezruchko/Snowhush\`, repo ID 1432136829; https://github.com/mbezruchko/Snowhush | v0.14.0 (2026-11-25); \`Snowhush-Setup.exe\`; GitHub digest present. Publisher also advertises Store product 9P00NQMGBKGP | Publisher describes per-user install and an uninstall command, but no unattended EXE argument was established. Store package identity/signature and an unattended Store path still need validation | HOLD_FOR_REVIEW |
| Nilesoft Shell | Nilesoft / Mahmoud Gomaa; \`moudey/Shell\`, repo ID 400920341; https://github.com/moudey/Shell; official site https://nilesoft.org | GitHub release tag v1.9.15 is old and has no binary assets. Official website/WinGet v1.9.18 offers x64/x86/arm64 WiX MSI. WinGet ID \`Nilesoft.Shell\` | No current GitHub installer asset. Use official versioned MSI URLs from nilesoft.org, with the exact WinGet manifest SHA-256 and documented manifest silent switch \`/qn\`; machine scope self-elevates | AUTO_INSTALL_WITH_ELEVATION |
| Skydimo | Shenzhen Light Universe Technology Co., Ltd.; official publisher domain https://skydimo.com | Official download page advertises Recommended v3.0.2 and Classic v1.2.1.526; URLs are dynamic/versioned CDN endpoints | No stable release API/feed, package ID, published checksum, unattended switch or verified signer established. Two product channels must remain distinct | HOLD_FOR_REVIEW |
| HyperHDR | HyperHDR project; \`awawa-dev/HyperHDR\`, repo ID 284335610; https://github.com/awawa-dev/HyperHDR | Stable v22.0.0.0 (2026-09-01); Windows AMD64 EXE; GitHub digest present. Upstream states Windows installers are code-signed by SignPath Foundation | No publisher-documented unattended install/update/uninstall procedure established. Confirm exact Authenticode subject and hardware/service side effects before elevation | HOLD_FOR_REVIEW |
| Crest Dynamic Island | Bundled entry has no website or verified repository identity | A similarly named \`rishii-hub/crest\` repository exists, but no evidence links it to the catalog entry | Name similarity is not publisher proof. Do not adopt the candidate repository, download or package based on the title | HOLD_FOR_REVIEW |
| uWidgets | Bundled entry has no website. Candidate \`creewick/uWidgets\`, repo ID 819272160, is unconfirmed | Candidate v0.6.0 (2024-10-03), ZIPs \`win-x64.zip\`, \`win-arm64.zip\`, \`win-x86.zip\`; no GitHub API digest | Candidate README describes extraction/portable use and .NET 8 prerequisite, but catalog-to-repository identity is unapproved, assets lack release digest, and delete-folder uninstall can delete local data | HOLD_FOR_REVIEW |
| Rainmeter | Rainmeter Project; \`rainmeter/rainmeter\`, repo ID 3887375; https://github.com/rainmeter/rainmeter; https://www.rainmeter.net | v4.5.28.3936 (2026-10-12); official GitHub EXE; official docs describe \`/S\`, \`/PORTABLE=1\`, \`/AUTOSTARTUP=0\`, \`/RESTART=0\` | Use GitHub release asset in documented portable mode. Install to an app-owned per-user directory, with startup disabled by default. No elevation needed for this portable path | AUTO_INSTALL_SUPPORTED |
| Lively Wallpaper | rocksdanister / lively-community; repo ID 201188122; https://github.com/lively-community/lively | Stable v2.2.1.0 (2025-09-18); x64 Inno EXE; WinGet ID \`rocksdanister.LivelyWallpaper\`; manifest SHA-256 and dependencies | GitHub release asset is canonical, but the upstream unattended switch contract and user-data migration/uninstall preservation are not yet documented sufficiently. WinGet manifest is a fallback lead, not authority to infer generic Inno switches | HOLD_FOR_REVIEW |
| TranslucentTB | TranslucentTB project; \`TranslucentTB/TranslucentTB\`, repo ID 78483432; https://github.com/TranslucentTB/TranslucentTB | Stable 2026.4 (2026-11-25); MSIX bundle, App Installer descriptor, portable x64/arm64 ZIPs; GitHub digests present; Store ID 9PF4KZ2VN4W9 | Direct MSIX deployment may be viable, but package identity, Publisher subject, capabilities, minimum OS and documented App Installer contract are not fully reviewed | HOLD_FOR_REVIEW |
| WinDynamicDesktop | Timothy Johnson; \`t1m0thyj/WinDynamicDesktop\`, repo ID 136674885; https://github.com/t1m0thyj/WinDynamicDesktop; https://windd.info | Stable v5.7.0 (2026-06-16); x86/x64/arm64 Setup and Portable EXEs; release checksums file and GitHub SHA-256 digests. WinGet ID \`t1m0thyj.WinDynamicDesktop\` is corroborating identity | Direct GitHub per-user Inno setup is publisher-defined. Upstream installer script and Chocolatey helper document silent arguments; manifest confirms per-user scope, product code and per-arch hashes. Keep all-users elevation disabled until signing identity is verified | AUTO_INSTALL_SUPPORTED |

## 4. Per-integration evidence and implementation notes

### 4.1 Seelen UI

Canonical publisher: Seelen / Eythaan. Website: https://seelen.io/apps/seelen-ui. Repository: https://github.com/eythaann/Seelen-UI (ID 758623687). Release API: https://api.github.com/repos/eythaann/Seelen-UI/releases/latest. Stable v2.8.12 published 2026-12-02; the release supplies x64 and arm64 setup EXEs and MSIX assets. Do not select preview or alternative “fixed” assets unless their semantics are documented.

WinGet ID: \`Seelen.SeelenUI\`. Its checked v2.8.11 manifest is older than upstream v2.8.12: https://github.com/microsoft/winget-pkgs/tree/master/manifests/s/Seelen/SeelenUI/2.8.11. The manifest lists x64 and arm64 MSIX plus machine-scope Nullsoft EXEs; MSIX minimum OS build 10.0.17763.0, package family \`Seelen.SeelenUI_p6yyn03m1894e\`, restricted capabilities \`runFullTrust\` and \`unvirtualizedResources\`, and SHA-256/SignatureSha256 fields. These previous-version details must not be silently applied to v2.8.12.

No publisher-authored silent argument set for the latest EXE was established. A package-family name and SignatureSha256 from a previous manifest do not verify the latest release's signer. Do not infer \`/S\`. The latest package should be reviewed at the MSIX manifest/signature level before Add-AppxPackage is adopted. Machine registration, taskbar behavior, Explorer interaction and data migrations need Windows validation. Detect by exact package family or exact Apps & Features product identity and version, not process name. Exact Windows configuration/export paths remain unknown; preserve all data. Classification: HOLD_FOR_REVIEW. Evidence checked 2026-12-02: https://github.com/eythaann/Seelen-UI/releases/tag/v2.8.12 ; https://github.com/microsoft/winget-pkgs/tree/master/manifests/s/Seelen/SeelenUI/2.8.11 .

### 4.2 Windhawk platform

Publisher: Ramen Software. Repository ID 448262991. Stable release v1.7.3 published 2025-12-08; assets \`windhawk_setup.exe\` and \`windhawk_setup_offline.exe\`. The newer v2.0.0-beta.1 published 2026-11-28 is explicitly a prerelease and not the stable channel. WinGet ID \`RamenSoftware.Windhawk\`, manifest v1.7.3: https://github.com/microsoft/winget-pkgs/tree/master/manifests/r/RamenSoftware/Windhawk/1.7.3. It lists Nullsoft, x86 setup, \`/S /STANDARD\`, elevation required and SHA-256 \`5116CC1703384AAC88B8D7A3B57F172AEA5DA32B6DF7355FB2F8247D23813C8F\`.

The manifest is secondary corroboration. For a GitHub-first implementation, resolve stable version via the official GitHub API and download the exact stable asset directly from that repository; compare its hash with the audited manifest value. Do not use the v2 beta CLI to claim stable automated mod installation. Platform installation is not enough to approve mods. Windhawk injects/loads compiled mod code into target processes; each mod is its own security and compatibility decision. Detect exact installed version and platform data root; preserve source, settings and mod configurations through update/uninstall. The expected signing subject, stable unattended switch contract and system-wide side-effect inventory require further validation. Classification: HOLD_FOR_REVIEW. Evidence checked 2026-12-02: https://github.com/ramensoftware/windhawk/releases/tag/v1.7.3 ; https://github.com/ramensoftware/windhawk/releases/tag/2.0.0-beta.1 ; WinGet manifest above.

### 4.3 Oyenza Studio

Publisher: Lucas Cadalora / Oyenza. Repository ID 1431613937. Stable v0.2.30 published 2026-11-10. The release offers a Windows setup EXE and \`Oyenza-Studio-0.2.30-portable.zip\`; the portable asset's GitHub SHA-256 is \`83bd2db4be18480a179fa14883cc182cf29378d1b5e51f84225241ea586e312f\`. The upstream README documents the portable distribution and identifies the application executable. It also states the Windows build is unsigned and SmartScreen may warn.

Use only the portable ZIP from the exact release and only after checking its digest and executable architecture. Extract to a SAKUTEI-owned per-user application folder, never Program Files and never an elevated context. Do not run the interactive setup EXE. Publisher documentation identifies user data under \`%APPDATA%\\Poni\` and cache/log data under \`%LOCALAPPDATA%\\Poni\`; preserve both during update/uninstall. Verify installed version from executable metadata and the exact SAKUTEI-managed path. No installer service, driver or machine registry changes are expected from the chosen portable deployment, but Windows runtime validation remains pending. Because the binary is unsigned, this path is permitted only as non-elevated deployment with a release digest; missing/mismatched digest blocks installation. Classification: AUTO_INSTALL_SUPPORTED. Evidence checked 2026-12-02: https://github.com/lucacadalora/oyenza-studio/releases/tag/v0.2.30 ; https://github.com/lucacadalora/oyenza-studio .

### 4.4 Snowhush

Publisher: mbezruchko. Repository ID 1432136829. Stable v0.14.0 published 2026-11-25; Windows asset \`Snowhush-Setup.exe\` has GitHub digest \`b24de67957f9036ed4d706e46126d28baca4a951bac3ccff747e933cb5ce25cf\`. Publisher release notes document a per-user installer and the uninstall command \`Snowhush.exe --uninstall\`, and state that the Windows build is unsigned. The publisher website sends Windows users to Store product 9P00NQMGBKGP; its package publisher, family, signature and unattended deployment path have not yet been audited.

No unattended switch is documented for the GitHub EXE. Do not infer a framework's default switch. The Store path is a promising alternative but must be verified at the AppX manifest/signer level. Windows configuration paths and export/backup behavior are unknown. Preserve settings and user content. Classification: HOLD_FOR_REVIEW. Evidence checked 2026-12-02: https://github.com/mbezruchko/Snowhush/releases/tag/v0.14.0 ; https://github.com/mbezruchko/Snowhush/blob/main/RELEASING.md ; https://snowhush.app .

### 4.5 Nilesoft Shell

Publisher: Nilesoft / Mahmoud Gomaa. Official repository ID 400920341: https://github.com/moudey/Shell. The GitHub release tag v1.9.15 is dated 2024-02-14 and has no binary assets; it is not the current package source. Official website: https://nilesoft.org. WinGet ID \`Nilesoft.Shell\`, manifest v1.9.18: https://github.com/microsoft/winget-pkgs/tree/master/manifests/n/Nilesoft/Shell/1.9.18.

That manifest maps versioned official URLs on nilesoft.org to WiX MSI packages for x64, x86 and arm64, declares Windows 7 minimum, machine scope, self-elevation, MSI product code \`{3025C475-D665-4288-99A8-3382654F7E11}\`, and documented installer switches \`/qn\` (silent) and \`/q\` (silent with progress). SHA-256 values:
- x64: \`06a44d6831e2aab27d8913b312ab65c3e0b1be739d02f6f88edfb8747c74d8a4\`
- x86: \`4e1f8f3dd4b39bd9c08b9443c1260fea069e1ce827eaaa312be3d657aaecee96\`
- arm64: \`46b64b58efd34af8139e3bb64ae02a6964a4e80d792be72abb3bca54db1edeff\`

There is no current GitHub installer asset, so this is an explicitly secondary official website/manifest route. Download only from the versioned nilesoft.org domain and compare the selected architecture's hash before invoking MSI. Machine-scope context-menu registration requires elevation. Detect by MSI ProductCode and DisplayVersion; use the MSI uninstall registration, not a guessed executable. Back up the user's documented shell configuration before upgrade; exact active paths and migration details still require confirmation. Classification: AUTO_INSTALL_WITH_ELEVATION. Evidence checked 2026-12-02: https://nilesoft.org/download ; https://github.com/microsoft/winget-pkgs/tree/master/manifests/n/Nilesoft/Shell/1.9.18 .

### 4.6 Skydimo

Publisher: Shenzhen Light Universe Technology Co., Ltd., identified by the publisher website footer. Official domain: https://skydimo.com. The download page exposes Recommended v3.0.2 (Windows 10+) and Classic v1.2.1.526 (Windows 8+), with dynamic/versioned CDN URLs. No official GitHub repository, stable JSON release manifest/feed, package ID, silent installer arguments, published SHA-256 or verified Authenticode signer was established. Do not conflate Recommended and Classic product channels. Device profiles, lighting layouts, startup behavior, drivers/services, update/uninstall and configuration locations remain unknown. Classification: HOLD_FOR_REVIEW. Evidence checked 2026-12-02: https://skydimo.com/en/download .

### 4.7 HyperHDR

Publisher/project: HyperHDR, repository ID 284335610, https://github.com/awawa-dev/HyperHDR. Stable v22.0.0.0 published 2026-09-01; Windows asset \`HyperHDR-22.0.0-Windows-AMD64.exe\`, GitHub digest \`f9bb3681875a31ca584d6f279e1f3d6248bdf17c0ce8d4157efbcf301811cc98\`. Upstream README states Windows installers are code-signed by SignPath Foundation and points to a signing policy. The precise Authenticode subject/certificate expected by SAKUTEI still needs recording.

No publisher-documented unattended arguments or automated uninstall/update procedure were verified. Do not infer \`/S\`. Different HyperHDR setups may interact with USB/serial capture hardware, screen capture, services or startup; inventory the exact side effects before a privileged adapter is designed. Preserve LED layouts, device and server configuration. Classification: HOLD_FOR_REVIEW. Evidence checked 2026-12-02: https://github.com/awawa-dev/HyperHDR/releases/tag/v22.0.0.0 ; https://github.com/awawa-dev/HyperHDR/blob/master/CODE_SIGNING_POLICY.md .

### 4.8 Crest Dynamic Island

The bundled record has no website. Its description says source and Windows compatibility remain under review. A similarly named repository \`rishii-hub/crest\` (repo ID 1467781978) and its v1.8.2 releases cannot be associated with this catalog record on name similarity alone. The three separately suggested repositories in the prompt are also not proof of source identity. No package, supported architecture, install procedure, publisher, update, uninstall, detection or configuration evidence is approved. Classification: HOLD_FOR_REVIEW. Evidence checked 2026-12-02: https://github.com/raynottt/sakutei/blob/main/src/config/default_tools.json ; candidate-only: https://github.com/rishii-hub/crest/releases/tag/v1.8.2 .

### 4.9 uWidgets

The catalog record has no website. Candidate repository \`creewick/uWidgets\` (repo ID 819272160; default branch beta) is not yet approved as the intended publisher source. Its stable v0.6.0 release (2024-10-03) contains \`win-arm64.zip\`, \`win-x64.zip\` and \`win-x86.zip\`; GitHub release API digests are null. The candidate README describes a portable extraction path and .NET 8 prerequisite. It says settings/data remain inside the application folder, meaning deletion of that folder can delete user data. The repository's license is CC BY-NC-SA 4.0; do not redistribute without a license decision.

Because the catalog-to-repository relationship is unconfirmed and release integrity is insufficient, no package may be installed. If the owner confirms this exact upstream, re-audit current maintenance, release channel, archive digest, executable identity and safe data backup. Classification: HOLD_FOR_REVIEW. Evidence checked 2026-12-02: https://github.com/creewick/uWidgets/releases/tag/v0.6.0 .

### 4.10 Rainmeter

Publisher: Rainmeter Project. Repository ID 3887375: https://github.com/rainmeter/rainmeter. Latest stable v4.5.28.3936 published 2026-10-12; GitHub asset \`Rainmeter-4.5.28.exe\`, SHA-256 \`de6e010f8c28882bc28dcd8f319c899f34dfddec51e1e4dd4e7a23f68ebfe14d\`. Official installer documentation explicitly documents \`/S\` silent mode, \`/PORTABLE=1\`, \`/AUTOSTARTUP=0|1\`, \`/RESTART=0|1\`, \`/VERSION=32|64\`, and \`/D=path\` (must be last). For SAKUTEI, use the GitHub asset, \`/S /PORTABLE=1 /AUTOSTARTUP=0 /RESTART=0\`, with a per-user path owned by SAKUTEI. This keeps Rainmeter configuration in the managed portable folder and avoids registry/startup mutations; no elevation is required. Do not use machine installation by default.

Detect exact executable path, product metadata and version. Preserve \`Skins\`, \`Rainmeter.ini\`, layouts and other user skin/configuration files before updates or uninstall. Portable installs have no standard registry/Start Menu registration, so process-name detection is insufficient. The official docs describe Add/Remove Programs uninstall for standard installs; for SAKUTEI's portable path, uninstall is removal of the managed application directory only after backing up config and skins. Classification: AUTO_INSTALL_SUPPORTED. Evidence checked 2026-12-02: https://github.com/rainmeter/rainmeter/releases/tag/v4.5.28.3936 ; https://docs.rainmeter.net/manual/installing-rainmeter/ ; https://docs.rainmeter.net/manual/installing-rainmeter/auto-update/ .

### 4.11 Lively Wallpaper

Publisher: rocksdanister / lively-community. The repository numeric ID is 201188122; its current path is https://github.com/lively-community/lively (the former rocksdanister path is a transfer alias). Latest stable observed v2.2.1.0, published 2025-09-18; x64 asset \`lively_setup_x86_full_v2210.exe\`. WinGet ID \`rocksdanister.LivelyWallpaper\`, manifest v2.2.1.0: https://github.com/microsoft/winget-pkgs/tree/master/manifests/r/rocksdanister/LivelyWallpaper/2.2.1.0. The manifest describes Inno Setup, x64, machine scope, self-elevation, SHA-256 \`98F4E96BB8E2C416384EEAF48016EADAEA9DCE8263B8D212052775EBCF2D7E34\`, product code \`{E3E43E1B-DEC8-44BF-84A6-243DBA3F2CB1}_is1\`, and dependencies Microsoft VC++ 2015+ x64 and Edge WebView2 Runtime.

The stable GitHub release is the release authority. The WinGet manifest is a fallback/corroboration; it does not establish a publisher-documented direct installer switch set. Do not infer generic Inno arguments or elevate an unverified installer. The publisher supports beta/testing channels inside the app; SAKUTEI stable must ignore those. Wallpaper libraries, playlists, settings and imported files need an explicit backup/restore inventory. Classification: HOLD_FOR_REVIEW. Evidence checked 2026-12-02: https://github.com/lively-community/lively/releases/tag/v2.2.1.0 ; manifest URL above.

### 4.12 TranslucentTB

Publisher/project: TranslucentTB, repository ID 78483432: https://github.com/TranslucentTB/TranslucentTB. Stable release 2026.4 published 2026-11-25 includes \`bundle.msixbundle\`, \`TranslucentTB.appinstaller\`, and portable x64/arm64 ZIPs, with GitHub API SHA-256 digests. The publisher identifies Store product 9PF4KZ2VN4W9.

MSIX deployment through Windows package APIs may provide a clean automated path, but before approval SAKUTEI must record the bundle's exact identity Publisher subject, PackageFamilyName, architecture support, minimum OS, capabilities, signature validation and App Installer update URI. Do not assume the GitHub asset signature is valid from the repository alone; use Windows package signature verification and compare the Publisher field against the audited publisher. Portable startup/configuration behavior is also unresolved. Classification: HOLD_FOR_REVIEW. Evidence checked 2026-12-02: https://github.com/TranslucentTB/TranslucentTB/releases/tag/2026.4 ; https://www.microsoft.com/store/apps/9PF4KZ2VN4W9 .

### 4.13 WinDynamicDesktop — newly added at owner request

Publisher: Timothy Johnson. Repository ID 136674885: https://github.com/t1m0thyj/WinDynamicDesktop. Official site: https://windd.info. The README states Windows 7 or newer and links to GitHub releases, Microsoft Store product 9NM8N7DQ3Z5F and WinGet. Latest stable v5.7.0 was published 2026-06-16; v5.7.0-beta.1 is a prerelease and must be excluded.

GitHub release v5.7.0 contains:
- \`WinDynamicDesktop_5.7.0_x86_Setup.exe\` — SHA-256 \`55947227a89ae254635aa0e1c1387b7f364bdb35aeb826bef7573f7e8ba40752\`
- \`WinDynamicDesktop_5.7.0_x64_Setup.exe\` — SHA-256 \`b3ff905d5fd7036542e11b04c0fd80daed0a0c80377fcce6ad240351e948205d\`
- \`WinDynamicDesktop_5.7.0_arm64_Setup.exe\` — SHA-256 \`32fdbb64bf4881a3f3abd58041bc52b6aa7d6faf1e0032a52250d6de06977707\`
- architecture-matched portable single-file EXEs and a \`checksums.txt\` release asset.

The WinGet corroboration ID is \`t1m0thyj.WinDynamicDesktop\`, manifest v5.7.0: https://github.com/microsoft/winget-pkgs/tree/master/manifests/t/t1m0thyj/WinDynamicDesktop/5.7.0. This manifest independently lists the same official GitHub release URLs, architecture, SHA-256, Inno installer type, user/machine scope and product code \`{D457A4A2-5B1B-4767-97DF-F8F4FD36875E}_is1\`.

The publisher's \`scripts/installer.iss\` defines \`PrivilegesRequired=lowest\`, permits a privilege override, and uses Inno Setup. The upstream \`scripts/tools/chocolateyInstall.ps1\` documents silent arguments \`/VERYSILENT /SUPPRESSMSGBOXES /NORESTART /SP-\`. For the non-elevated default, use \`/CURRENTUSER\`; the manifest documents that custom switch for user scope. Do not use \`/ALLUSERS\` until signer identity and elevated execution are separately approved. The source installer defines the default optional tasks: Start with Windows and .ddw file association are selected; desktop shortcut is unchecked. It also declares application close/restart behavior. These planned changes must be visible in the review screen; do not silently suppress them.

The same Inno script defines ProductCode \`{D457A4A2-5B1B-4767-97DF-F8F4FD36875E}_is1\`; the uninstall code may delete themes, scripts, settings.json and log data only after prompting. SAKUTEI must preserve those files by default, back them up before update, and never request data deletion during routine uninstall. The Windows app is a .NET 10 desktop application; release assets offer x86, x64 and arm64. Exact Windows data roots and app process-close behavior need runtime validation. Authenticode publisher identity was not independently verified in this research, so the approved path is non-elevated per-user only; a missing/mismatched GitHub asset digest blocks installation. Classification: AUTO_INSTALL_SUPPORTED. Evidence checked 2026-12-02: https://github.com/t1m0thyj/WinDynamicDesktop/releases/tag/v5.7.0 ; https://github.com/t1m0thyj/WinDynamicDesktop/blob/main/scripts/installer.iss ; https://github.com/t1m0thyj/WinDynamicDesktop/blob/main/scripts/tools/chocolateyInstall.ps1 ; https://github.com/microsoft/winget-pkgs/tree/master/manifests/t/t1m0thyj/WinDynamicDesktop/5.7.0 .

## 5. GitHub-first package identity resolution

The runtime resolver must use a reviewed source association keyed by the immutable catalog ID, not a name. For GitHub entries, store repository numeric ID, canonical owner/name, reviewed aliases, publisher identity, official site, allowed stable channel, exact asset patterns, architectures, minimum OS, expected product identity, integrity requirements and fixed installer adapter.

GitHub release flow:
1. Fetch the known repository by its audited numeric ID or audited canonical repo URL; compare returned numeric ID and owner. A redirect, rename, owner transfer or changed ID pauses the integration for review.
2. Read the Releases API collection and select only non-draft, non-prerelease stable releases. Record \`tag_name\`, \`published_at\`, \`created_at\` and \`updated_at\` separately.
3. Select an exact allowlisted asset for current OS architecture. Do not infer architecture from a generic \`setup.exe\`; use the asset name and, where necessary, package metadata. Reject source archives and unknown assets.
4. Resolve the exact HTTPS asset URL from that release. Validate all redirect hops against an allowlist for github.com/release-assets storage; a redirect to an unrelated host is rejected.
5. Download into a newly created SAKUTEI-owned staging directory, compute SHA-256, compare with the audited expected value and inspect Authenticode/MSIX signature. Verify expected publisher subject when a signature exists and a publisher subject has been audited.
6. Use only the fixed install adapter associated with that asset format/version. No shell command string from catalog or remote metadata is executable.
7. Re-read installed inventory and verify product identity, version, architecture and path. A zero process exit code alone never reports success.

If direct GitHub has no usable installation asset or no safe documented installer method, use the official publisher website next. WinGet may be used only after GitHub and official website paths are assessed; verify the exact package ID, publisher, upstream URL, manifest version, installer architecture/type/scope, switches and hash. A WinGet manifest is not a replacement for the canonical upstream identity.

## 6. Detection, update, uninstall and configuration

Prefer exact detection:
- MSI: ProductCode, DisplayVersion, exact install location.
- MSIX: PackageFamilyName, package identity Publisher, version and architecture.
- EXE: uninstall registration/product code plus file version and verified signer where available.
- Portable: SAKUTEI-owned managed folder, exact executable path, version and expected file identity.
- Manager source: exact upstream package ID and version only when that manager is the approved adapter.

Do not mark installed by fuzzy display name or process-name similarity. Detect multiple installed copies and separate stable/preview channels.

Before update, stop only the exact application process path needed by the documented installer. Back up the program's user configuration, then install the selected new package and re-check state. Update failure must preserve the old configuration and clearly report partial state. Do not automatically roll back by executing another unverified installer.

Uninstall must use the audited uninstall mechanism and show whether app data is retained. Preserve user settings, imported wallpapers, themes, skins, scripts, mod sources and user files by default. A separate, explicit user choice is required to erase data. If a product's uninstall routine has a destructive default, do not invoke it until a safe, documented preservation method is established.

## 7. Reusable architecture precedent — the owner's TSUGU project

The owner supplied https://github.com/raynottt/tsugu-windows-toolkit as a reference for an existing automatic package-management implementation. Relevant design points inspected on 2026-12-02 include:
- a single FIFO operation queue with duplicate-resource rejection, per-item state/results, streamed output, stop requests and queue snapshots: https://github.com/raynottt/tsugu-windows-toolkit/blob/main/src/TSUGU.Core/Packages/Operations/PackageOperationQueue.cs
- exact installed inventory and Windows uninstall registry comparison: https://github.com/raynottt/tsugu-windows-toolkit/blob/main/src/TSUGU.Core/Packages/Operations/InstalledInventory.cs
- version-aware update/uninstall inventory: https://github.com/raynottt/tsugu-windows-toolkit/blob/main/src/TSUGU.Core/Packages/Operations/InstallationService.cs
- exact source/package matching and downloaded-asset hash validation: https://github.com/raynottt/tsugu-windows-toolkit/blob/main/src/TSUGU.Core/Repair/InstallerSources.cs
- Authenticode, revocation and publisher verification: https://github.com/raynottt/tsugu-windows-toolkit/blob/main/src/TSUGU.Core/Repair/InstallerTrust.cs
- un-elevated desktop plus narrow AdminHost helper boundary: https://github.com/raynottt/tsugu-windows-toolkit/blob/main/docs/architecture.md

SAKUTEI should reuse these *design principles*, not add TSUGU dependencies or copy code in this documentation-only stage. In SAKUTEI, the same queue/review/verification model should use direct GitHub Releases as its preferred source. Preserve the existing Rust 2024, eframe/egui, WGPU/egui-prismglass, SQLite/catalog design; no dependency additions are proposed.

## 8. Conclusion

Direct GitHub release discovery and download is the intended normal source path. Rainmeter, Oyenza Studio and WinDynamicDesktop have viable non-elevated paths documented above. Nilesoft Shell has an elevated official fallback path because it does not publish a current GitHub binary asset. All other entries remain on HOLD until the questions in INTEGRATION_OPEN_QUESTIONS.md are answered. An unresolved integration is not advertised as fully supported and is never converted into an unreviewed interactive installer workflow.
