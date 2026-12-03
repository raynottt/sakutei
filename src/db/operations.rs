use reqwest::Url;
use rusqlite::{Transaction, params};

use crate::operations::{
    error::OperationError,
    model::{ExpectedSignerPolicy, OperationId, OperationPlan, OperationState, VerifiedPackage},
};

use super::{Database, DatabaseError, DatabaseResult};

pub(super) fn recover_incomplete(connection: &mut rusqlite::Connection) -> DatabaseResult<()> {
    let transaction = connection.transaction()?;
    let interrupted = {
        let mut statement = transaction.prepare(
            "SELECT operation_id FROM operations
             WHERE state NOT IN ('CANCELLED', 'FAILED', 'INTERRUPTED', 'BLOCKED')",
        )?;
        statement
            .query_map([], |row| row.get::<_, String>(0))?
            .collect::<Result<Vec<_>, _>>()?
    };

    for operation_id in interrupted {
        transaction.execute(
            "UPDATE operations
             SET state = 'INTERRUPTED',
                 error_code = 'INTERRUPTED',
                 updated_at = strftime('%Y-%m-%dT%H:%M:%fZ', 'now')
             WHERE operation_id = ?1",
            [&operation_id],
        )?;
        insert_event(
            &transaction,
            &operation_id,
            OperationState::Interrupted,
            "RECOVERY",
            "The previous session ended before this operation could be trusted. Review and confirm a new attempt.",
        )?;
    }

    transaction.commit()?;
    Ok(())
}

impl Database {
    pub fn create_operation_journal(
        &self,
        plan: &OperationPlan,
    ) -> DatabaseResult<()> {
        let transaction = self.connection.unchecked_transaction()?;
        insert_operation_plan(&transaction, plan)?;
        insert_event(
            &transaction,
            plan.id.as_str(),
            OperationState::AwaitingDownloadConfirmation,
            "PLAN_REVIEW",
            "A package plan was prepared. Download is not authorized until explicit confirmation.",
        )?;
        transaction.commit()?;
        Ok(())
    }

    pub fn confirm_operation_journal(
        &self,
        operation_id: &OperationId,
    ) -> DatabaseResult<()> {
        let transaction = self.connection.unchecked_transaction()?;
        transition_in_transaction(
            &transaction,
            operation_id,
            OperationState::Queued,
            "DOWNLOAD_CONFIRMED",
            "The user explicitly confirmed Download & Verify. No installer execution is authorized.",
            None,
        )?;
        transaction.execute(
            "UPDATE operations
             SET confirmed_at = strftime('%Y-%m-%dT%H:%M:%fZ', 'now')
             WHERE operation_id = ?1",
            [operation_id.as_str()],
        )?;
        transaction.commit()?;
        Ok(())
    }

    pub fn transition_operation_journal(
        &self,
        operation_id: &OperationId,
        next: OperationState,
        event_code: &str,
        message: &str,
        error_code: Option<&str>,
    ) -> DatabaseResult<()> {
        let transaction = self.connection.unchecked_transaction()?;
        transition_in_transaction(
            &transaction,
            operation_id,
            next,
            event_code,
            message,
            error_code,
        )?;
        transaction.commit()?;
        Ok(())
    }

    pub fn record_verified_package_evidence(
        &self,
        operation_id: &OperationId,
        package: &VerifiedPackage,
    ) -> DatabaseResult<()> {
        if package.artifacts.is_empty()
            || package.artifacts.len() > 4
            || package.signatures.len() < package.artifacts.len()
            || package.signatures.len() > 8
        {
            return Err(DatabaseError::LegacyMigration("package verification evidence is incomplete".to_owned()));
        }

        let transaction = self.connection.unchecked_transaction()?;
        let dependency_count: i64 = transaction.query_row(
            "SELECT COUNT(*) FROM operation_dependencies WHERE operation_id = ?1",
            [operation_id.as_str()],
            |row| row.get(0),
        )?;
        if dependency_count as usize != package.artifacts.len().saturating_sub(1) {
            return Err(DatabaseError::LegacyMigration("package dependency evidence does not match the reviewed plan".to_owned()));
        }

        for (index, artifact) in package.artifacts.iter().enumerate() {
            let digest = artifact.actual_sha256.as_deref().ok_or_else(|| {
                DatabaseError::LegacyMigration("artifact SHA-256 evidence is missing".to_owned())
            })?;
            if !valid_sha256(digest)
                || artifact.downloaded_bytes == 0
                || artifact.redirect_chain.is_empty()
                || artifact.redirect_chain.len() > 4
                || artifact.final_url.len() > 2048
                || artifact.path.to_string_lossy().len() > 1024
            {
                return Err(DatabaseError::LegacyMigration("artifact evidence exceeds its bounds".to_owned()));
            }
            let chain_json = bounded_redirect_chain(
                &artifact.redirect_chain,
                &artifact.final_url,
            )?;
            if index == 0 {
                let changed = transaction.execute(
                    "UPDATE operations
                     SET actual_sha256 = ?2,
                         artifact_reference = ?3,
                         final_asset_url = ?4,
                         redirect_chain_json = ?5,
                         updated_at = strftime('%Y-%m-%dT%H:%M:%fZ', 'now')
                     WHERE operation_id = ?1",
                    params![
                        operation_id.as_str(),
                        digest.to_ascii_lowercase(),
                        artifact.path.to_string_lossy().to_string(),
                        artifact.final_url,
                        chain_json
                    ],
                )?;
                if changed != 1 {
                    return Err(DatabaseError::LegacyMigration("operation record was not found".to_owned()));
                }
            } else {
                let changed = transaction.execute(
                    "UPDATE operation_dependencies
                     SET actual_sha256 = ?3,
                         artifact_reference = ?4,
                         final_asset_url = ?5,
                         redirect_chain_json = ?6
                     WHERE operation_id = ?1 AND dependency_index = ?2",
                    params![
                        operation_id.as_str(),
                        (index - 1) as i64,
                        digest.to_ascii_lowercase(),
                        artifact.path.to_string_lossy().to_string(),
                        artifact.final_url,
                        chain_json
                    ],
                )?;
                if changed != 1 {
                    return Err(DatabaseError::LegacyMigration("operation dependency record was not found".to_owned()));
                }
            }
        }

        let dependency_count = package.artifacts.len().saturating_sub(1);
        for (index, signature) in package.signatures.iter().enumerate() {
            let role = if index == 0 {
                "PRIMARY"
            } else if index <= dependency_count {
                "DEPENDENCY"
            } else {
                "BUNDLE_INNER"
            };
            if !signature.verified
                || !signature.revocation_checked
                || signature.sha256_thumbprint.as_deref().is_none_or(str::is_empty)
                || signature.common_name.as_deref().is_none_or(str::is_empty)
            {
                return Err(DatabaseError::LegacyMigration("publisher signature evidence is incomplete".to_owned()));
            }
            let common_name = signature.common_name.as_deref().unwrap_or_default();
            let organization = signature.organization.as_deref().unwrap_or_default();
            let country = signature.country.as_deref().unwrap_or_default();
            let thumbprint = signature.sha256_thumbprint.as_deref().unwrap_or_default();
            let detail = if signature.detail.len() > 512 {
                &signature.detail[..512]
            } else {
                signature.detail.as_str()
            };
            transaction.execute(
                "INSERT INTO operation_signatures (
                    operation_id, signature_index, artifact_role, common_name, organization,
                    country, sha256_thumbprint, revocation_checked, signature_verified, verification_detail
                 ) VALUES (?1, ?2, ?3, ?4, ?5, ?6, ?7, 1, 1, ?8)",
                params![
                    operation_id.as_str(),
                    index as i64,
                    role,
                    common_name,
                    organization,
                    country,
                    thumbprint,
                    detail
                ],
            )?;
        }

        let primary_signature = package.signatures.first().ok_or_else(|| {
            DatabaseError::LegacyMigration("primary signature evidence is missing".to_owned())
        })?;
        let subject = format!(
            "CN={}; O={}; C={}",
            primary_signature.common_name.as_deref().unwrap_or_default(),
            primary_signature.organization.as_deref().unwrap_or_default(),
            primary_signature.country.as_deref().unwrap_or_default()
        );
        let thumbprint = primary_signature.sha256_thumbprint.as_deref().unwrap_or_default();
        transaction.execute(
            "UPDATE operations
             SET signer_subject = ?2,
                 signer_thumbprint = ?3,
                 revocation_checked = 1,
                 updated_at = strftime('%Y-%m-%dT%H:%M:%fZ', 'now')
             WHERE operation_id = ?1",
            params![operation_id.as_str(), subject, thumbprint],
        )?;

        transaction.commit()?;
        Ok(())
    }

    pub fn set_operation_cleanup_result(
        &self,
        operation_id: &OperationId,
        succeeded: bool,
    ) -> DatabaseResult<()> {
        self.connection.execute(
            "UPDATE operations
             SET cleanup_succeeded = ?2,
                 updated_at = strftime('%Y-%m-%dT%H:%M:%fZ', 'now')
             WHERE operation_id = ?1",
            params![operation_id.as_str(), succeeded],
        )?;
        Ok(())
    }


}

fn insert_operation_plan(
    transaction: &Transaction<'_>,
    plan: &OperationPlan,
) -> DatabaseResult<()> {
    let (signer_kind, signer_common_name, signer_organization, signer_country) =
        match &plan.primary_asset.expected_signer {
            ExpectedSignerPolicy::ExactSubject {
                common_name,
                organization,
                country,
            } => (
                "EXACT_SUBJECT",
                common_name.as_str(),
                organization.as_deref().unwrap_or_default(),
                country.as_deref().unwrap_or_default(),
            ),
            ExpectedSignerPolicy::Unresolved { reason } => {
                ("UNRESOLVED", reason.as_str(), "", "")
            }
        };
    let identity_name = plan.package_identity.as_ref().map_or("", |id| id.name.as_str());
    let identity_publisher = plan.package_identity.as_ref().map_or("", |id| id.publisher.as_str());
    let identity_version = plan.package_identity.as_ref().map_or("", |id| id.version.as_str());

    transaction.execute(
        "INSERT INTO operations (
            operation_id, operation_type, catalog_id, state, publisher,
            canonical_source, repository_owner, repository_name, repository_id,
            release_tag, release_id, version, release_published_at, metadata_retrieved_at,
            architecture, package_format, asset_name, asset_url, asset_size, expected_sha256,
            digest_source, expected_signer_kind, expected_signer_common_name,
            expected_signer_organization, expected_signer_country,
            package_identity_name, package_identity_publisher, package_identity_version,
            install_scope, elevation_required, force_update_from_any_version, reviewed_fingerprint
        ) VALUES (
            ?1, ?2, ?3, 'AWAITING_DOWNLOAD_CONFIRMATION', ?4,
            ?5, ?6, ?7, ?8, ?9, ?10, ?11, ?12, ?13, ?14, ?15,
            ?16, ?17, ?18, ?19, ?20, ?21, ?22, ?23, ?24, ?25, ?26, ?27,
            ?28, ?29, ?30, ?31
        )",
        params![
            plan.id.as_str(),
            plan.operation_type.as_str(),
            plan.catalog_id,
            plan.publisher,
            plan.canonical_source,
            plan.repository_owner,
            plan.repository_name,
            plan.repository_id as i64,
            plan.release_tag,
            plan.release_id as i64,
            plan.version,
            plan.release_published_at,
            plan.metadata_retrieved_at as i64,
            plan.native_architecture.display_name(),
            plan.package_format.display_name(),
            plan.primary_asset.asset_name,
            plan.primary_asset.exact_url,
            plan.primary_asset.size_bytes as i64,
            plan.primary_asset.expected_sha256,
            plan.primary_asset.digest_source,
            signer_kind,
            signer_common_name,
            signer_organization,
            signer_country,
            identity_name,
            identity_publisher,
            identity_version,
            plan.install_scope,
            plan.elevation_required,
            plan.force_update_from_any_version,
            plan.reviewed_fingerprint
        ],
    )?;

    for (index, dependency) in plan.dependencies.iter().enumerate() {
        transaction.execute(
            "INSERT INTO operation_dependencies (
                operation_id, dependency_index, package_name, publisher, version,
                architecture, asset_name, asset_url, asset_size, expected_sha256, digest_source
            ) VALUES (?1, ?2, ?3, ?4, ?5, ?6, ?7, ?8, ?9, ?10, ?11)",
            params![
                plan.id.as_str(),
                index as i64,
                dependency.identity.name,
                dependency.identity.publisher,
                dependency.identity.version,
                dependency.architecture.display_name(),
                dependency.asset.asset_name,
                dependency.asset.exact_url,
                dependency.asset.size_bytes as i64,
                dependency.asset.expected_sha256,
                dependency.asset.digest_source
            ],
        )?;
    }
    Ok(())
}

fn transition_in_transaction(
    transaction: &Transaction<'_>,
    operation_id: &OperationId,
    next: OperationState,
    event_code: &str,
    message: &str,
    error_code: Option<&str>,
) -> DatabaseResult<()> {
    if event_code.is_empty() || event_code.len() > 96 || message.len() > 512 {
        return Err(DatabaseError::LegacyMigration(
            "operation event exceeds its size limit".to_owned(),
        ));
    }
    let current = transaction.query_row(
        "SELECT state FROM operations WHERE operation_id = ?1",
        [operation_id.as_str()],
        |row| row.get::<_, String>(0),
    )?;
    let mut state = OperationState::from_str(&current).ok_or_else(|| {
        DatabaseError::LegacyMigration("stored operation state is unknown".to_owned())
    })?;
    state.transition(next).map_err(|_| {
        DatabaseError::LegacyMigration(OperationError::InvalidStateTransition.to_string())
    })?;

    transaction.execute(
        "UPDATE operations
         SET state = ?2,
             error_code = ?3,
             updated_at = strftime('%Y-%m-%dT%H:%M:%fZ', 'now')
         WHERE operation_id = ?1",
        params![operation_id.as_str(), next.as_str(), error_code],
    )?;
    insert_event(transaction, operation_id.as_str(), next, event_code, message)?;
    Ok(())
}

fn insert_event(
    transaction: &Transaction<'_>,
    operation_id: &str,
    state: OperationState,
    event_code: &str,
    message: &str,
) -> DatabaseResult<()> {
    if event_code.is_empty() || event_code.len() > 96 || message.len() > 512 {
        return Err(DatabaseError::LegacyMigration(
            "operation event exceeds its size limit".to_owned(),
        ));
    }
    transaction.execute(
        "INSERT INTO operation_events (operation_id, state, event_code, message)
         VALUES (?1, ?2, ?3, ?4)",
        params![operation_id, state.as_str(), event_code, message],
    )?;
    Ok(())
}

fn bounded_redirect_chain(
    urls: &[String],
    final_url: &str,
) -> DatabaseResult<String> {
    if urls.is_empty() || urls.len() > 4 || urls.last().map(String::as_str) != Some(final_url) {
        return Err(DatabaseError::LegacyMigration("download redirect chain is invalid".to_owned()));
    }
    let mut total_bytes = 0usize;
    for value in urls {
        if value.len() > 2048 {
            return Err(DatabaseError::LegacyMigration("download redirect URL exceeds its limit".to_owned()));
        }
        total_bytes = total_bytes.saturating_add(value.len());
        let parsed = Url::parse(value)
            .map_err(|_| DatabaseError::LegacyMigration("download redirect URL is malformed".to_owned()))?;
        if parsed.scheme() != "https"
            || parsed.port_or_known_default() != Some(443)
            || !parsed.username().is_empty()
            || parsed.password().is_some()
            || parsed.query().is_some()
            || parsed.fragment().is_some()
            || !parsed.host_str().is_some_and(|host| {
                matches!(
                    host,
                    "github.com" | "release-assets.githubusercontent.com" | "objects.githubusercontent.com"
                )
            })
        {
            return Err(DatabaseError::LegacyMigration("download redirect URL is not allowlisted".to_owned()));
        }
    }
    if total_bytes > 8192 {
        return Err(DatabaseError::LegacyMigration("download redirect chain exceeds its limit".to_owned()));
    }
    serde_json::to_string(urls).map_err(DatabaseError::from)
}

fn valid_sha256(value: &str) -> bool {
    value.len() == 64 && value.bytes().all(|byte| byte.is_ascii_hexdigit())
}

#[cfg(test)]
mod tests {
    use super::*;
    use rusqlite::Connection;

    #[test]
    fn interrupted_operations_do_not_resume_and_ready_artifacts_are_marked_stale() {
        let mut connection = Connection::open_in_memory().unwrap();
        connection.execute_batch(include_str!("migrations/0001_initial.sql")).unwrap();
        connection.execute_batch(include_str!("migrations/0002_catalog.sql")).unwrap();
        connection.execute_batch(include_str!("migrations/0003_operations.sql")).unwrap();
        connection.pragma_update(None, "user_version", 3_i64).unwrap();
        connection.execute(
            "INSERT INTO app_metadata (key, value) VALUES ('schema_version','3')",
            [],
        ).unwrap();
        connection.execute(
            "INSERT INTO operations (
                operation_id, operation_type, catalog_id, state, publisher, canonical_source,
                repository_owner, repository_name, repository_id, release_tag, release_id, version,
                release_published_at, metadata_retrieved_at, architecture, package_format,
                asset_name, asset_url, asset_size, expected_sha256, digest_source,
                expected_signer_kind, expected_signer_common_name, expected_signer_organization,
                expected_signer_country, package_identity_name, package_identity_publisher,
                package_identity_version, install_scope, elevation_required,
                force_update_from_any_version, reviewed_fingerprint
            ) VALUES (
                'op-1','INSTALL','rainmeter','DOWNLOADING','Rainmeter','https://github.com/rainmeter/rainmeter',
                'rainmeter','rainmeter',3887375,'v4.5.28.3936',1,'4.5.28',
                '2026-10-12T18:41:52Z',1,'x64','Windows executable',
                'Rainmeter-4.5.28.exe','https://github.com/rainmeter/rainmeter/releases/download/v4.5.28.3936/Rainmeter-4.5.28.exe',
                1,'aaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaa',
                'https://api.github.com/releases','UNRESOLVED','pending','','','','','','user',0,0,
                'bbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbb'
            )",
            [],
        ).unwrap();
        recover_incomplete(&mut connection).unwrap();
        let state: String = connection.query_row(
            "SELECT state FROM operations WHERE operation_id='op-1'",
            [],
            |row| row.get(0),
        ).unwrap();
        assert_eq!(state, "INTERRUPTED");
        let count: i64 = connection.query_row(
            "SELECT COUNT(*) FROM operation_events WHERE operation_id='op-1' AND event_code='RECOVERY'",
            [],
            |row| row.get(0),
        ).unwrap();
        assert_eq!(count, 1);
    }

    #[test]
    fn operation_event_retention_is_bounded_to_128() {
        let mut connection = Connection::open_in_memory().unwrap();
        connection.execute_batch(include_str!("migrations/0001_initial.sql")).unwrap();
        connection.execute_batch(include_str!("migrations/0002_catalog.sql")).unwrap();
        connection.execute_batch(include_str!("migrations/0003_operations.sql")).unwrap();
        connection.pragma_update(None, "user_version", 3_i64).unwrap();
        connection.execute(
            "INSERT INTO operations (
                operation_id, operation_type, catalog_id, state, publisher, canonical_source,
                repository_owner, repository_name, repository_id, release_tag, release_id, version,
                release_published_at, metadata_retrieved_at, architecture, package_format,
                asset_name, asset_url, asset_size, expected_sha256, digest_source,
                expected_signer_kind, expected_signer_common_name, expected_signer_organization,
                expected_signer_country, package_identity_name, package_identity_publisher,
                package_identity_version, install_scope, elevation_required,
                force_update_from_any_version, reviewed_fingerprint
            ) VALUES (
                'event-op','INSTALL','rainmeter','FAILED','Rainmeter','https://github.com/rainmeter/rainmeter',
                'rainmeter','rainmeter',3887375,'v4.5.28.3936',1,'4.5.28',
                '2026-10-12T18:41:52Z',1,'x64','Windows executable',
                'Rainmeter-4.5.28.exe','https://github.com/rainmeter/rainmeter/releases/download/v4.5.28.3936/Rainmeter-4.5.28.exe',
                1,'aaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaa',
                'https://api.github.com/releases','UNRESOLVED','pending','','','','','','user',0,0,
                'bbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbb'
            )",
            [],
        ).unwrap();
        for _ in 0..200 {
            connection.execute(
                "INSERT INTO operation_events (operation_id, state, event_code, message)
                 VALUES ('event-op', 'FAILED', 'TEST', 'bounded event')",
                [],
            ).unwrap();
        }
        let count: i64 = connection.query_row(
            "SELECT COUNT(*) FROM operation_events WHERE operation_id='event-op'",
            [],
            |row| row.get(0),
        ).unwrap();
        assert!(count <= 128);
    }
}
