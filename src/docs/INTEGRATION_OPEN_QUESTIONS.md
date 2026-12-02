# SAKUTEI — Integration Open Questions and Owner Decisions

**Research date: 2026-12-02.** These are blocking questions before Stage 07 may authorize release downloads. Detailed evidence is in `INTEGRATION_RESEARCH.md`; security requirements are in `INTEGRATION_SECURITY_REVIEW.md`.

## 1. Decisions required from owner

1. **Catalog scope:** confirm current JSON's 12 entries as authoritative. Supplied list omitted Rainmeter and included three not bundled (`dynamic-island-windows`, `liquid-desktop`, `WinGlass`).
2. **Crest identity:** confirm whether `crest-dynamic-island` means `andrealo20/crest`; current config has no URL/repository ID. Similar name is not identity proof.
3. **uWidgets identity:** identify intended project: `creewick/uWidgets` (.NET 8 portable beta) or separate NeoSparkX product (claims Store ID `9NDGKTPBF48G`). Different publishers and release channels.
4. **Unsigned packages:** default policy should reject. Oyenza Studio, Snowhush and Crest candidate Windows binaries are documented unsigned. Decide whether any exact owner-approved exception may ever be acceptable; SHA-256 alone is not publisher authentication.
5. **Windhawk:** confirm platform-only integration scope or separate mod catalogue. Every mod requires independent approval; none approved.
6. **WinGet trust root:** decide whether Microsoft community `winget-pkgs` can be accepted with independently checked upstream identity/manifest/hash/switches/signature, or require publisher-hosted signed manifest.
7. **Elevation:** approve per-item UAC broker model for Rainmeter and any future Nilesoft/Windhawk machine-scope install. Never elevate whole SAKUTEI.
8. **Uninstall data:** default proposal is remove only application package/owned registration; preserve profiles, skins, layouts, presets, mod settings and credentials. Data deletion separate and explicit.
9. **Manifest lag:** Seelen v2.8.12 vs WinGet 2.8.11; Nilesoft website 1.9.18 vs WinGet/GitHub 1.9.15; Lively upstream 2.2.1.0 vs WinGet 2.0.2.4. Decide whether UI may offer last verified older package with warning or must wait. Never silently substitute.
10. **Release channel:** stable-only by default. Beta/nightly builds require separate explicit channel and owner decision.

## 2. Entry-specific blockers and status

| Entry | Blocking evidence / next action | Current classification |
|---|---|---|
| Seelen UI | Resolve v2.8.12 vs v2.8.11 WinGet lag; verify current MSIX Publisher/PFN/signature, capability disclosure and config backup. | `AUTO_INSTALL_SUPPORTED` with version gate |
| Windhawk | Stable 1.7.3 update/uninstall, signer, OS/architecture and task/ACL cleanup incomplete; beta CLI not stable. | `HOLD_FOR_REVIEW` |
| Oyenza Studio | Windows binary unsigned; no quiet installer command. Resolve signed/trust path and portable update/detection. | `HOLD_FOR_REVIEW` |
| Snowhush | Unsigned setup; no documented unattended args; update UI interactive; config/detection unknown. | `HOLD_FOR_REVIEW` |
| Nilesoft Shell | WinGet 1.9.15 differs from publisher site 1.9.18; no silent uninstall; verify current signer and Explorer registration. | `HOLD_FOR_REVIEW` |
| Skydimo | Need stable feed/manifest, signed or hashed package, documented unattended method, exact drivers/services/startup and preset backup. | `HOLD_FOR_REVIEW` |
| HyperHDR | Signed Windows installer but interactive docs; need publisher-confirmed automation, architecture, service/firewall and config-safe upgrade. | `HOLD_FOR_REVIEW` |
| Crest Dynamic Island | Owner must bind catalog to exact repo; candidate EXE unsigned, detached-signature key/protocol and unattended install unresolved. | `HOLD_FOR_REVIEW` |
| uWidgets | Owner must identify publisher/project; verify exact package, Store/repository signer and update channel. | `HOLD_FOR_REVIEW` |
| Rainmeter | `/S` documented, but fully silent requires elevation; silent uninstall and signer/config tests open. | `AUTO_INSTALL_WITH_ELEVATION` (install path only) |
| Lively Wallpaper | Stale WinGet 2.0.2.4 vs upstream 2.2.1.0; ownership of active community repo, current args/uninstall/config unknown. | `HOLD_FOR_REVIEW` |
| TranslucentTB | Validate MSIX signer/dependencies on supported Windows versions and prove backup/restore behavior. | `AUTO_INSTALL_SUPPORTED` |

## 3. Current no-safe-path findings

Snowhush has only an unsigned interactive per-user Windows setup verified; Skydimo has dynamic page-based downloads and no documented unattended method; HyperHDR's official Windows instructions are interactive; Oyenza has an unsigned Windows setup and no documented quiet arguments; Crest's candidate source is unconfirmed and unsigned; Windhawk has a documented stable install command but incomplete stable lifecycle; Nilesoft current website release differs from its audited silent manifest; Lively's audited silent manifest is materially stale.

No integration has `OWNER_APPROVED_MANUAL_EXCEPTION`. There is no approved routine manual-download/install path. A manual exception must record exact publisher/package identity, failed alternatives, risk/signature state, exact manual action and owner approval date/scope.

## 4. Required evidence before Stage 07

For each item entering AUTO: exact publisher/domain/repo ID; exact package ID/PFN/product code; stable release endpoint and prerelease filtering; OS and architecture matrix; exact asset/dependencies; checksum and signature identity; fixed documented unattended method; privilege/system change inventory; update/uninstall procedure; detection/version probe; config backup/retention contract; dated sources and Windows validation plan.

Unknown information remains unknown. No interactive installer, web link or manual download may be represented as fully supported automation.