//! The repository on its platform: the Git remote's host and path, and text quoted for the URLs of
//! the platform's API.

use std::sync::LazyLock;

use crate::py::lower;
use crate::py::num::strip;
use crate::py::re::Regex;

static REMOTE_SSH: LazyLock<Regex> =
    LazyLock::new(|| Regex::fixed(r"^(?:ssh://)?git@([^:/]+)[:/](.+?)(?:\.git)?/?$", ""));
static REMOTE_HTTP: LazyLock<Regex> =
    LazyLock::new(|| Regex::fixed(r"^https?://(?:[^@/]+@)?([^/]+)/(.+?)(?:\.git)?/?$", ""));

/// `parse_remote(url)`: (host, path) of a Git remote URL (https or ssh).
pub fn parse_remote(url: &str) -> Option<(String, String)> {
    let chars: Vec<char> = strip(url).chars().collect();
    let m = REMOTE_SSH
        .match_start(&chars)
        .or_else(|| REMOTE_HTTP.match_start(&chars))?;
    let host = lower(&m.group(&chars, 1).unwrap_or_default());
    let path = m.group(&chars, 2).unwrap_or_default();
    let host = if host.matches(':').count() == 1 && !host.starts_with('[') {
        host.split(':').next().unwrap_or_default().to_string()
    } else {
        host
    };
    Some((host, path))
}

/// `urllib.parse.quote(text, safe=safe)`.
pub fn quote(text: &str, safe: &str) -> String {
    let mut out = String::new();
    for c in text.chars() {
        if c.is_ascii_alphanumeric() || "_.-~".contains(c) || (c.is_ascii() && safe.contains(c)) {
            out.push(c);
        } else {
            let mut buf = [0u8; 4];
            for b in c.encode_utf8(&mut buf).bytes() {
                out.push_str(&format!("%{b:02X}"));
            }
        }
    }
    out
}
