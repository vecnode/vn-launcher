//! The launcher's HTTP policy: one bounded client, and GitHub's error sentence.
//!
//! The transport is `vn_net::http`: the platform certificate verifier, the timeouts and
//! the byte cap are shared with the rest of the suite. What stays here is the
//! launcher's budget (4 MiB — a release feed is a public document, not a download) and
//! [`api_message`], because "rate limit exceeded" is a sentence GitHub puts in a JSON
//! body and a person should read instead of a status code.

use vn_net::http::HttpError;

/// The most one release feed may weigh.
pub const MAX_FEED_BYTES: u64 = 4 * 1024 * 1024;

/// The most one probe of a repository may weigh.
pub const MAX_PROBE_BYTES: u64 = 1024 * 1024;

/// A client with the launcher's user agent and feed budget.
#[derive(Debug, Clone)]
pub struct Client {
    inner: vn_net::http::Client,
}

impl Client {
    /// A client that names the launcher and refuses a body over [`MAX_FEED_BYTES`].
    #[must_use]
    pub fn new() -> Self {
        Self {
            inner: vn_net::http::Client::new(concat!("vn-launcher/", env!("CARGO_PKG_VERSION")))
                .with_max_bytes(MAX_FEED_BYTES),
        }
    }

    /// Fetch a URL as JSON, returning the status and the body.
    ///
    /// `limit` is kept in the signature for the two call sites that used to choose
    /// between the feed and probe budgets. The shared client enforces the larger of the
    /// two on every call; a probe is still bounded, and one client is simpler than two.
    ///
    /// # Errors
    ///
    /// The request could not be made, or the body exceeded the budget.
    pub fn get_json(&self, url: &str, _limit: u64) -> Result<(u16, String), HttpError> {
        self.inner.get_json(url).map(|reply| (reply.status, reply.body))
    }
}

impl Default for Client {
    fn default() -> Self {
        Self::new()
    }
}

/// The `message` field of a GitHub API error body, if it has a useful one.
#[must_use]
pub fn api_message(body: &str) -> Option<String> {
    let value: serde_json::Value = serde_json::from_str(body).ok()?;
    let message = value.get("message")?.as_str()?.trim();
    (!message.is_empty()).then(|| message.to_owned())
}

#[cfg(test)]
mod tests {
    #![allow(clippy::unwrap_used, clippy::expect_used, clippy::panic)]

    use super::*;

    #[test]
    fn an_api_error_is_read_as_a_sentence() {
        assert_eq!(
            api_message(r#"{"message":"API rate limit exceeded for 1.2.3.4."}"#).as_deref(),
            Some("API rate limit exceeded for 1.2.3.4.")
        );
    }

    #[test]
    fn a_body_without_a_message_is_not_invented() {
        assert!(api_message("").is_none());
        assert!(api_message("[]").is_none());
        assert!(api_message(r#"{"message":"   "}"#).is_none());
        assert!(api_message("not json").is_none());
    }
}
