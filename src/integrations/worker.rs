use std::{
    collections::HashSet,
    sync::mpsc::{self, Receiver, SyncSender, TryRecvError, TrySendError},
    thread,
};

use super::{
    error::IntegrationError,
    github::ReqwestTransport,
    model::{PackageArchitecture, ReleaseResolution, ReleaseResolutionStatus},
    registry::IntegrationRegistry,
    resolver::ReleaseResolver,
};

const COMMAND_CAPACITY: usize = 8;
const RESULT_CAPACITY: usize = 16;

struct WorkerCommand {
    catalog_id: String,
    architecture: PackageArchitecture,
    force_refresh: bool,
}

pub struct ReleaseDiscoveryWorker {
    commands: SyncSender<WorkerCommand>,
    results: Receiver<ReleaseResolution>,
    in_flight: HashSet<(String, PackageArchitecture)>,
}

impl ReleaseDiscoveryWorker {
    pub fn spawn() -> Self {
        let (command_tx, command_rx) = mpsc::sync_channel::<WorkerCommand>(COMMAND_CAPACITY);
        let (result_tx, result_rx) = mpsc::sync_channel::<ReleaseResolution>(RESULT_CAPACITY);

        let _ = thread::Builder::new()
            .name("sakutei-release-discovery".to_owned())
            .spawn(move || {
                let registry = match IntegrationRegistry::load_embedded() {
                    Ok(registry) => registry,
                    Err(_) => {
                        while let Ok(command) = command_rx.recv() {
                            let _ = result_tx.send(unavailable_result(
                                &command.catalog_id,
                                command.architecture,
                                IntegrationError::UnknownSource,
                            ));
                        }
                        return;
                    }
                };
                let transport = match ReqwestTransport::new() {
                    Ok(transport) => transport,
                    Err(error) => {
                        while let Ok(command) = command_rx.recv() {
                            let _ = result_tx.send(unavailable_result(
                                &command.catalog_id,
                                command.architecture,
                                error.clone(),
                            ));
                        }
                        return;
                    }
                };
                let mut resolver = ReleaseResolver::new(transport, registry);
                while let Ok(command) = command_rx.recv() {
                    let mut resolution = resolver.resolve(
                        &command.catalog_id,
                        command.architecture,
                        command.force_refresh,
                    );
                    if resolution.architecture.is_none() {
                        resolution.architecture = Some(command.architecture);
                    }
                    if result_tx.send(resolution).is_err() {
                        break;
                    }
                }
            });

        Self {
            commands: command_tx,
            results: result_rx,
            in_flight: HashSet::new(),
        }
    }

    pub fn request(
        &mut self,
        catalog_id: &str,
        architecture: PackageArchitecture,
        force_refresh: bool,
    ) -> bool {
        let key = (catalog_id.to_owned(), architecture);
        if !self.in_flight.insert(key.clone()) {
            return false;
        }

        let command = WorkerCommand {
            catalog_id: catalog_id.to_owned(),
            architecture,
            force_refresh,
        };
        match self.commands.try_send(command) {
            Ok(()) => true,
            Err(TrySendError::Full(_)) | Err(TrySendError::Disconnected(_)) => {
                self.in_flight.remove(&key);
                false
            }
        }
    }

    pub fn poll(&mut self) -> Vec<ReleaseResolution> {
        let mut resolutions = Vec::new();
        loop {
            match self.results.try_recv() {
                Ok(resolution) => {
                    self.in_flight
                        .remove(&(resolution.catalog_id.clone(), resolution.architecture.unwrap_or(PackageArchitecture::X64)));
                    resolutions.push(resolution);
                }
                Err(TryRecvError::Empty | TryRecvError::Disconnected) => break,
            }
        }
        resolutions
    }

    pub fn has_pending(&self) -> bool {
        !self.in_flight.is_empty()
    }

    pub fn is_in_flight(&self, catalog_id: &str, architecture: PackageArchitecture) -> bool {
        self.in_flight.contains(&(catalog_id.to_owned(), architecture))
    }
}

fn unavailable_result(
    catalog_id: &str,
    architecture: PackageArchitecture,
    error: IntegrationError,
) -> ReleaseResolution {
    ReleaseResolution {
        catalog_id: catalog_id.to_owned(),
        status: ReleaseResolutionStatus::Unavailable,
        architecture: Some(architecture),
        release: None,
        candidate: None,
        appinstaller: None,
        last_checked_at: None,
        error: Some(error),
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn duplicate_refresh_requests_are_suppressed() {
        let mut worker = ReleaseDiscoveryWorker::spawn();
        let first = worker.request("user-defined", PackageArchitecture::X64, false);
        let second = worker.request("user-defined", PackageArchitecture::X64, true);
        assert!(first);
        assert!(!second);
        let third_arch = worker.request("user-defined", PackageArchitecture::X86, false);
        assert!(third_arch);
    }

    #[test]
    fn worker_delivers_results_without_blocking_and_clears_pending_keys() {
        let mut worker = ReleaseDiscoveryWorker::spawn();
        assert!(worker.request(
            "not-a-bundled-integration",
            PackageArchitecture::X64,
            true,
        ));

        let deadline = std::time::Instant::now() + std::time::Duration::from_secs(2);
        let result = loop {
            let results = worker.poll();
            if let Some(result) = results.into_iter().next() {
                break result;
            }
            assert!(std::time::Instant::now() < deadline, "worker result was not delivered");
            thread::sleep(std::time::Duration::from_millis(5));
        };

        assert_eq!(result.catalog_id, "not-a-bundled-integration");
        assert_eq!(result.error, Some(IntegrationError::UnknownIntegration));
        assert!(!worker.has_pending());
    }

}
