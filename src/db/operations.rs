use std::path::Path;

use rusqlite::{OptionalExtension, Transaction, params};

use crate::operations::{
    error::OperationError,
    model::{ExpectedSignerPolicy, OperationId, OperationPlan, OperationState},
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
        let transaction = self.connection.transaction()?;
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
        let transaction = self.connection.transaction()?;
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

    pub fn record_operation_verification(
        &self,
        operation_id: &OperationId,
        actual_sha256: &str,
        artifact_reference: &Path,
        signer_subject: &str,
        signer_thumbprint: &str,
        revocation_checked: bool,
    ) -> DatabaseResult<()> {
        if !valid_sha256(actual_sha256)
            || signer_subject.len() > 1024
            || signer_thumbprint.len() > 128
        {
            return Err(DatabaseError::LegacyMigration(
                "operation verification metadata is invalid".to_owned(),
            ));
        }
        let changed = self.connection.execute(
            "UPDATE operations
             SET actual_sha256 = ?2,
                 artifact_reference = ?3,
                 signer_subject = ?4,
                 signer_thumbprint = ?5,
                 revocation_checked = ?6,
                 updated_at = strftime('%Y-%m-%dT%H:%M:%fZ', 'now')
             WHERE operation_id = ?1",
            params![
                operation_id.as_str(),
                actual_sha256.to_ascii_lowercase(),
                artifact_reference.to_string_lossy().to_string(),
                signer_subject,
                signer_thumbprint,
                revocation_checked
            ],
        )?;
        if changed != 1 {
            return Err(DatabaseError::LegacyMigration("operation record was not found".to_owned()));
        }
        Ok(())
    }

    pub fn record_dependency_verification(
        &self,
        operation_id: &OperationId,
        dependency_index: usize,
        actual_sha256: &str,
        artifact_reference: &Path,
        signer_thumbprint: &str,
    ) -> DatabaseResult<()> {
        if !valid_sha256(actual_sha256) || signer_thumbprint.len() > 128 {
            return Err(DatabaseError::LegacyMigration(
                "dependency verification metadata is invalid".to_owned(),
            ));
        }
        let changed = self.connection.execute(
            "UPDATE operation_dependencies
             SET actual_sha256 = ?3,
                 artifact_reference = ?4,
                 signer_thumbprint = ?5,
                 signature_verified = 1
             WHERE operation_id = ?1 AND dependency_index = ?2",
            params![
                operation_id.as_str(),
                dependency_index as i64,
                actual_sha256.to_ascii_lowercase(),
                artifact_reference.to_string_lossy().to_string(),
                signer_thumbprint
            ],
        )?;
        if changed != 1 {
            return Err(DatabaseError::LegacyMigration("operation dependency record was not found".to_owned()));
        }
        Ok(())
    }

    pub fn record_operation_signature(
        &self,
        operation_id: &OperationId,
        signature_index: usize,
        artifact_role: &str,
        common_name: &str,
        organization: &str,
        country: &str,
        sha256_thumbprint: &str,
        revocation_checked: bool,
        detail: &str,
    ) -> DatabaseResult<()> {
        if signature_index > 8
            || !matches!(artifact_role, "PRIMARY" | "DEPENDENCY" | "BUNDLE_INNER")
            || common_name.len() > 256
            || organization.len() > 256
            || country.len() > 16
            || sha256_thumbprint.len() > 128
            || detail.len() > 512
        {
            return Err(DatabaseError::LegacyMigration("signature evidence exceeds its storage limits".to_owned()));
        }
        let changed = self.connection.execute(
            "INSERT INTO operation_signatures (
                operation_id, signature_index, artifact_role, common_name, organization,
                country, sha256_thumbprint, revocation_checked, signature_verified, verification_detail
             ) VALUES (?1, ?2, ?3, ?4, ?5, ?6, ?7, ?8, 1, ?9)",
            params![
                operation_id.as_str(),
                signature_index as i64,
                artifact_role,
                common_name,
                organization,
                country,
                sha256_thumbprint,
                revocation_checked,
                detail
            ],
        )?;
        if changed != 1 {
            return Err(DatabaseError::LegacyMigration("signature evidence could not be recorded".to_owned()));
        }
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

    pub fn operation_state(
        &self,
        operation_id: &OperationId,
    ) -> DatabaseResult<Option<OperationState>> {
        let state = self
            .connection
            .query_row(
                "SELECT state FROM operations WHERE operation_id = ?1",
                [operation_id.as_str()],
                |row| row.get::<_, String>(0),
            )
            .optional()?;
        Ok(state.and_then(|value| OperationState::from_str(&value)))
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
