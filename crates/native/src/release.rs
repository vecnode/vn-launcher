//! Reading the GitHub releases API into the launcher's model.
//!
//! The JSON is `vn_net::github`'s: one parser for the suite, with its own permissive
//! wire structs. This module is the launcher's **mapping and caps** — the tag it can
//! order, the title and notes it is willing to lay out, and the assets it will score.
//! It lives in the native crate rather than `vnl-core` because the shared parser is in
//! `vn-net`, and a pure crate must not depend on the network half.

use vnl_core::asset::Asset;
use vnl_core::release::{
    MAX_ASSET_NAME_CHARS, MAX_ASSETS, MAX_NOTES_CHARS, MAX_RELEASES, MAX_TAG_CHARS, MAX_TITLE_CHARS,
    MAX_URL_CHARS, Release,
};
use vnl_core::version::Tag;

use crate::error::{Error, Result};

/// Parse the body of `GET /repos/{owner}/{repo}/releases`.
///
/// # Errors
///
/// The body is not a JSON list of releases, or it is the API's `{"message": …}` error
/// shape.
pub fn parse(json: &str) -> Result<Vec<Release>> {
    let releases = vn_net::github::parse_releases(json)
        .map_err(|message| Error::Core(vnl_core::Error::ReleasePayload(message)))?;
    Ok(releases
        .into_iter()
        .take(MAX_RELEASES)
        .filter_map(convert)
        .collect())
}

/// Turn one shared release into the launcher's, or drop it when it cannot be named.
fn convert(raw: vn_net::github::Release) -> Option<Release> {
    if raw.tag.chars().count() > MAX_TAG_CHARS {
        return None;
    }
    Some(Release {
        tag: Tag::parse(&raw.tag),
        name: raw
            .name
            .filter(|name| !name.trim().is_empty())
            .map(|name| truncate(name, MAX_TITLE_CHARS)),
        notes: raw
            .notes
            .map(|body| truncate(body, MAX_NOTES_CHARS))
            .filter(|body| !body.trim().is_empty()),
        draft: raw.draft,
        prerelease: raw.prerelease,
        published_at: raw
            .published_at
            .filter(|value| value.chars().count() <= MAX_URL_CHARS),
        html_url: raw
            .html_url
            .filter(|url| url.chars().count() <= MAX_URL_CHARS)
            .unwrap_or_default(),
        assets: raw
            .assets
            .into_iter()
            .filter(|asset| !asset.name.is_empty() && asset.name.chars().count() <= MAX_ASSET_NAME_CHARS)
            .take(MAX_ASSETS)
            .map(|asset| Asset {
                name: asset.name,
                size: asset.size,
                download_url: asset.download_url,
                // GitHub's own `digest` is not in the shared asset yet; the launcher's
                // checksum file remains the source of truth for verification.
                digest: None,
            })
            .collect(),
    })
}

/// Cut a string to `max` characters without splitting one.
fn truncate(text: String, max: usize) -> String {
    if text.chars().count() <= max {
        return text;
    }
    let mut out: String = text.chars().take(max).collect();
    out.push('…');
    out
}

#[cfg(test)]
mod tests {
    #![allow(clippy::unwrap_used, clippy::expect_used, clippy::panic)]

    use super::*;

    const SAMPLE: &str = r#"[{
        "tag_name": "v0.2.0",
        "name": "0.2.0",
        "body": "A release body.",
        "draft": false,
        "prerelease": false,
        "published_at": "2026-01-02T03:04:05Z",
        "html_url": "https://github.com/vecnode/vn-launcher/releases/tag/v0.2.0",
        "assets": [{"name":"app-0.2.0-windows-x86_64.zip","size":11,"browser_download_url":"https://example.invalid/a.zip"}]
    }]"#;

    #[test]
    fn the_body_is_kept_as_notes() {
        let releases = parse(SAMPLE).unwrap();
        assert_eq!(releases[0].notes.as_deref(), Some("A release body."));
        assert_eq!(releases[0].version(), "0.2.0");
        assert_eq!(releases[0].assets[0].name, "app-0.2.0-windows-x86_64.zip");
    }

    #[test]
    fn an_api_error_is_a_readable_refusal() {
        assert!(parse(r#"{"message":"Not Found"}"#).is_err());
    }

    #[test]
    fn an_absurd_tag_drops_its_release_rather_than_freezing_the_interface() {
        let tag = format!("v{}", "9".repeat(MAX_TAG_CHARS * 4));
        let json = format!(r#"[{{"tag_name":"{tag}"}}]"#);
        assert!(parse(&json).unwrap().is_empty());
    }

    #[test]
    fn the_number_of_assets_is_capped() {
        let assets: Vec<String> = (0..MAX_ASSETS + 20)
            .map(|index| {
                format!(
                    r#"{{"name":"app-{index}-windows-x86_64.zip","size":1,"browser_download_url":"https://example.invalid/{index}.zip"}}"#
                )
            })
            .collect();
        let json = format!(r#"[{{"tag_name":"v1.0.0","assets":[{}]}}]"#, assets.join(","));
        let releases = parse(&json).unwrap();
        assert_eq!(releases[0].assets.len(), MAX_ASSETS);
    }

    #[test]
    fn long_notes_are_cut_on_a_character_boundary() {
        let body = "é".repeat(MAX_NOTES_CHARS + 50);
        let json = format!(r#"[{{"tag_name":"v1.0.0","body":"{body}"}}]"#);
        let releases = parse(&json).unwrap();
        let notes = releases[0].notes.as_deref().expect("notes");
        assert!(notes.chars().count() <= MAX_NOTES_CHARS);
        assert!(notes.ends_with('…'));
    }
}
