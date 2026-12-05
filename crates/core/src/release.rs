//! Reading the GitHub releases API into the launcher's own model.
//!
//! The payload is treated as hostile. Every field is optional, every cap is
//! enforced, and a response that is an error object (`{"message": "Not Found"}`)
//! becomes a readable reason rather than a confusing parse failure.

use crate::asset::Asset;
use crate::version::Tag;

/// How many releases are kept from one response. The launcher only ever shows the
/// newest few; the rest is weight.
pub const MAX_RELEASES: usize = 30;

/// How much of a release's notes are kept, in characters.
pub const MAX_NOTES_CHARS: usize = 4_000;

/// The longest a tag may be before its release is treated as unusable.
///
/// The response body is read through a 4 MB cap, which bounds the *document* but not
/// any single string inside it: one field could be the whole 4 MB. A tag is compared,
/// stored in the cache and laid out on screen, so an unbounded one is a way to make
/// the interface stop responding. A tag that long is not a tag, so the release is
/// dropped rather than truncated — a truncated version would be a lie about a version.
pub const MAX_TAG_CHARS: usize = 128;

/// The longest an attached file's name may be. A name that long identifies nothing, so
/// the asset is dropped.
pub const MAX_ASSET_NAME_CHARS: usize = 256;

/// How many attached files are kept from one release. A release may carry hundreds;
/// the launcher shows one and counts the rest.
pub const MAX_ASSETS: usize = 128;

/// The longest a URL may be. A URL that long is dropped to empty rather than shown,
/// because every use of it is either a link or a display.
pub const MAX_URL_CHARS: usize = 512;

/// The longest a release title may be. Display only, so it is truncated.
pub const MAX_TITLE_CHARS: usize = 200;

/// One release, as the launcher understands it.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Release {
    /// The tag, e.g. `v0.1.0`.
    pub tag: Tag,
    /// The release's title, when it has one distinct from the tag.
    pub name: Option<String>,
    /// The release notes, truncated to [`MAX_NOTES_CHARS`].
    pub notes: Option<String>,
    /// Whether this is an unpublished draft.
    pub draft: bool,
    /// Whether GitHub marks this a pre-release.
    pub prerelease: bool,
    /// When it was published, as GitHub's ISO-8601 string.
    pub published_at: Option<String>,
    /// The human-readable release page.
    pub html_url: String,
    /// The files attached to it.
    pub assets: Vec<Asset>,
}

impl Release {
    /// The version to show a person.
    #[must_use]
    pub fn version(&self) -> String {
        self.tag.label()
    }

    /// Whether this release could be offered for installation at all.
    #[must_use]
    pub fn is_offerable(&self, allow_prerelease: bool) -> bool {
        !self.draft && (allow_prerelease || !self.prerelease)
    }
}

/// The newest release that should be offered, or `None` when there is none.
///
/// GitHub returns releases newest-first by creation date, but a repository can
/// publish a patch after a minor. The highest semantic version therefore wins when
/// versions are parseable, and GitHub's own order is the fallback when they are not.
#[must_use]
pub fn select_latest(releases: &[Release], allow_prerelease: bool) -> Option<&Release> {
    let usable: Vec<&Release> = releases
        .iter()
        .filter(|release| release.is_offerable(allow_prerelease))
        .collect();

    let mut best: Option<&Release> = None;
    for release in &usable {
        if !release.tag.is_version() {
            continue;
        }
        let is_better = match best {
            None => true,
            Some(current) => crate::version::is_newer(&release.tag, &current.tag) == Some(true),
        };
        if is_better {
            best = Some(release);
        }
    }

    best.or_else(|| usable.first().copied())
}

/// The notes, trimmed for display.
#[must_use]
pub fn notes_excerpt(release: &Release) -> Option<&str> {
    release
        .notes
        .as_deref()
        .map(str::trim)
        .filter(|text| !text.is_empty())
}

#[cfg(test)]
mod tests {
    #![allow(clippy::unwrap_used, clippy::expect_used, clippy::panic)]

    use super::*;

    fn release(tag: &str, prerelease: bool, draft: bool) -> Release {
        Release {
            tag: Tag::parse(tag),
            name: None,
            notes: None,
            draft,
            prerelease,
            published_at: None,
            html_url: String::new(),
            assets: Vec::new(),
        }
    }

    #[test]
    fn drafts_are_never_offered_but_prereleases_can_be() {
        let draft = release("v0.3.0", false, true);
        let stable = release("v0.2.0", false, false);
        let beta = release("v0.4.0-beta.1", true, false);
        let releases = vec![draft, stable, beta];
        assert_eq!(
            select_latest(&releases, false).map(Release::version).as_deref(),
            Some("0.2.0")
        );
        assert_eq!(
            select_latest(&releases, true).map(Release::version).as_deref(),
            Some("0.4.0-beta.1")
        );
    }

    #[test]
    fn the_highest_version_wins_over_githubs_order() {
        let releases = vec![release("v0.1.5", false, false), release("v0.2.0", false, false)];
        assert_eq!(
            select_latest(&releases, false).map(Release::version).as_deref(),
            Some("0.2.0")
        );
    }

    #[test]
    fn notes_are_trimmed_for_display() {
        let mut entry = release("v1.0.0", false, false);
        entry.notes = Some("  what changed  ".to_owned());
        assert_eq!(notes_excerpt(&entry), Some("what changed"));
        entry.notes = Some("   ".to_owned());
        assert_eq!(notes_excerpt(&entry), None);
    }
}
