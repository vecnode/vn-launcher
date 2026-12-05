//! The release-feed cache.
//!
//! A release feed is a public document that changes slowly: fetching it once per card
//! per check is rude to GitHub and slower than reading a file. The cache is a
//! convenience, never a source of truth — a missing, unreadable or corrupt file simply
//! means "nothing cached", never an error the person must see.
//!
//! The storage, the TTL rule and the atomic write are `vn_net::cache::ResponseCache`.
//! What stays here is the launcher's policy: which file, how long, and the key (the
//! feed URL). The old implementation carried its own schema version, `Instant`-based
//! freshness and JSON layer; all three duplicated the shared cache.

use std::path::Path;
use std::time::Duration;

use vn_net::cache::ResponseCache;

/// How long a cached feed is trusted.
pub const DEFAULT_TTL: Duration = Duration::from_secs(30 * 60);

/// The launcher's view of the shared response cache.
#[derive(Debug)]
pub struct FeedCache {
    inner: ResponseCache,
}

impl FeedCache {
    /// Open a cache at `path`, keeping entries for `ttl`.
    ///
    /// A file that cannot be read is treated as an empty cache.
    #[must_use]
    pub fn load(path: impl AsRef<Path>, ttl: Duration) -> Self {
        Self {
            inner: ResponseCache::load(path, ttl.as_secs() as i64),
        }
    }

    /// A cached body, if one is present and still fresh.
    #[must_use]
    pub fn get(&self, key: &str) -> Option<&str> {
        self.inner.get(key, vn_platform::store::now_unix())
    }

    /// Remember a body under `key`.
    pub fn put(&mut self, key: &str, body: &str) {
        self.inner.put(key, body, vn_platform::store::now_unix());
    }

    /// How many entries the cache holds.
    #[must_use]
    pub fn len(&self) -> usize {
        self.inner.len()
    }

    /// Whether the cache holds nothing.
    #[must_use]
    pub fn is_empty(&self) -> bool {
        self.inner.is_empty()
    }

    /// Forget every entry.
    pub fn clear(&mut self) {
        self.inner.clear();
    }

    /// Write the cache back.
    ///
    /// # Errors
    ///
    /// The file cannot be replaced.
    pub fn save(&mut self) -> Result<(), vn_platform::store::StoreError> {
        self.inner.save()
    }

    /// The file this cache lives in.
    #[must_use]
    pub fn path(&self) -> &Path {
        self.inner.path()
    }
}
