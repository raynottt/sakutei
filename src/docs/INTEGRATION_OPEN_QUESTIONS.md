# SAKUTEI — Integration Open Questions and Owner Decisions

**Research date: 2026-12-02.** These are blocking questions before Stage 07 may authorize release downloads. Detailed evidence is in `INTEGRATION_RESEARCH.md`; security requirements are in `INTEGRATION_SECURITY_REVIEW.md`.

## 1. Decisions required from owner

1. **Catalog scope:** WinDynamicDesktop is added at the owner's request; the catalog now contains 13 entries. The initial checked-in file contained 12, included Rainmeter (omitted from the prompt list), and did not include `dynamic-island-windows`, `liquid-desktop` or `WinGlass`.
2. **Crest identity:** confirm whether `crest-dynamic-island` means `andrealo20/crest`; current config has no URL/repository ID. Similar name is not identity proof.
3. **uWidgets identity:** identify intended project: `creewick/uWidgets` (.NET 8 portable beta) or separate NeoSparkX product (claims Store ID `9NDGKTPBF48G`). Different publishers and release channels.
4. **Unsigned packages:** default policy should reject. Oyenza Studio, Snowhush and Crest candidate Windows binaries are documented unsigned. Decide whether any exact owner-approved exception may ever be acceptable; SHA-256 alone is not publisher authentication.
5. **Windhawk:** confirm platform-only integration scope or separate mod catalogue. Every mod requires independent approval; none approved.
6. **Source priority (resolved):** the owner explicitly chose official GitHub Releases as the preferred installation/discovery path. WinGet is secondary fallback/corroboration only when GitHub has no viable documented route.
7. **Elevation:** approve per-item UAC broker model for Rainmeter and any future Nilesoft/Windhawk machine-scope install. Never elevate whole SAKUTEI.
8. **Uninstall data:** default proposal is remove only application package/owned registration; preserve profiles, skins, layouts, presets, mod settings and credentials. Data deletion separate and explicit.
9. **Version/source alignment:** Seelen GitHub v2.8.12 vs older WinGet v2.8.11; Nilesoft official website and v1.9.18 manifest are aligned but GitHub Releases has no current binary asset; Lively stable and v2.2.1.0 manifest align, but direct-GitHub silent arguments and data lifecycle remain unproven. Never silently substitute an older package.
10. **Release channel:** stable-only by default. Beta/nightly builds require separate explicit channel and owner decision.

## 2. Entry-specific blockers and status

| Entry | Blocking evidence / next action | Current classification |
|---|---|---|
| Seelen UI | v2.8.12 GitHub release contains setup EXEs only; v2.8.11 manifest MSIX/PFN/signature data is stale. Find publisher-documented unattended current-release procedure or wait for a current verified package. | `HOLD_FOR_REVIEW` |
| Windhawk | Stable 1.7.3 update/uninstall, signer, OS/architecture and task/ACL cleanup incomplete; beta CLI not stable. | `HOLD_FOR_REVIEW` |
| Oyenza Studio | Windows binary unsigned; no quiet installer command. Resolve signed/trust path and portable update/detection. | `HOLD_FOR_REVIEW` |
| Snowhush | Unsigned setup; no documented unattended args; update UI interactive; config/detection unknown. | `HOLD_FOR_REVIEW` |
| Nilesoft Shell | v1.9.18 manifest maps to official versioned MSI and /qn, but verify Authenticode signer, exact shell/Explorer registration and configuration-preserving uninstall before approval. GitHub release has no current binary asset. | `HOLD_FOR_REVIEW` |
| Skydimo | Need stable feed/manifest, signed or hashed package, documented unattended method, exact drivers/services/startup and preset backup. | `HOLD_FOR_REVIEW` |
| HyperHDR | Signed Windows installer but interactive docs; need publisher-confirmed automation, architecture, service/firewall and config-safe upgrade. | `HOLD_FOR_REVIEW` |
| Crest Dynamic Island | Owner must bind catalog to exact repo; candidate EXE unsigned, detached-signature key/protocol and unattended install unresolved. | `HOLD_FOR_REVIEW` |
| uWidgets | Owner must identify publisher/project; verify exact package, Store/repository signer and update channel. | `HOLD_FOR_REVIEW` |
| Rainmeter | `/S` documented, but fully silent requires elevation; silent uninstall and signer/config tests open. | `AUTO_INSTALL_WITH_ELEVATION` (install path only) |
| Lively Wallpaper | Stable GitHub and manifest version are both 2.2.1.0; verify direct-GitHub unattended contract, package signer, user-data path and uninstall preservation. | `HOLD_FOR_REVIEW` |
| TranslucentTB | Validate bundle and every dependency signature/identity on supported Windows; test package-data backup/restore and ensure AppInstaller ForceUpdateFromAnyVersion cannot override SAKUTEI's downgrade/channel policy. | `AUTO_INSTALL_SUPPORTED` |
| WinDynamicDesktop | Validate per-user silent setup, signer/digest policy, default startup/.ddw tasks, settings/themes/scripts backup and data-preserving uninstall. | `AUTO_INSTALL_SUPPORTED` (per-user only) |

## 3. Current no-safe-path findings

Snowhush has only an unsigned interactive per-user Windows setup verified; Skydimo has dynamic page-based downloads and no documented unattended method; HyperHDR's official Windows instructions are interactive; Oyenza has an unsigned Windows setup and no documented quiet arguments; Crest's candidate source is unconfirmed and unsigned; Windhawk has a documented stable install command but incomplete stable lifecycle; Nilesoft's official MSI path still needs expected signer and silent-uninstall review; Lively's current v2.2.1.0 manifest aligns with GitHub but direct silent/update/uninstall and configuration-preservation evidence remains incomplete.

No integration has `OWNER_APPROVED_MANUAL_EXCEPTION`. There is no approved routine manual-download/install path. A manual exception must record exact publisher/package identity, failed alternatives, risk/signature state, exact manual action and owner approval date/scope.

## 4. Required evidence before Stage 07

For each item entering AUTO: exact publisher/domain/repo ID; exact package ID/PFN/product code; stable release endpoint and prerelease filtering; OS and architecture matrix; exact asset/dependencies; checksum and signature identity; fixed documented unattended method; privilege/system change inventory; update/uninstall procedure; detection/version probe; config backup/retention contract; dated sources and Windows validation plan.

Unknown information remains unknown. No interactive installer, web link or manual download may be represented as fully supported automation.

## 6. GitHub-first resolver decisions

- [x] Owner explicitly prioritizes direct official GitHub Releases discovery and download over WinGet.
- [x] GitHub repository numeric ID, owner/name, stable channel and exact release asset are the default source association.
- [x] WinGet is secondary fallback/corroboration only, not the normal resolver or executor when GitHub has a viable safe path.
- [ ] Confirm signer requirements for each integration and policy for unsigned/non-elevated hash-pinned portable artifacts.
- [ ] Decide whether SAKUTEI will keep an approved release cache usable during GitHub outages; stale metadata must not authorize new installs by default.
- [ ] Define reviewed alias handling for repository transfer/rename and publisher signing-certificate rotation.
- [ ] Approve the TranslucentTB AppInstaller feed package identity and ensure ForceUpdateFromAnyVersion cannot override SAKUTEI version policy.
- [ ] Confirm WinDynamicDesktop's default startup/.ddw association tasks. Upstream selects them by default and launches the app after install; confirmation must show them.
- [ ] Validate WinDynamicDesktop per-user settings/themes/scripts backup and the uninstaller's data-deletion prompt before automatic uninstall is supported.

## 7. Added integration — WinDynamicDesktop

The owner requested and added windynamicdesktop to the bundled catalog. Source identity: Timothy Johnson, GitHub repository ID 136674885, t1m0thyj/WinDynamicDesktop. Stable v5.7.0 release includes x86/x64/arm64 Setup and Portable EXEs with SHA-256 digests; upstream source includes Inno installer script with per-user capability and a Chocolatey helper documenting silent arguments. The exact release and per-user path are documented in INTEGRATION_RESEARCH.md.

Remaining blockers: validate Authenticode signer; confirm exact per-user silent arguments and default task behavior on Windows; preserve settings, themes, scripts and logs; test uninstaller data-deletion prompt. Current classification: AUTO_INSTALL_SUPPORTED for non-elevated per-user install only, conditional on digest/signature policy; no all-users/elevated path approved.

## 8. Current totals

13 bundled entries: 2 AUTO_INSTALL_SUPPORTED, 1 AUTO_INSTALL_WITH_ELEVATION, 10 HOLD_FOR_REVIEW, 0 UNSUPPORTED, 0 OWNER_APPROVED_MANUAL_EXCEPTION. A status does not claim runtime validation; supported integration advertising still requires Windows lifecycle tests.
