# SAKUTEI — Integration security review

**Research date:** 2026-12-02  
**Scope:** source discovery, GitHub release resolution, package validation, automated execution, post-install detection, update, uninstall and user-data preservation for the 13 bundled integrations.  
**Implementation state:** documentation only. No installer was downloaded or executed; no Windows system state was inspected or modified.

## 1. Security decision and source hierarchy

SAKUTEI must prefer the official upstream GitHub repository and GitHub Releases API. The selected installer/package is downloaded directly from the audited release asset and verified before execution. GitHub is the preferred source, not a blanket trust signal.

The fallback order is:
1. Audited official GitHub Releases asset and documented publisher install procedure.
2. Official publisher website and documented release endpoint when GitHub does not provide an appropriate package.
3. An identity-matched, officially maintained package-manager manifest, including WinGet, only as a fallback or corroborating source.
4. Another publisher-documented distribution channel such as Microsoft Store.

A package-manager manifest may contribute an exact package ID, digest, architecture, installer type, elevation declaration or silent-mode contract. It must not replace the canonical upstream source association, and the package manager is not assumed to be the default source or executor.

**Default deny:** any unknown or mismatched source identity, asset, architecture, version, digest, signer, installer procedure, privilege scope or post-install identity blocks execution. A download completing successfully is not evidence of authenticity.

## 2. Threat model

### Assets

- User profile data, account context, wallpaper libraries, themes, skins, settings, scripts, mod sources and application configuration.
- Windows machine state: registry, startup entries, scheduled tasks, services, drivers, shell extensions, package registrations and system files.
- SAKUTEI's own binary, catalog, canonical source associations, SQLite records, operation journal and staged package files.
- Package bytes, release metadata, package identity, hashes, Authenticode/MSIX signer information and installer arguments.
- Existing application versions and the ability to recover from an interrupted or failed update.

### Threats and failure sources

1. Compromised publisher account, repository owner, release workflow, release asset or signing key.
2. Typosquatted repository, fork, impersonating account, unreviewed rename/transfer, fake website or malicious release attachment.
3. Compromised DNS/TLS/CDN, substituted response, unexpected redirect, poisoned cache or stale metadata.
4. Forged or incorrect checksum, compromised checksum endpoint, digest mismatch or algorithm downgrade.
5. Package-manager manifest substitution, incorrect package ID, wrong publisher, altered installer URL, or a manifest lagging upstream.
6. Malicious catalog metadata attempting URL substitution, argument injection, path traversal, shell execution or changing the install scope.
7. A local unprivileged process replacing an installer, package, extraction directory or helper before an elevated operation.
8. Installer behavior that changes with Windows version, architecture, elevation token, install scope or previous installation.
9. Configuration loss caused by upgrade/uninstall, app self-update, portable folder replacement or a destructive upstream uninstaller.
10. Cancellation, timeout, UAC prompt loss, process hang, app crash, partial installation or a false-success report.

### Trust boundaries

- **Catalog → resolver:** a bundled entry selects only a previously audited integration record. A URL/name in catalog metadata is not executable authorization.
- **Resolver → release metadata:** API JSON is untrusted input. Validate schema, repository identity, version/channel, asset list, architecture and release state.
- **Release metadata → package bytes:** HTTPS and a GitHub hostname do not prove package authenticity. Compare a cryptographic digest and verify package signatures.
- **Staging → execution:** package files must be in a SAKUTEI-owned directory with restrictive permissions, re-hashed immediately before execution.
- **User process → privileged operation:** the main UI remains unelevated. Only a narrow helper may receive a fixed audited operation after explicit UAC consent.
- **Installer → reported state:** process exit code and progress output are not proof. Re-read exact Windows installed inventory and verify the expected package identity/version/path.
- **Application → user data:** program files and user-owned settings/data must be separate in the operation plan. Configuration deletion is opt-in, never implied by uninstall.

## 3. Canonical publisher and source verification

Every supported integration must have a reviewed source record keyed by stable SAKUTEI catalog ID, containing:

- Canonical publisher identity, publisher website host and verified upstream project relationship.
- GitHub numeric repository ID, canonical owner/name, release API, and separately reviewed aliases if a rename/transfer occurs.
- Exact application/product identity, official package ID or Store product ID where applicable.
- Stable release channel, supported Windows builds, architecture and install scope.
- Exact allowed asset names/formats and selection rule.
- Expected MSI ProductCode, MSIX PackageFamilyName/Publisher, EXE product metadata or SAKUTEI-managed portable path.
- Expected Authenticode signer subject/thumbprint or MSIX Publisher, when established.
- Digest source, algorithm, expected SHA-256 and whether it is upstream-signed or an API/manifest value.
- Fixed install/update/uninstall adapter and supported arguments.
- Detection markers, user-data paths and backup/restore rules.
- Research date, evidence links, confidence and unresolved questions.

A repository numeric ID is stronger than a name. If a repo name redirects to another owner, the new repository must still match the previously audited numeric ID. A changed numeric ID, owner or publisher relationship requires owner review. Do not silently follow transfers or replace an archived repository with a similarly named fork.

The expected publisher must be derived from trusted upstream metadata and/or validated signing certificate, not from the installer filename, file description or unverified uninstall registry string.

## 4. GitHub Release discovery and download

### Release selection

- Query the Releases API only for the audited repository.
- Select the latest stable release by publication metadata only after filtering \`draft=false\` and \`prerelease=false\`.
- Record tag, release name, \`published_at\`, \`created_at\`, \`updated_at\` and API retrieval time separately.
- Stable is the default. Alpha/beta/nightly assets are not eligible unless a future explicit preview-channel policy is introduced.
- Do not treat a repository's newest commit, release page edit date or asset upload time as a new stable release.

### Asset selection

- Use a per-integration exact asset rule and current Windows architecture.
- Reject unrecognized names, extensions, duplicate candidates, source archives, debug builds, unsigned test variants and assets whose metadata does not match the expected product.
- Do not infer architecture from \`setup.exe\`. Prefer explicit x64/arm64/x86 indicators and validate binary/package metadata before install.
- Never let a publisher change the allowed asset set by simply attaching a new file to a release. An unrecognized asset is a review event.
- Do not reuse an old release asset when the selected release's expected asset is missing.

### Redirects

- Require HTTPS at every hop.
- Allow GitHub release-asset storage hosts only when reached from the expected GitHub release URL and within the approved redirect policy.
- Reject redirects to unrelated domains, raw IP addresses, HTTP downgrade, credential-bearing URLs, file shares, or URL schemes other than HTTPS.
- Bound redirect count, response size and download time. Do not accept a redirect target supplied by the catalog or arbitrary release text.
- Record requested URL, every final URL/host, HTTP status, content length and response digest.

### Integrity and provenance

- Compute SHA-256 locally after download and again immediately before execution.
- Prefer a publisher-signed checksum/manifest or valid Authenticode/MSIX signature with expected publisher identity.
- GitHub API asset digest may be used as release-byte integrity evidence only after repository numeric ID and release identity are verified. It is not an independent publisher signature.
- If no GitHub digest exists, use a publisher checksum or a reviewed secondary manifest only when the exact URL, version, architecture and hash match the upstream GitHub release.
- Do not treat a hash fetched from the same unverified download endpoint as independent trust evidence.
- If both an upstream checksum and a manifest checksum exist, compare them; mismatch blocks the package.
- Verify package signatures using Windows trust APIs, including certificate-chain and revocation status where possible. Check the signer against the audited publisher identity. A valid signature from an unexpected publisher is a failure.
- For MSIX/AppX, verify the package's Publisher against the reviewed package identity and let Windows validate the signature before Add-AppxPackage/Add-AppInstaller execution.
- Release provenance/attestations should be recorded when available, but their presence does not remove the need for identity, hash and signer checks.

### Required failure behavior

| Condition | Required behavior |
|---|---|
| Missing checksum or digest | Stop unless the integration has an explicit, owner-reviewed alternative integrity policy. No automatic execution. |
| Hash mismatch | Delete/quarantine the staged asset, record failure, do not retry from a different mirror automatically. |
| Invalid, revoked or unchecked signature | Stop. Do not bypass trust or use an ignore-certificate flag. |
| Valid signature, unexpected publisher | Stop and require source review. |
| Unexpected redirect/host | Stop before downloading the redirected payload. |
| Repository ID/owner mismatch or unreviewed transfer | Stop release resolution and set source status to HOLD_FOR_REVIEW. |
| Unknown asset/architecture/OS version | Stop; never choose the closest-looking file. |
| Release metadata unavailable or malformed | No stale/unverified download. A previously cached release may be shown as stale, not installed, unless its exact integrity metadata is retained and the owner-approved cache policy permits it. |
| Draft/prerelease/nightly | Exclude from stable channel. |
| Manifest/upstream version or hash mismatch | Stop and record the discrepancy; do not silently choose one source. |

## 5. Installer argument and execution policy

- Installer procedures are authored in a versioned, reviewed adapter. No arguments may be assembled from user-entered display names, catalog descriptions, remote release notes, filenames or shell fragments.
- Use process argument arrays, not string concatenation through \`cmd.exe\`, PowerShell or a shell.
- Only exact publisher-documented switches, exact official manifest switches or an approved Windows package API procedure may be used.
- Do not infer \`/S\`, \`/silent\`, \`/quiet\`, \`/VERYSILENT\` or other flags from the installer framework/extension.
- Bind arguments to package version, architecture, installer type and selected install scope.
- Capture child process exit code, stdout/stderr, bounded output, timeout, cancellation and any reboot/sign-out requirement.
- No UI automation, synthetic clicks, window-message injection or arbitrary interactive installer orchestration.
- A successful download or installer exit code is not a successful operation until exact installed-state verification passes.

The preferred default is per-user, non-elevated installation where the upstream supports it. Machine-wide installs are allowed only where the publisher requires them and the operation review explains why. The main SAKUTEI process never runs elevated.

## 6. UAC and privilege boundary

The operation review must disclose:
- user or machine scope;
- why elevation is required;
- the exact helper operation;
- registry/startup/service/task/driver/shell-extension changes;
- whether the application may be closed or restarted;
- reboot/sign-out requirements;
- files and configuration that will be preserved or changed.

Keep the UI process at the signed-in user's integrity level. If elevation is required, use a separate, narrowly scoped helper with a private IPC boundary. The helper must rebuild the action from an audited operation ID and fixed arguments; it must not accept arbitrary command text or a caller-supplied executable path. Check helper executable and parent directory ACLs before launching. Never elevate a tool, script or installer from a user-writable temporary/profile path without a specific validated design.

UAC denial is a failed/cancelled item, not permission to retry silently or fall back to interactive behavior. Detect and report an outstanding UAC prompt; do not try to answer it for the user.

## 7. Package-manager trust boundary

WinGet is secondary:
- Use exact package ID and exact version; do not fuzzy-search by product name during an install.
- Confirm manifest publisher and PackageUrl against the audited upstream source.
- Confirm InstallerUrl host, architecture, format, scope, installer type, dependencies, ProductCode/PackageFamilyName, silent arguments, elevation requirement and SHA-256.
- Compare the manifest's release/installer URL and hash with the official GitHub or publisher release record.
- A manifest change is a supply-chain input and may trigger re-review; it is not a publisher signature.
- Do not allow WinGet to resolve an unknown package from community search results or another source.
- Do not accept a manifest that points to a fork, mirror, unrelated host or mismatched package.
- Manager source/health failure blocks manager fallback. Do not substitute Chocolatey/Scoop/another repository without separately auditing its exact package source.

For direct GitHub installation, the package manager may be used only to corroborate package identity, hash and documented mode. It must not silently take over package selection or perform a different version than the release shown to the user.

## 8. Staging, filesystem and race protection

- Create a unique staging directory under a SAKUTEI-controlled cache with an ACL restricted to the current user and administrators.
- Use safe normalized paths; reject rooted archive entries, traversal (\`..\`), alternate data streams, reparse points escaping the destination and duplicate conflicting filenames.
- Do not extract into the application's install directory before package validation.
- Ensure no untrusted process can replace the staged file between hash/signature verification and execution.
- Re-hash immediately before execution and pin the final resolved path.
- Bound archive entry count, total expanded size, compression ratio and path length.
- Remove temporary packages after successful install according to a documented retention policy; quarantine failed or suspicious payloads for user review rather than executing them.
- Do not load DLLs, scripts or helper binaries from an untrusted writable path.

## 9. Detection and post-install verification

Read Windows installed inventory from exact sources:
- both HKLM and HKCU uninstall registrations and 32-/64-bit registry views;
- MSI ProductCode and DisplayVersion;
- MSIX PackageFamilyName, Publisher, version and architecture;
- exact expected executable path, version metadata and validated signer;
- SAKUTEI-managed portable root and executable identity.

Do not use fuzzy app-name matching. Do not treat a running process name alone as installed state. Distinguish architecture, stable/beta channel and per-user/machine copies.

After execution:
1. Re-read installed inventory.
2. Resolve the exact expected identity to installed version and path.
3. Validate file/package signature and product metadata again.
4. Confirm expected operation-specific markers without broad registry scanning or unrelated machine mutation.
5. Report success only when all required evidence matches. Otherwise report Unverified/Failed with the actual observed state.

## 10. Update and uninstall risks

Updates can overwrite application folders, close running applications, change startup behavior, alter settings schemas, migrate package identities or introduce new dependencies. Before update, back up known configuration and compare the expected new package/installer plan with the last approved adapter. A version that changes package format, architecture, signature publisher, install location or installer technology requires review.

Uninstallers may delete settings or data. SAKUTEI must preserve user data by default. Show the exact directories/registry/package state being removed. Do not pass data-deletion switches, answer destructive prompts automatically, or remove user files as part of routine uninstall. For a portable integration, remove only the managed application payload after backup; do not delete user themes/skins/wallpapers unless separately requested.

## 11. Safe failure, cancellation and recovery

- One serialized operation queue owns state transitions and prevents conflicting work for the same application/scope.
- Each item has explicit Waiting, Resolving, Downloading, Verifying, AwaitingApproval, Installing, VerifyingInstalled, Updating, Uninstalling, Succeeded, Failed, Cancelled and NeedsReboot/Unverified states.
- User confirmation happens after the exact package, digest, signer, installer procedure, scope and planned changes have been resolved.
- Cancellation before process creation stops cleanly and removes staging artifacts. During installer execution, cancellation is sent only when the documented process supports safe termination; otherwise report that the installer is finishing and do not kill arbitrary child processes.
- Queue progress and per-item results must distinguish bytes downloaded, integrity passed, process exit code and post-install verification.
- A crash or app close must not turn an incomplete operation into success. Persist enough operation metadata to report interrupted work on next launch.
- Never auto-fallback to a different package, mirror, architecture, installer UI or privilege scope after failure.
- A failed verification blocks follow-on updates and records the actual observed installation state.

## 12. Configuration preservation

Maintain an integration-specific data map separating:
- application binaries/cache;
- user settings/preferences;
- imported wallpapers/themes/skins/assets;
- scripts/plugins/mod source;
- logs and temporary files;
- machine registration/startup/service state.

Backup user-owned configuration before schema-changing upgrades and any uninstall that could delete it. Prefer publisher-supported export/import. Store backups outside the install directory. Keep secrets out of backups and operation logs. Restore only after validating the backup schema and user selection. Uninstall defaults to preserving all user data.

## 13. Remaining security questions

- Which expected Authenticode publisher subjects/thumbprints are correct for each Windows executable, and how should publisher certificate rotations be reviewed?
- Which unsigned publishers are acceptable for a non-elevated, hash-pinned portable path? Oyenza is the only currently approved exception and must remain non-elevated.
- Which GitHub repositories publish signed provenance/attestations? None are assumed until verified.
- How will release asset digest changes be independently confirmed if a publisher account is compromised?
- How will redirect host allowlists adapt to GitHub storage changes without weakening to arbitrary HTTPS?
- Which integrations require machine scope, services, scheduled tasks, drivers, startup entries, shell extensions or Explorer restart? Several remain unknown and are listed in INTEGRATION_OPEN_QUESTIONS.md.
- How will SAKUTEI back up package-specific user data when upstream does not document an export/import API?
- How will a stable integration handle an upstream owner/repository transfer without an unsafe auto-trust transition?

## 14. Implementation reference

The owner's TSUGU repository provides design precedent for a serialized operation queue, exact installed inventory, exact source/package match, downloaded hash validation, Authenticode/revocation checks and an unelevated desktop with a narrow AdminHost. Relevant source: https://github.com/raynottt/tsugu-windows-toolkit . This review proposes those safety patterns, while preferring direct official GitHub Releases for SAKUTEI source resolution. No TSUGU code or dependencies are added here.

## 15. Review disposition

No integration is approved for automatic installation solely because it has a website, downloadable EXE or release page. The only currently approved paths are Oyenza Studio's non-elevated digest-verified portable ZIP, Rainmeter's documented non-elevated portable installation, WinDynamicDesktop's documented non-elevated per-user setup, and Nilesoft Shell's exact versioned MSI with narrow elevation. All other entries remain HOLD_FOR_REVIEW until open questions are closed.
