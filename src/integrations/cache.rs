use std::{
    collections::HashMap,
    time::{Duration, SystemTime},
};

use super::{
    github::HttpValidators,
    model::{PackageArchitecture, ReleaseChannel, ReleaseResolution},
};

pub const MAX_CACHE_ENTRIES: usize = 16;
pub const CACHE_TTL: Duration = Duration::from_secs(6 * 60 * 60);

#[derive(Clone, Debug, Eq, Hash, PartialEq)]
pub struct CacheKey {
    pub catalog_id: String,
    pub repository_id: u64,
    pub architecture: PackageArchitecture,
    pub channel: ReleaseChannel,
}

#[derive(Clone, Debug)]
pub struct CachedRelease {
    pub resolution: ReleaseResolution,
    pub release_validators: HttpValidators,
    pub feed_validators: HttpValidators,
    pub stored_at: SystemTime,
    pub(crate) last_used: u64,
}

#[derive(Default)]
pub struct ReleaseCache {
    entries: HashMap<CacheKey, CachedRelease>,
    tick: u64,
}

impl ReleaseCache {
    pub fn get(&mut self, key: &CacheKey) -> Option<CachedRelease> {
        self.tick = self.tick.wrapping_add(1);
        let entry = self.entries.get_mut(key)?;
        entry.last_used = self.tick;
        Some(entry.clone())
    }

    pub fn insert(&mut self, key: CacheKey, mut entry: CachedRelease) {
        self.tick = self.tick.wrapping_add(1);
        entry.last_used = self.tick;
        if !self.entries.contains_key(&key) && self.entries.len() >= MAX_CACHE_ENTRIES {
            if let Some(oldest_key) = self
                .entries
                .iter()
                .min_by_key(|(_, value)| value.last_used)
                .map(|(key, _)| key.clone())
            {
                self.entries.remove(&oldest_key);
            }
        }
        self.entries.insert(key, entry);
    }

    pub fn is_fresh(entry: &CachedRelease, now: SystemTime) -> bool {
        now.duration_since(entry.stored_at)
            .is_ok_and(|age| age < CACHE_TTL)
    }

    pub fn len(&self) -> usize {
        self.entries.len()
    }

    pub fn is_empty(&self) -> bool {
        self.entries.is_empty()
    }

    #[cfg(test)]
    pub fn keys(&self) -> impl Iterator<Item = &CacheKey> {
        self.entries.keys()
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::integrations::model::{ReleaseResolution, ReleaseResolutionStatus};

    fn key(id: &str, architecture: PackageArchitecture) -> CacheKey {
        CacheKey {
            catalog_id: id.to_owned(),
            repository_id: 1,
            architecture,
            channel: ReleaseChannel::Stable,
        }
    }

    fn entry(id: &str) -> CachedRelease {
        CachedRelease {
            resolution: ReleaseResolution {
                catalog_id: id.into(),
                status: ReleaseResolutionStatus::Fresh,
                architecture: Some(PackageArchitecture::X64),
                release: None,
                candidate: None,
                appinstaller: None,
                last_checked_at: Some(1),
                error: None,
            },
            release_validators: HttpValidators::default(),
            feed_validators: HttpValidators::default(),
            stored_at: SystemTime::now(),
            last_used: 0,
        }
    }

    #[test]
    fn cache_keys_include_architecture_and_release_channel() {
        let mut cache = ReleaseCache::default();
        cache.insert(key("rainmeter", PackageArchitecture::X64), entry("rainmeter"));
        assert!(cache.get(&key("rainmeter", PackageArchitecture::X64)).is_some());
        assert!(cache.get(&key("rainmeter", PackageArchitecture::X86)).is_none());
    }

    #[test]
    fn cache_ttl_is_six_hours_and_expired_entries_are_not_fresh() {
        let cached = entry("rainmeter");
        assert!(ReleaseCache::is_fresh(&cached, SystemTime::now()));
        let expired = CachedRelease {
            stored_at: SystemTime::now() - CACHE_TTL - Duration::from_secs(1),
            ..cached
        };
        assert!(!ReleaseCache::is_fresh(&expired, SystemTime::now()));
    }

    #[test]
    fn cache_capacity_is_bounded_to_sixteen_entries() {
        let mut cache = ReleaseCache::default();
        for index in 0..(MAX_CACHE_ENTRIES + 3) {
            let id = format!("integration-{index}");
            cache.insert(key(&id, PackageArchitecture::X64), entry(&id));
        }
        assert_eq!(cache.len(), MAX_CACHE_ENTRIES);
        assert_eq!(cache.keys().count(), MAX_CACHE_ENTRIES);
    }
}
