CREATE TABLE operations (
    operation_id TEXT PRIMARY KEY NOT NULL CHECK (length(operation_id) BETWEEN 1 AND 96),
    operation_type TEXT NOT NULL CHECK (operation_type IN ('INSTALL', 'UPDATE', 'UNINSTALL')),
    catalog_id TEXT NOT NULL CHECK (length(catalog_id) BETWEEN 1 AND 128),
    state TEXT NOT NULL CHECK (state IN (
        'PENDING_REVIEW', 'AWAITING_DOWNLOAD_CONFIRMATION', 'QUEUED',
        'RESOLVING_SOURCE', 'DOWNLOADING', 'VERIFYING_DIGEST',
        'VERIFYING_SIGNATURE', 'VERIFYING_PACKAGE_IDENTITY',
        'READY_FOR_INSTALLATION', 'CANCELLED', 'FAILED', 'INTERRUPTED', 'BLOCKED'
    )),
    publisher TEXT NOT NULL CHECK (length(publisher) <= 256),
    canonical_source TEXT NOT NULL CHECK (length(canonical_source) <= 512),
    repository_owner TEXT NOT NULL CHECK (length(repository_owner) <= 100),
    repository_name TEXT NOT NULL CHECK (length(repository_name) <= 100),
    repository_id INTEGER NOT NULL CHECK (repository_id > 0),
    release_tag TEXT NOT NULL CHECK (length(release_tag) <= 128),
    release_id INTEGER NOT NULL CHECK (release_id > 0),
    version TEXT NOT NULL CHECK (length(version) <= 128),
    release_published_at TEXT NOT NULL CHECK (length(release_published_at) <= 64),
    metadata_retrieved_at INTEGER NOT NULL CHECK (metadata_retrieved_at >= 0),
    architecture TEXT NOT NULL CHECK (architecture IN ('x86', 'x64', 'ARM64', 'MSIX bundle')),
    package_format TEXT NOT NULL CHECK (package_format IN ('Windows executable', 'MSIX bundle')),
    asset_name TEXT NOT NULL CHECK (length(asset_name) BETWEEN 1 AND 180),
    asset_url TEXT NOT NULL CHECK (length(asset_url) <= 2048),
    asset_size INTEGER NOT NULL CHECK (asset_size > 0),
    expected_sha256 TEXT NOT NULL CHECK (length(expected_sha256) = 64),
    digest_source TEXT NOT NULL CHECK (length(digest_source) <= 1024),
    expected_signer_kind TEXT NOT NULL CHECK (expected_signer_kind IN ('EXACT_SUBJECT', 'UNRESOLVED')),
    expected_signer_common_name TEXT NOT NULL CHECK (length(expected_signer_common_name) <= 256),
    expected_signer_organization TEXT NOT NULL CHECK (length(expected_signer_organization) <= 256),
    expected_signer_country TEXT NOT NULL CHECK (length(expected_signer_country) <= 16),
    package_identity_name TEXT NOT NULL CHECK (length(package_identity_name) <= 256),
    package_identity_publisher TEXT NOT NULL CHECK (length(package_identity_publisher) <= 512),
    package_identity_version TEXT NOT NULL CHECK (length(package_identity_version) <= 128),
    install_scope TEXT NOT NULL CHECK (length(install_scope) <= 256),
    elevation_required INTEGER NOT NULL CHECK (elevation_required IN (0, 1)),
    force_update_from_any_version INTEGER NOT NULL CHECK (force_update_from_any_version IN (0, 1)),
    reviewed_fingerprint TEXT NOT NULL CHECK (length(reviewed_fingerprint) = 64),
    confirmed_at TEXT NULL,
    actual_sha256 TEXT NULL CHECK (actual_sha256 IS NULL OR length(actual_sha256) = 64),
    artifact_reference TEXT NULL CHECK (artifact_reference IS NULL OR length(artifact_reference) <= 1024),
    final_asset_url TEXT NULL CHECK (final_asset_url IS NULL OR length(final_asset_url) <= 2048),
    redirect_chain_json TEXT NOT NULL DEFAULT '[]' CHECK (length(redirect_chain_json) <= 8192),
    signer_thumbprint TEXT NULL CHECK (signer_thumbprint IS NULL OR length(signer_thumbprint) <= 128),
    signer_subject TEXT NULL CHECK (signer_subject IS NULL OR length(signer_subject) <= 1024),
    revocation_checked INTEGER NOT NULL DEFAULT 0 CHECK (revocation_checked IN (0, 1)),
    error_code TEXT NULL CHECK (error_code IS NULL OR length(error_code) <= 96),
    cleanup_succeeded INTEGER NULL CHECK (cleanup_succeeded IS NULL OR cleanup_succeeded IN (0, 1)),
    created_at TEXT NOT NULL DEFAULT (strftime('%Y-%m-%dT%H:%M:%fZ', 'now')),
    updated_at TEXT NOT NULL DEFAULT (strftime('%Y-%m-%dT%H:%M:%fZ', 'now'))
) STRICT;

CREATE INDEX operations_state_updated_idx ON operations(state, updated_at DESC);
CREATE INDEX operations_catalog_idx ON operations(catalog_id, updated_at DESC);

CREATE TABLE operation_dependencies (
    operation_id TEXT NOT NULL REFERENCES operations(operation_id) ON DELETE CASCADE,
    dependency_index INTEGER NOT NULL CHECK (dependency_index >= 0),
    package_name TEXT NOT NULL CHECK (length(package_name) BETWEEN 1 AND 256),
    publisher TEXT NOT NULL CHECK (length(publisher) BETWEEN 1 AND 512),
    version TEXT NOT NULL CHECK (length(version) BETWEEN 1 AND 128),
    architecture TEXT NOT NULL CHECK (architecture IN ('x86', 'x64', 'ARM64', 'MSIX bundle')),
    asset_name TEXT NOT NULL CHECK (length(asset_name) BETWEEN 1 AND 180),
    asset_url TEXT NOT NULL CHECK (length(asset_url) <= 2048),
    asset_size INTEGER NOT NULL CHECK (asset_size > 0),
    expected_sha256 TEXT NOT NULL CHECK (length(expected_sha256) = 64),
    digest_source TEXT NOT NULL CHECK (length(digest_source) <= 1024),
    actual_sha256 TEXT NULL CHECK (actual_sha256 IS NULL OR length(actual_sha256) = 64),
    artifact_reference TEXT NULL CHECK (artifact_reference IS NULL OR length(artifact_reference) <= 1024),
    final_asset_url TEXT NULL CHECK (final_asset_url IS NULL OR length(final_asset_url) <= 2048),
    redirect_chain_json TEXT NOT NULL DEFAULT '[]' CHECK (length(redirect_chain_json) <= 8192),
    signer_thumbprint TEXT NULL CHECK (signer_thumbprint IS NULL OR length(signer_thumbprint) <= 128),
    signature_verified INTEGER NOT NULL DEFAULT 0 CHECK (signature_verified IN (0, 1)),
    PRIMARY KEY (operation_id, dependency_index)
) STRICT;

CREATE TABLE operation_events (
    event_id INTEGER PRIMARY KEY AUTOINCREMENT,
    operation_id TEXT NOT NULL REFERENCES operations(operation_id) ON DELETE CASCADE,
    state TEXT NOT NULL CHECK (state IN (
        'PENDING_REVIEW', 'AWAITING_DOWNLOAD_CONFIRMATION', 'QUEUED',
        'RESOLVING_SOURCE', 'DOWNLOADING', 'VERIFYING_DIGEST',
        'VERIFYING_SIGNATURE', 'VERIFYING_PACKAGE_IDENTITY',
        'READY_FOR_INSTALLATION', 'CANCELLED', 'FAILED', 'INTERRUPTED', 'BLOCKED'
    )),
    event_code TEXT NOT NULL CHECK (length(event_code) BETWEEN 1 AND 96),
    message TEXT NOT NULL CHECK (length(message) <= 512),
    occurred_at TEXT NOT NULL DEFAULT (strftime('%Y-%m-%dT%H:%M:%fZ', 'now'))
) STRICT;

CREATE INDEX operation_events_operation_idx ON operation_events(operation_id, event_id DESC);

CREATE TRIGGER operation_events_retain_128
AFTER INSERT ON operation_events
BEGIN
    DELETE FROM operation_events
    WHERE operation_id = NEW.operation_id
      AND event_id NOT IN (
          SELECT event_id FROM operation_events
          WHERE operation_id = NEW.operation_id
          ORDER BY event_id DESC
          LIMIT 128
      );
END;


CREATE TRIGGER operations_retain_512
AFTER INSERT ON operations
BEGIN
    DELETE FROM operations
    WHERE operation_id IN (
        SELECT operation_id FROM operations
        WHERE state IN ('READY_FOR_INSTALLATION', 'CANCELLED', 'FAILED', 'INTERRUPTED', 'BLOCKED')
        ORDER BY updated_at DESC, operation_id DESC
        LIMIT -1 OFFSET 512
    );
END;


CREATE TABLE operation_signatures (
    operation_id TEXT NOT NULL REFERENCES operations(operation_id) ON DELETE CASCADE,
    signature_index INTEGER NOT NULL CHECK (signature_index BETWEEN 0 AND 8),
    artifact_role TEXT NOT NULL CHECK (artifact_role IN ('PRIMARY', 'DEPENDENCY', 'BUNDLE_INNER')),
    common_name TEXT NOT NULL CHECK (length(common_name) <= 256),
    organization TEXT NOT NULL CHECK (length(organization) <= 256),
    country TEXT NOT NULL CHECK (length(country) <= 16),
    sha256_thumbprint TEXT NOT NULL CHECK (length(sha256_thumbprint) <= 128),
    revocation_checked INTEGER NOT NULL CHECK (revocation_checked IN (0, 1)),
    signature_verified INTEGER NOT NULL CHECK (signature_verified IN (0, 1)),
    verification_detail TEXT NOT NULL CHECK (length(verification_detail) <= 512),
    PRIMARY KEY (operation_id, signature_index)
) STRICT;


CREATE TRIGGER operations_retain_512_after_state_change
AFTER UPDATE OF state ON operations
WHEN NEW.state IN ('READY_FOR_INSTALLATION', 'CANCELLED', 'FAILED', 'INTERRUPTED', 'BLOCKED')
BEGIN
    DELETE FROM operations
    WHERE operation_id IN (
        SELECT operation_id FROM operations
        WHERE state IN ('READY_FOR_INSTALLATION', 'CANCELLED', 'FAILED', 'INTERRUPTED', 'BLOCKED')
        ORDER BY updated_at DESC, operation_id DESC
        LIMIT -1 OFFSET 512
    );
END;
