//! Where the launcher keeps its files.
//!
//! The policy is `vn_platform::Paths::for_app`: the per-user folders, the writability
//! probe and the fallback note are the suite's. What stays here is what a *launcher*
//! derives from them — the user catalog, the feed cache and the install root — and the
//! one-time migration from the layout the browser-era launcher used.
//!
//! The migration is deliberately small: copy `apps.toml` once if the new location does
//! not have one and the old one does. Installed apps are not moved; the install root is
//! derived from the data folder and the pull request says so.

use std::path::{Path, PathBuf};

use crate::error::{Error, Result, io_context};

/// The directory name used under every platform's own location.
const APP_DIR: &str = "vn-launcher";

/// The user's catalog, merged over the built-in one.
pub const USER_CATALOG_FILE: &str = "apps.toml";

/// The cached release feeds.
const FEED_CACHE_FILE: &str = "feeds.json";

/// The launcher's own directories, derived from the suite's path policy.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Paths {
    inner: vn_platform::paths::Paths,
}

impl Paths {
    /// Where this user's launcher files belong.
    ///
    /// # Errors
    /// Returns [`Error::NoConfigDir`] when the operating system reports no home or
    /// application-data directory, which happens only in unusual service contexts.
    pub fn discover() -> Result<Self> {
        let inner =
            vn_platform::paths::Paths::for_app(APP_DIR, "VN_LAUNCHER").map_err(|_| Error::NoConfigDir)?;
        let paths = Self { inner };
        paths.migrate_catalog();
        Ok(paths)
    }

    /// Build a layout under an explicit root, for tests.
    #[must_use]
    pub fn under(root: impl Into<PathBuf>) -> Self {
        Self {
            inner: vn_platform::paths::Paths::under(APP_DIR, root),
        }
    }

    /// The configuration directory.
    #[must_use]
    pub fn config_dir(&self) -> &Path {
        &self.inner.config_dir
    }

    /// The cache directory.
    #[must_use]
    pub fn cache_dir(&self) -> &Path {
        &self.inner.cache_dir
    }

    /// The data directory, which is where installed apps live.
    #[must_use]
    pub fn data_dir(&self) -> &Path {
        &self.inner.data_dir
    }

    /// The log directory the suite's logger writes to.
    #[must_use]
    pub fn log_dir(&self) -> &Path {
        &self.inner.log_dir
    }

    /// The user's catalog file.
    #[must_use]
    pub fn user_catalog(&self) -> PathBuf {
        self.config_dir().join(USER_CATALOG_FILE)
    }

    /// The cached release feeds.
    #[must_use]
    pub fn feed_cache(&self) -> PathBuf {
        self.cache_dir().join(FEED_CACHE_FILE)
    }

    /// Where apps are installed.
    #[must_use]
    pub fn install_root(&self) -> PathBuf {
        self.data_dir().join("apps")
    }

    /// Where an individual app is installed.
    #[must_use]
    pub fn app_dir(&self, id: &str) -> PathBuf {
        self.install_root().join(id)
    }

    /// Create the directories the launcher writes to.
    ///
    /// # Errors
    /// Returns [`Error::Io`] if a directory cannot be created.
    pub fn ensure_dirs(&self) -> Result<()> {
        self.inner
            .ensure()
            .map_err(|error| io_context("could not create the launcher folders", error))
    }

    /// Copy the old catalog once, if the new layout does not have one yet.
    fn migrate_catalog(&self) {
        let Some(old) = dirs::config_dir().map(|dir| dir.join(APP_DIR).join(USER_CATALOG_FILE)) else {
            return;
        };
        let new = self.user_catalog();
        if new.exists() || !old.exists() {
            return;
        }
        if let Some(parent) = new.parent()
            && std::fs::create_dir_all(parent).is_err()
        {
            return;
        }
        if std::fs::copy(&old, &new).is_ok() {
            log::info!(
                "migrated the user catalog from {} to {}",
                old.display(),
                new.display()
            );
        }
    }
}

#[cfg(test)]
mod tests {
    #![allow(clippy::unwrap_used, clippy::expect_used, clippy::panic)]

    use super::*;

    #[test]
    fn every_folder_is_below_the_root() {
        let paths = Paths::under("/tmp/example");
        assert!(paths.config_dir().starts_with("/tmp/example"));
        assert!(paths.cache_dir().starts_with("/tmp/example"));
        assert!(paths.data_dir().starts_with("/tmp/example"));
        assert_eq!(paths.user_catalog(), paths.config_dir().join("apps.toml"));
        assert!(paths.install_root().starts_with(paths.data_dir()));
        assert!(paths.app_dir("vncli").ends_with("apps/vncli"));
    }

    #[test]
    fn the_real_layout_names_the_launcher() {
        let paths = Paths::discover().unwrap();
        assert!(paths.config_dir().ends_with("vn-launcher"));
        assert!(paths.cache_dir().to_string_lossy().contains("vn-launcher"));
        assert!(paths.data_dir().ends_with("vn-launcher"));
    }

    #[test]
    fn ensuring_twice_is_not_an_error() {
        let temp = tempfile::tempdir().unwrap();
        let paths = Paths::under(temp.path());
        paths.ensure_dirs().unwrap();
        paths.ensure_dirs().unwrap();
        assert!(paths.cache_dir().is_dir());
    }
}
