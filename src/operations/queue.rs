use std::collections::{HashMap, VecDeque};

use super::{
    error::OperationError,
    model::{OperationId, OperationPlan, OperationType},
};

pub const MAX_QUEUED_OPERATIONS: usize = 8;
pub const MAX_ACTIVE_OPERATIONS: usize = 1;

#[derive(Default)]
pub struct OperationQueue {
    queued: VecDeque<OperationPlan>,
    active: Option<OperationPlan>,
    catalog_locks: HashMap<String, OperationType>,
}

impl OperationQueue {
    pub fn enqueue(&mut self, plan: OperationPlan) -> Result<(), OperationError> {
        if self.queued.len() >= MAX_QUEUED_OPERATIONS {
            return Err(OperationError::OperationQueueFull);
        }
        if let Some(existing) = self.catalog_locks.get(&plan.catalog_id) {
            return if *existing == plan.operation_type {
                Err(OperationError::DuplicateOperation)
            } else {
                Err(OperationError::ConflictingOperation)
            };
        }
        self.catalog_locks
            .insert(plan.catalog_id.clone(), plan.operation_type);
        self.queued.push_back(plan);
        Ok(())
    }

    pub fn begin_next(&mut self) -> Option<&OperationPlan> {
        if self.active.is_none() {
            self.active = self.queued.pop_front();
        }
        self.active.as_ref()
    }

    pub fn active(&self) -> Option<&OperationPlan> {
        self.active.as_ref()
    }

    pub fn finish_active(&mut self, id: &OperationId) -> Result<OperationPlan, OperationError> {
        if self.active.as_ref().map(|plan| &plan.id) != Some(id) {
            return Err(OperationError::OperationNotFound);
        }
        let completed = self.active.take().ok_or(OperationError::OperationNotFound)?;
        self.catalog_locks.remove(&completed.catalog_id);
        Ok(completed)
    }

    pub fn cancel_queued(&mut self, id: &OperationId) -> Result<OperationPlan, OperationError> {
        let index = self
            .queued
            .iter()
            .position(|plan| &plan.id == id)
            .ok_or(OperationError::OperationNotFound)?;
        let plan = self.queued.remove(index).ok_or(OperationError::OperationNotFound)?;
        self.catalog_locks.remove(&plan.catalog_id);
        Ok(plan)
    }

    pub fn queued_len(&self) -> usize {
        self.queued.len()
    }

    pub fn has_active(&self) -> bool {
        self.active.is_some()
    }

    pub fn is_locked(&self, catalog_id: &str) -> bool {
        self.catalog_locks.contains_key(catalog_id)
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::integrations::model::{PackageArchitecture, PackageFormat};

    fn plan(id: &str, operation_type: OperationType) -> OperationPlan {
        OperationPlan {
            id: OperationId(id.to_owned()),
            operation_type,
            catalog_id: id.to_owned(),
            display_name: id.to_owned(),
            publisher: String::new(),
            canonical_source: String::new(),
            repository_owner: String::new(),
            repository_name: String::new(),
            repository_id: 1,
            release_tag: String::new(),
            release_id: 1,
            version: String::new(),
            release_published_at: String::new(),
            metadata_retrieved_at: 0,
            native_architecture: PackageArchitecture::X64,
            package_format: PackageFormat::Exe,
            primary_asset: super::super::model::PlannedAsset {
                role: "primary".into(),
                asset_name: "setup.exe".into(),
                exact_url: "https://github.com/example/example/releases/download/v1/setup.exe".into(),
                size_bytes: 1,
                expected_sha256: "a".repeat(64),
                digest_source: "fixture".into(),
                expected_signer: super::super::model::ExpectedSignerPolicy::Unresolved { reason: "fixture".into() },
                package_identity: None,
                architecture: PackageArchitecture::X64,
            },
            package_identity: None,
            dependencies: vec![],
            install_scope: "user".into(),
            elevation_required: false,
            known_system_effects: vec![],
            configuration_concerns: vec![],
            force_update_from_any_version: false,
            reviewed_fingerprint: "fixture".into(),
        }
    }

    #[test]
    fn queue_is_fifo_and_has_exactly_one_active_operation() {
        let mut queue = OperationQueue::default();
        queue.enqueue(plan("a", OperationType::Install)).unwrap();
        queue.enqueue(plan("b", OperationType::Install)).unwrap();
        assert_eq!(queue.queued_len(), 2);
        assert_eq!(MAX_ACTIVE_OPERATIONS, 1);
        assert!(!queue.has_active());
        assert_eq!(queue.begin_next().unwrap().catalog_id, "a");
        assert!(queue.has_active());
        assert_eq!(queue.active().unwrap().catalog_id, "a");
        assert_eq!(queue.begin_next().unwrap().catalog_id, "a");
        assert_eq!(queue.finish_active(&OperationId("a".into())).unwrap().catalog_id, "a");
        assert!(!queue.has_active());
        assert_eq!(queue.begin_next().unwrap().catalog_id, "b");
        assert!(queue.has_active());
    }

    #[test]
    fn queue_rejects_duplicate_and_conflicting_catalog_operations() {
        let mut queue = OperationQueue::default();
        queue.enqueue(plan("rainmeter", OperationType::Install)).unwrap();
        assert_eq!(
            queue.enqueue(plan("rainmeter", OperationType::Install)).unwrap_err(),
            OperationError::DuplicateOperation
        );
        assert_eq!(
            queue.enqueue(plan("rainmeter", OperationType::Update)).unwrap_err(),
            OperationError::ConflictingOperation
        );
    }

    #[test]
    fn queue_is_bounded_to_eight_pending_operations() {
        assert_eq!(MAX_ACTIVE_OPERATIONS, 1);
        let mut queue = OperationQueue::default();
        for index in 0..MAX_QUEUED_OPERATIONS {
            queue.enqueue(plan(&format!("program-{index}"), OperationType::Install)).unwrap();
        }
        assert_eq!(queue.queued_len(), MAX_QUEUED_OPERATIONS);
        assert_eq!(
            queue.enqueue(plan("ninth", OperationType::Install)).unwrap_err(),
            OperationError::OperationQueueFull
        );
    }

    #[test]
    fn cancelled_queued_operations_release_the_catalog_lock() {
        let mut queue = OperationQueue::default();
        queue.enqueue(plan("rainmeter", OperationType::Install)).unwrap();
        queue.cancel_queued(&OperationId("rainmeter".into())).unwrap();
        assert!(!queue.is_locked("rainmeter"));
    }
}
