//! The endpoint guard: the AI layer only ever talks to this computer.
//!
//! An address is accepted only when it is `http` or `https` to exactly
//! `127.0.0.1`, `[::1]` or `localhost`, with an optional port and path and
//! nothing else: no user info (`http://127.0.0.1@evil.com`), no other host
//! spelling (`127.1`, `2130706433`, `127.0.0.1.evil.com`), no percent
//! escapes, backslashes, spaces, control characters, query or fragment.
//! Requests are then built from the parsed parts, never from the typed
//! text, so curl sees exactly what was checked.

use std::fmt;

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Scheme {
    Http,
    Https,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum LoopbackHost {
    /// `127.0.0.1`
    V4,
    /// `[::1]`
    V6,
    /// `localhost` (curl is told to resolve it to 127.0.0.1).
    Localhost,
}

impl LoopbackHost {
    fn as_str(self) -> &'static str {
        match self {
            Self::V4 => "127.0.0.1",
            Self::V6 => "[::1]",
            Self::Localhost => "localhost",
        }
    }
}

/// A checked local address.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct LocalEndpoint {
    pub scheme: Scheme,
    pub host: LoopbackHost,
    pub port: u16,
    /// Base path without a trailing slash ("" or "/v1").
    pub base_path: String,
}

impl LocalEndpoint {
    /// Full URL for an API route (`/api/tags`), from the checked parts.
    pub fn url(&self, route: &str) -> String {
        let scheme = match self.scheme {
            Scheme::Http => "http",
            Scheme::Https => "https",
        };
        let route = if route.starts_with('/') {
            route.to_owned()
        } else {
            format!("/{route}")
        };
        format!(
            "{scheme}://{}:{}{}{route}",
            self.host.as_str(),
            self.port,
            self.base_path
        )
    }

    /// `host:port` as typed for display.
    pub fn display(&self) -> String {
        self.url("").trim_end_matches('/').to_owned()
    }
}

impl fmt::Display for LocalEndpoint {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str(&self.display())
    }
}

/// Why an address was refused.
pub fn parse(text: &str) -> Result<LocalEndpoint, String> {
    let text = text.trim();
    if text.is_empty() {
        return Err("no address".into());
    }
    if let Some(c) = text
        .chars()
        .find(|c| c.is_control() || c.is_whitespace() || matches!(c, '\\' | '%'))
    {
        return Err(format!("the address contains {c:?}"));
    }
    if !text.is_ascii() {
        return Err("the address must be plain ASCII".into());
    }
    let (scheme, rest) = match text.split_once("://") {
        Some((s, rest)) if s.eq_ignore_ascii_case("http") => (Scheme::Http, rest),
        Some((s, rest)) if s.eq_ignore_ascii_case("https") => (Scheme::Https, rest),
        Some((s, _)) => return Err(format!("only http or https, not {s}:")),
        None => return Err("the address must start with http://".into()),
    };
    if rest.contains(['?', '#']) {
        return Err("no query or fragment allowed".into());
    }
    let (authority, path) = match rest.find('/') {
        Some(i) => (&rest[..i], &rest[i..]),
        None => (rest, ""),
    };
    if authority.contains('@') {
        return Err("user info (`…@host`) is not allowed".into());
    }
    let (host, port) = split_host_port(authority)?;
    let host = match host.to_ascii_lowercase().as_str() {
        "127.0.0.1" => LoopbackHost::V4,
        "[::1]" => LoopbackHost::V6,
        "localhost" | "localhost." => LoopbackHost::Localhost,
        "" => return Err("no host".into()),
        other => {
            return Err(format!(
                "{other} is not this computer (use 127.0.0.1, [::1] or localhost)"
            ));
        }
    };
    let port = match port {
        None => match scheme {
            Scheme::Http => 80,
            Scheme::Https => 443,
        },
        Some(p) => {
            if p.is_empty() || p.len() > 5 || !p.bytes().all(|b| b.is_ascii_digit()) {
                return Err(format!("bad port {p:?}"));
            }
            match p.parse::<u16>() {
                Ok(n) if n > 0 => n,
                _ => return Err(format!("bad port {p:?}")),
            }
        }
    };
    if path.contains("/..") || path.contains("//") {
        return Err("bad path".into());
    }
    if !path
        .bytes()
        .all(|b| b.is_ascii_alphanumeric() || matches!(b, b'/' | b'-' | b'_' | b'.' | b'~'))
    {
        return Err("bad path".into());
    }
    Ok(LocalEndpoint {
        scheme,
        host,
        port,
        base_path: path.trim_end_matches('/').to_owned(),
    })
}

fn split_host_port(authority: &str) -> Result<(&str, Option<&str>), String> {
    if authority.starts_with('[') {
        let end = authority
            .find(']')
            .ok_or_else(|| "unclosed [ in the address".to_string())?;
        let host = &authority[..=end];
        let after = &authority[end + 1..];
        return match after.strip_prefix(':') {
            Some(p) => Ok((host, Some(p))),
            None if after.is_empty() => Ok((host, None)),
            None => Err("bad address after ]".into()),
        };
    }
    match authority.split_once(':') {
        Some((h, p)) => Ok((h, Some(p))),
        None => Ok((authority, None)),
    }
}

/// Whether a full URL (as handed to curl) is local; used again right
/// before a process is started.
pub fn is_local_url(url: &str) -> bool {
    parse(url).is_ok()
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn local_addresses_are_accepted() {
        for (text, url) in [
            ("http://127.0.0.1:11434", "http://127.0.0.1:11434/api/tags"),
            ("HTTP://LOCALHOST:8080/", "http://localhost:8080/api/tags"),
            ("http://[::1]:11434", "http://[::1]:11434/api/tags"),
            ("https://localhost", "https://localhost:443/api/tags"),
            ("http://127.0.0.1", "http://127.0.0.1:80/api/tags"),
            (
                "  http://127.0.0.1:1234/base/ ",
                "http://127.0.0.1:1234/base/api/tags",
            ),
            ("http://localhost.:11434", "http://localhost:11434/api/tags"),
        ] {
            let e = parse(text).unwrap_or_else(|e| panic!("{text}: {e}"));
            assert_eq!(e.url("/api/tags"), url, "{text}");
            assert!(is_local_url(&e.url("/api/tags")));
        }
    }

    #[test]
    fn other_hosts_and_tricks_are_refused() {
        for text in [
            "",
            "127.0.0.1:11434",
            "http:/127.0.0.1",
            "http:127.0.0.1",
            "file:///etc/passwd",
            "ftp://127.0.0.1",
            "gopher://127.0.0.1:11434",
            "http://example.com",
            "https://api.openai.com/v1",
            "http://127.0.0.1@evil.com",
            "http://127.0.0.1:11434@evil.com",
            "http://user:pw@127.0.0.1:11434",
            "http://evil.com#@127.0.0.1",
            "http://evil.com?@127.0.0.1",
            "http://127.0.0.1\\@evil.com",
            "http://127.0.0.1.evil.com",
            "http://localhost.evil.com",
            "http://evil.com/127.0.0.1",
            "http://127.1",
            "http://0x7f000001",
            "http://2130706433",
            "http://0177.0.0.1",
            "http://127.0.0.2",
            "http://0.0.0.0:11434",
            "http://[::]:11434",
            "http://[::ffff:127.0.0.1]",
            "http://[0:0:0:0:0:0:0:1]",
            "http://%31%32%37.0.0.1",
            "http://127.0.0.1:0",
            "http://127.0.0.1:65536",
            "http://127.0.0.1:+80",
            "http://127.0.0.1:80:81",
            "http://[::1",
            "http://[::1]x",
            "http://127.0.0.1 /x",
            "http://127.0.0.1\n.evil.com",
            "http://127.0.0.1\t.evil.com",
            "http://lоcalhost",
            "http://127.0.0.1/../x",
            "http://127.0.0.1/a?b=c",
            "http://",
            "http://:11434",
        ] {
            assert!(parse(text).is_err(), "accepted {text:?}");
        }
    }
}
