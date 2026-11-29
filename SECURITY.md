# Security Policy

## Reporting

Please do not publish exploitable vulnerabilities in public issues. Use GitHub's private vulnerability reporting feature if it is enabled for this repository. Include the affected commit/version, reproduction steps, impact, and a safe proof of concept. Do not include credentials or private user data.

## Design commitments

- Official upstream sources first.
- Verify signatures and checksums when authoritative values are published; never invent them.
- Validate downloads, file types, archive paths, and size limits.
- Never execute arbitrary scripts supplied by catalog metadata.
- Use fixed, reviewed installer arguments.
- Run unprivileged by default; elevate only for a narrowly scoped operation.
- Detect existing installations and back up configuration before edits.
- Avoid collecting sensitive user data in logs.
