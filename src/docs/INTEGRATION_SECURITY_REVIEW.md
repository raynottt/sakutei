# SAKUTEI — Automated Integration Security Review

**Research date:** 2026-12-02. Research/documentation only; no installers downloaded or executed and no system state changed.

## 1. Security objective and threat model

SAKUTEI may execute only a package tied to an explicitly audited publisher/source association, stable release, target architecture and documented install procedure. Treat catalog metadata, release notes, asset names, manifests, checksums and package contents as untrusted until compared to the saved allowlist.

| Threat | Required control |
|---|---|
| Fake publisher, fork or name collision | Pin publisher, official domain, numeric GitHub repo ID, exact package ID/PFN and owner; no fuzzy name authorization. |
| Repo rename/transfer or publisher compromise | Treat identity change as hard stop; independently review transfer/owner history and key changes. |
| Malicious or replaced release asset | Freeze exact tag/version/asset/arch/size/digest; verify digest and signature before execution. |
| Compromised mirror/CDN/redirect | HTTPS only; exact host and redirect allowlist; reject downgrade, unknown host, IP literal, userinfo and unexpected hops. |
| Stale or malicious WinGet manifest | Inspect ID, publisher, version, source URL, installer type, architecture, scope, args, dependencies and hash; stale manifest cannot authorize newer binary. |
| Argument/path injection | Fixed typed adapter templates only; no shell interpolation or arbitrary upstream scripts; no invented flags. |
| Excessive elevation | Prefer per-user; per-item UAC review; narrow elevated helper only; never run whole SAKUTEI as admin. |
| Config loss or persistence | Separate app files from user data; backup before changes; preserve user data on uninstall unless explicitly requested. |
| Windhawk mod injection | Platform and each mod are separate approvals; pin author, mod ID, source commit, process targets, version and compatibility. |

## 2. Source identity and release discovery

GitHub numeric repository ID is primary repository identity; owner/name/URL are human-readable attributes. A matching name or old URL does not authorize an executable if ID/owner changed. Use only audited exact endpoints such as `/releases/latest` or `/releases/tags/{tag}` for an allowlisted repository. Verify release is stable, not draft/prerelease; reject nightly, daily, alpha and beta unless separately approved. Read asset names from the API; never construct guessed download URLs.

For publisher sites, TLS proves domain control, not software publisher identity. Accept only an audited publisher host and stable, publisher-documented metadata/feed endpoint. Dynamic page scraping is not release discovery. Store documented redirect hosts and reject any redirect outside allowlist. A web search result may identify a lead but cannot authorize a download.

WinGet is a distribution mechanism and a distinct trust boundary. Check exact PackageIdentifier, PackageVersion, Publisher/Author/PackageUrl, InstallerUrl, manifest version, type/scope/architecture, minimum OS, documented switches, dependencies, InstallerSha256 and signature metadata. Compare manifest to upstream. Do not reuse switches/hash from a stale version.

## 3. Download and integrity policy

1. Resolve release before download; freeze source identity, tag, version, asset, architecture, expected size, digest, package type, signer and redirects in the reviewed operation plan.
2. Use HTTPS. Reject unexpected redirects, host, port, scheme, content type, file extension, size, truncation or package format.
3. Require a trusted expected SHA-256 from an audited publisher manifest, GitHub release API, official AppInstaller feed or accepted package-manager manifest. Missing digest means stop/hold. A locally computed hash is not authenticity evidence.
4. Recompute SHA-256 after download and compare exact expected value. Mismatch is a hard failure; do not silently retry another mirror.
5. Verify Authenticode and certificate chain for EXE/MSI. Pin expected signer identity with a documented certificate/public-key rollover policy, not a substring display name. Reject unsigned, invalid, untrusted or unexpected signer unless an exact owner-approved exception exists.
6. For MSIX/AppX, verify package signature, publisher, package name/family, architecture, version and every dependency identity. Never use AllowUnsigned.
7. Detached `.sig`/checksum files count only after the format and public key have been independently pinned. A signature file beside the binary is not itself a trust anchor.
8. Validate archives before extraction: reject absolute paths, drive prefixes, traversal, symlinks/reparse points, duplicate normalized paths, ADS and unexpected executable content; extract to fresh controlled staging.
9. Record source ID, release metadata timestamp, asset URL/redirect chain, size, digest, signer and chain result, package identity, operation ID and timestamp.

Missing/invalid digest, invalid/missing expected signature, signer change, unexpected redirect, unknown architecture/asset or source-identity mismatch prevents execution. Never downgrade to manual download.

## 4. Installer and privilege policy

Use only fixed, source-controlled adapter definitions with publisher-documented arguments or exact arguments from a verified package manifest. Do not infer switches from Inno/NSIS/WiX file type. Do not simulate clicks in arbitrary installer windows. Unknown flags, downloaded scripts and user-controlled shell fragments are prohibited.

Prefer per-user deployment. If machine scope or admin is required, disclose why, exact scope, components, Explorer restart, sign-out/reboot and service/task/driver/firewall/startup/registry effects before per-item UAC confirmation. The SAKUTEI process stays unelevated. No SYSTEM/service-account install unless a reviewed upstream procedure requires it and owner approves. Never force reboot or restart Explorer silently.

## 5. Review, progress, cancellation and audit

Before confirmation show publisher, source/package ID, version/channel, architecture, package type/size, hash and signature results, fixed method, elevation, prerequisites, expected system changes and config backup plan. Selection is not consent; every operation needs explicit confirmation.

Execute outside the UI frame loop with bounded concurrency and per-item state. Progress must reflect real bytes, verification and installer/deployment status. Cancellation states must distinguish pre-mutation, download-aborted/cleaned, installer cancellation acknowledged, installer continuing/unknown, rollback success/failure and verification failure. Do not call an operation cancelled while a child installer may still be mutating. Logs must redact credentials.

## 6. Detection, update, uninstall and configuration

Exit code alone is not success. Verify at least two independent signals suitable to the package: package family+publisher+version+architecture; or product code/uninstall registry+signed executable version+scope; or portable manifest/files+verified binary+reported version. Check declared dependencies and system registrations. Distinguish installed, running, update available, partial, restart required and verification failed.

Updates use the same audited source, signer, package identity and fixed procedure; each new release is re-verified. Do not silently switch channel or downgrade. Uninstall is separately audited; a generic uninstall string is not evidence of safe silent uninstall. Separate app binaries from user data; back up before mutation and preserve config, skins, themes, profiles, layouts, presets and mod settings by default. Shared dependencies and unrelated state are never removed.

## 7. Special trust boundaries

**Windhawk:** mods inject into target processes and run with those process rights. Platform approval does not approve any mod. Pin exact mod ID, author, source path/commit, version, architecture, process targets and OS build. External/unreviewed mods remain disabled. Any code or target-process change requires renewed review and explicit consent.

**MSIX/AppInstaller:** treat `.appinstaller` as executable package-resolution metadata. Validate package name/publisher/version, main bundle URI, update URI/settings and every dependency name/publisher/architecture/version. For TranslucentTB the checked feed specifies 2026.4 and multiple x64/ARM64 VCLibs/UI.Xaml dependencies; validate them as a set.

## 8. Open security decisions

- Hash-only unsigned binaries: default reject. Oyenza, Snowhush and the Crest candidate are documented unsigned; SHA-256 alone does not authenticate publisher.
- Certificate rollover and revocation behavior: pin a stable signer/key identity with reviewed rollover and offline trust policy.
- WinGet trust: decide whether community manifests may be accepted when publisher identity and all manifest fields are independently verified.
- Detached-signature trust: pin Crest key and signature format independently.
- Archive extraction sandbox/cleanup and safe cancellation when installers cannot be interrupted.
- Per-item UAC rules for Explorer registration, scheduled tasks, services, drivers, firewall rules and startup hooks.

## 9. Fail-closed decision

Any unknown or unverifiable source, repository ID, package ID, architecture, redirect, digest, signature, signer, dependency or installer argument blocks execution. No silent fallback to manual installation exists. Manual use is exceptional only with documented reason, researched alternatives and explicit owner approval of the exact integration.