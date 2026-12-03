use std::time::{SystemTime, UNIX_EPOCH};

use serde::Deserialize;

use super::{
    cache::{CacheKey, CachedRelease, ReleaseCache},
    error::IntegrationError,
    github::{HttpTransport, HttpValidators},
    model::{
        IntegrationClassification, PackageArchitecture, ReleaseChannel, ReleaseResolution,
        ReleaseResolutionStatus,
    },
    registry::IntegrationRegistry,
    release::{parse_appinstaller_feed, parse_release_list, select_package_candidate},
};

#[derive(Debug, Deserialize)]
struct RepositoryIdentity {
    id: u64,
    name: String,
    full_name: String,
    owner: RepositoryOwner,
}

#[derive(Debug, Deserialize)]
struct RepositoryOwner {
    login: String,
}

pub struct ReleaseResolver<T: HttpTransport> {
    transport: T,
    registry: IntegrationRegistry,
    cache: ReleaseCache,
}

impl<T: HttpTransport> ReleaseResolver<T> {
    pub fn new(transport: T, registry: IntegrationRegistry) -> Self {
        Self {
            transport,
            registry,
            cache: ReleaseCache::default(),
        }
    }

    pub fn resolve(
        &mut self,
        catalog_id: &str,
        architecture: PackageArchitecture,
        force_refresh: bool,
    ) -> ReleaseResolution {
        let source_entry = match self.registry.get(catalog_id) {
            Ok(entry) => entry,
            Err(error) => return failed_resolution(catalog_id, architecture, error, None),
        };
        if source_entry.classification == IntegrationClassification::HoldForReview {
            return ReleaseResolution::hold(catalog_id);
        }
        let Some(source) = source_entry.source.as_ref() else {
            return failed_resolution(
                catalog_id,
                architecture,
                IntegrationError::UnknownSource,
                None,
            );
        };

        let key = CacheKey {
            catalog_id: catalog_id.to_owned(),
            repository_id: source.repository_id,
            architecture,
            channel: ReleaseChannel::Stable,
        };
        let cached = self.cache.get(&key);

        if !force_refresh
            && cached
                .as_ref()
                .is_some_and(|entry| ReleaseCache::is_fresh(entry, SystemTime::now()))
        {
            let mut resolution = cached.expect("fresh entry was checked").resolution;
            resolution.status = ReleaseResolutionStatus::Cached;
            resolution.error = None;
            return resolution;
        }

        let cached_is_fresh = cached
            .as_ref()
            .is_some_and(|entry| ReleaseCache::is_fresh(entry, SystemTime::now()));
        match self.resolve_from_source(
            catalog_id,
            source,
            architecture,
            cached.as_ref(),
            cached_is_fresh,
        ) {
            Ok((mut resolution, release_validators, feed_validators)) => {
                resolution.status = ReleaseResolutionStatus::Fresh;
                resolution.last_checked_at = Some(unix_now());
                self.cache.insert(
                    key,
                    CachedRelease {
                        resolution: resolution.clone(),
                        release_validators,
                        feed_validators,
                        stored_at: SystemTime::now(),
                        last_used: 0,
                    },
                );
                resolution
            }
            Err(error) => match cached {
                Some(entry) => {
                    let mut stale = entry.resolution;
                    stale.status = ReleaseResolutionStatus::Stale;
                    stale.candidate = None;
                    stale.last_checked_at = Some(unix_now());
                    stale.error = Some(error);
                    stale
                }
                None => failed_resolution(catalog_id, architecture, error, Some(unix_now())),
            },
        }
    }

    fn resolve_from_source(
        &self,
        catalog_id: &str,
        source: &super::model::GitHubSource,
        architecture: PackageArchitecture,
        cached: Option<&CachedRelease>,
        cached_is_fresh: bool,
    ) -> Result<
        (
            ReleaseResolution,
            HttpValidators,
            HttpValidators,
        ),
        IntegrationError,
    > {
        self.verify_repository_identity(source)?;

        let no_validators = HttpValidators::default();
        let previous_release = cached
            .filter(|_| cached_is_fresh)
            .and_then(|entry| entry.resolution.release.as_ref());
        let release_response = self.transport.get(
            &source.release_endpoint,
            cached
                .map(|entry| &entry.release_validators)
                .unwrap_or(&no_validators),
        )?;
        let release_validators = release_response.validators.clone();

        let release = if release_response.status == 304 {
            previous_release
                .cloned()
                .ok_or(IntegrationError::CacheExpired)?
        } else {
            let (releases, _) =
                parse_release_list(&release_response, source, unix_now())?;
            releases
                .into_iter()
                .next()
                .ok_or(IntegrationError::NoStableRelease)?
        };

        let mut appinstaller = None;
        let mut feed_validators = HttpValidators::default();
        if let Some(feed) = source.appinstaller_feed.as_ref() {
            let feed_response = self.transport.get(
                &feed.url,
                cached
                    .map(|entry| &entry.feed_validators)
                    .unwrap_or(&no_validators),
            )?;
            feed_validators = feed_response.validators.clone();
            appinstaller = if feed_response.status == 304 {
                cached
                    .filter(|_| cached_is_fresh)
                    .and_then(|entry| entry.resolution.appinstaller.clone())
                    .ok_or(IntegrationError::CacheExpired)
                    .map(Some)?
            } else {
                Some(parse_appinstaller_feed(
                    &feed_response.body,
                    feed,
                    &release,
                )?)
            };
        }

        let candidate = select_package_candidate(
            catalog_id,
            source,
            &release,
            architecture,
            appinstaller.as_ref(),
        )?;

        Ok((
            ReleaseResolution {
                catalog_id: catalog_id.to_owned(),
                status: ReleaseResolutionStatus::Fresh,
                architecture: Some(architecture),
                release: Some(release),
                candidate: Some(candidate),
                appinstaller,
                last_checked_at: Some(unix_now()),
                error: None,
            },
            release_validators,
            feed_validators,
        ))
    }

    fn verify_repository_identity(
        &self,
        source: &super::model::GitHubSource,
    ) -> Result<(), IntegrationError> {
        let endpoint = format!(
            "https://api.github.com/repos/{}/{}",
            source.owner, source.repository
        );
        let response = self
            .transport
            .get(&endpoint, &HttpValidators::default())?;
        if response.status != 200 {
            return Err(IntegrationError::RepositoryUnavailable);
        }
        let repository: RepositoryIdentity = serde_json::from_slice(&response.body)
            .map_err(|_| IntegrationError::RepositoryUnavailable)?;
        if repository.id != source.repository_id
            || repository.owner.login != source.owner
            || repository.name != source.repository
            || repository.full_name != format!("{}/{}", source.owner, source.repository)
        {
            return Err(IntegrationError::RepositoryIdentityMismatch);
        }
        Ok(())
    }
}

fn failed_resolution(
    catalog_id: &str,
    architecture: PackageArchitecture,
    error: IntegrationError,
    checked_at: Option<u64>,
) -> ReleaseResolution {
    let status = if matches!(
        error,
        IntegrationError::NetworkUnavailable
            | IntegrationError::RateLimited
            | IntegrationError::RepositoryUnavailable
    ) {
        ReleaseResolutionStatus::Unavailable
    } else {
        ReleaseResolutionStatus::Error
    };
    ReleaseResolution {
        catalog_id: catalog_id.to_owned(),
        status,
        architecture: Some(architecture),
        release: None,
        candidate: None,
        appinstaller: None,
        last_checked_at: checked_at,
        error: Some(error),
    }
}

pub fn unix_now() -> u64 {
    SystemTime::now()
        .duration_since(UNIX_EPOCH)
        .map_or(0, |duration| duration.as_secs())
}

#[cfg(test)]
mod tests {
    use std::sync::{Arc, Mutex};

    use super::*;
    use crate::integrations::github::{HttpResponse, HttpValidators, HttpTransport};

    #[derive(Clone)]
    struct FakeTransport {
        responses: Arc<Mutex<Vec<Result<HttpResponse, IntegrationError>>>>,
        requests: Arc<Mutex<Vec<String>>>,
        validators_seen: Arc<Mutex<Vec<HttpValidators>>>,
    }

    impl FakeTransport {
        fn new(responses: Vec<Result<HttpResponse, IntegrationError>>) -> Self {
            Self {
                responses: Arc::new(Mutex::new(responses)),
                requests: Arc::new(Mutex::new(Vec::new())),
                validators_seen: Arc::new(Mutex::new(Vec::new())),
            }
        }

        fn count(&self) -> usize {
            self.requests.lock().unwrap().len()
        }

        fn validators_seen(&self) -> Vec<HttpValidators> {
            self.validators_seen.lock().unwrap().clone()
        }
    }

    impl HttpTransport for FakeTransport {
        fn get(&self, url: &str, validators: &HttpValidators) -> Result<HttpResponse, IntegrationError> {
            self.requests.lock().unwrap().push(url.to_owned());
            self.validators_seen.lock().unwrap().push(validators.clone());
            self.responses.lock().unwrap().remove(0)
        }
    }

    fn ok(body: &str) -> Result<HttpResponse, IntegrationError> {
        Ok(HttpResponse {
            status: 200,
            body: body.as_bytes().to_vec(),
            validators: HttpValidators {
                etag: Some("\"fixture-etag\"".into()),
                last_modified: Some("Wed, 02 Dec 2026 12:00:00 GMT".into()),
            },
        })
    }

    fn repo_identity(owner: &str, name: &str, id: u64) -> String {
        format!(r#"{{"id":{id},"name":"{name}","full_name":"{owner}/{name}","owner":{{"login":"{owner}"}}}}"#)
    }

    fn rainmeter_releases() -> String {
        r#"[{
            "id":100,"tag_name":"v4.5.28.3936","draft":false,"prerelease":false,
            "created_at":"2026-10-12T17:04:55Z","published_at":"2026-10-12T18:41:52Z","updated_at":"2026-10-12T22:51:14Z",
            "html_url":"https://github.com/rainmeter/rainmeter/releases/tag/v4.5.28.3936",
            "assets":[{
                "name":"Rainmeter-4.5.28.exe","size":2634752,
                "browser_download_url":"https://github.com/rainmeter/rainmeter/releases/download/v4.5.28.3936/Rainmeter-4.5.28.exe",
                "content_type":"application/x-msdownload",
                "digest":"sha256:de6e010f8c28882bc28dcd8f319c899f34dfddec51e1e4dd4e7a23f68ebfe14d"
            }]
        }]"#.to_owned()
    }

    #[test]
    fn repository_owner_name_and_numeric_id_are_verified_before_releases() {
        let transport = FakeTransport::new(vec![
            ok(&repo_identity("wrong-owner", "rainmeter", 3_887_375)),
        ]);
        let registry = IntegrationRegistry::load_embedded().unwrap();
        let mut resolver = ReleaseResolver::new(transport.clone(), registry);
        let result = resolver.resolve("rainmeter", PackageArchitecture::X64, true);
        assert_eq!(
            result.error,
            Some(IntegrationError::RepositoryIdentityMismatch)
        );
        assert_eq!(transport.count(), 1, "release endpoint must not be queried");
    }

    #[test]
    fn verified_rainmeter_resolution_uses_exact_asset_and_github_digest() {
        let transport = FakeTransport::new(vec![
            ok(&repo_identity("rainmeter", "rainmeter", 3_887_375)),
            ok(&rainmeter_releases()),
        ]);
        let registry = IntegrationRegistry::load_embedded().unwrap();
        let mut resolver = ReleaseResolver::new(transport.clone(), registry);
        let result = resolver.resolve("rainmeter", PackageArchitecture::X64, true);
        assert_eq!(result.status, ReleaseResolutionStatus::Fresh);
        assert_eq!(result.release.as_ref().unwrap().tag, "v4.5.28.3936");
        assert_eq!(
            result.candidate.as_ref().unwrap().asset.name,
            "Rainmeter-4.5.28.exe"
        );
        assert_eq!(result.candidate.as_ref().unwrap().format, super::super::model::PackageFormat::Exe);
        assert_eq!(transport.count(), 2);
    }

    #[test]
    fn hold_entries_never_access_the_http_resolver() {
        let transport = FakeTransport::new(Vec::new());
        let registry = IntegrationRegistry::load_embedded().unwrap();
        let mut resolver = ReleaseResolver::new(transport.clone(), registry);
        let result = resolver.resolve("windhawk", PackageArchitecture::X64, true);
        assert_eq!(result.status, ReleaseResolutionStatus::HoldForReview);
        assert_eq!(transport.count(), 0);
    }

    #[test]
    fn user_program_ids_are_not_known_to_the_registry() {
        let transport = FakeTransport::new(Vec::new());
        let registry = IntegrationRegistry::load_embedded().unwrap();
        let mut resolver = ReleaseResolver::new(transport.clone(), registry);
        let result = resolver.resolve("user-added-program", PackageArchitecture::X64, true);
        assert_eq!(result.error, Some(IntegrationError::UnknownIntegration));
        assert_eq!(transport.count(), 0);
    }

    #[test]
    fn release_304_reuses_validated_metadata_without_parsing_an_empty_body() {
        let transport = FakeTransport::new(vec![
            ok(&repo_identity("rainmeter", "rainmeter", 3_887_375)),
            ok(&rainmeter_releases()),
            ok(&repo_identity("rainmeter", "rainmeter", 3_887_375)),
            Ok(HttpResponse { status: 304, body: Vec::new(), validators: HttpValidators::default() }),
        ]);
        let registry = IntegrationRegistry::load_embedded().unwrap();
        let mut resolver = ReleaseResolver::new(transport.clone(), registry);
        let first = resolver.resolve("rainmeter", PackageArchitecture::X64, true);
        let second = resolver.resolve("rainmeter", PackageArchitecture::X64, true);
        assert_eq!(first.status, ReleaseResolutionStatus::Fresh);
        assert_eq!(second.status, ReleaseResolutionStatus::Fresh);
        assert_eq!(second.release.as_ref().unwrap().tag, "v4.5.28.3936");
        let validators = transport.validators_seen();
        assert_eq!(validators[3].etag.as_deref(), Some("\"fixture-etag\""));
        assert_eq!(
            validators[3].last_modified.as_deref(),
            Some("Wed, 02 Dec 2026 12:00:00 GMT")
        );
    }

    #[test]
    fn rate_limit_failure_preserves_last_result_as_stale_without_candidate() {
        let transport = FakeTransport::new(vec![
            ok(&repo_identity("rainmeter", "rainmeter", 3_887_375)),
            ok(&rainmeter_releases()),
            Err(IntegrationError::RateLimited),
        ]);
        let registry = IntegrationRegistry::load_embedded().unwrap();
        let mut resolver = ReleaseResolver::new(transport, registry);
        let first = resolver.resolve("rainmeter", PackageArchitecture::X64, true);
        let stale = resolver.resolve("rainmeter", PackageArchitecture::X64, true);
        assert_eq!(first.status, ReleaseResolutionStatus::Fresh);
        assert_eq!(stale.status, ReleaseResolutionStatus::Stale);
        assert!(stale.release.is_some());
        assert!(stale.candidate.is_none());
    }
    #[test]
    fn offline_network_error_is_unavailable_without_package_candidate() {
        let transport = FakeTransport::new(vec![
            Err(IntegrationError::NetworkUnavailable),
        ]);
        let registry = IntegrationRegistry::load_embedded().unwrap();
        let mut resolver = ReleaseResolver::new(transport, registry);
        let result = resolver.resolve("rainmeter", PackageArchitecture::X64, true);

        assert_eq!(result.status, ReleaseResolutionStatus::Unavailable);
        assert_eq!(result.error, Some(IntegrationError::NetworkUnavailable));
        assert!(result.release.is_none());
        assert!(result.candidate.is_none());
    }


}
