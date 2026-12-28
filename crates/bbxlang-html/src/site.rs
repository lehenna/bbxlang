//! The address of the site itself: its absolute links become paths.

use std::borrow::Cow;

use serde_json::Value;

/// `scheme://host[:port]` of the site, or nothing.
#[derive(Clone, Debug, Default)]
pub struct Site(Option<String>);

impl Site {
    /// From any address of the site: `https://site.com` or `https://site.com/es`.
    /// One that is not `http(s)://host` is ignored.
    pub fn new(address: Option<&str>) -> Self {
        let origin = address.and_then(|address| {
            let address = address.trim();
            let (scheme, rest) = address.split_once("://")?;
            let host = rest.split(['/', '?', '#']).next()?;
            let valid = (scheme.eq_ignore_ascii_case("https") || scheme.eq_ignore_ascii_case("http"))
                && !host.is_empty()
                && !host.contains(|c: char| c.is_whitespace() || c.is_control() || matches!(c, '@' | '\\'));
            valid.then(|| address[..scheme.len() + "://".len() + host.len()].to_owned())
        });
        Self(origin)
    }

    /// The host of the site, without the port.
    pub fn host(&self) -> Option<&str> {
        let (_, host) = self.0.as_deref()?.split_once("://")?;
        // An address such as `[::1]:80` has more than one.
        match host.rsplit_once(':') {
            Some((name, port)) if port.bytes().all(|c| c.is_ascii_digit()) => Some(name),
            _ => Some(host),
        }
    }

    /// A link, without the origin when it is exactly the one of the site.
    pub fn link<'h>(&self, href: &'h str) -> Cow<'h, str> {
        self.path(href).unwrap_or(Cow::Borrowed(href))
    }

    fn path<'h>(&self, href: &'h str) -> Option<Cow<'h, str>> {
        let origin = self.0.as_deref()?;
        let href = href.trim();
        if !href.get(..origin.len())?.eq_ignore_ascii_case(origin) {
            return None;
        }
        let rest = &href[origin.len()..];
        match rest.bytes().next() {
            None => Some(Cow::Borrowed("/")),
            Some(b'?' | b'#') => Some(Cow::Owned(format!("/{rest}"))),
            // As a path, `//host` would be another site.
            Some(b'/') if !rest[1..].starts_with(['/', '\\']) => Some(Cow::Borrowed(rest)),
            // The host goes on (`https://site.com.evil.com`, `https://site.com@evil.com`).
            _ => None,
        }
    }

    /// The same for a prop of `component`, when the app draws it.
    pub fn prop(&self, component: &str, name: &str, value: &mut Value) {
        let link = |value: &mut Value| {
            if let Value::String(href) = value
                && let Some(path) = self.path(href)
            {
                *href = path.into_owned();
            }
        };
        match (component, name, value) {
            (_, "href" | "prev" | "next" | "back" | "a-href" | "b-href", value) => link(value),
            ("standings", "rows", Value::Array(rows)) => {
                rows.iter_mut().filter_map(|row| row.get_mut("href")).for_each(link);
            }
            _ => {}
        }
    }
}

#[cfg(test)]
mod tests {
    use super::Site;

    #[test]
    fn only_its_own_links_become_paths() {
        for address in ["https://site.com", "https://site.com/", " HTTPS://Site.com/es?a#b "] {
            let site = Site::new(Some(address));
            for (href, path) in [
                ("https://site.com/es/a?b=1#c", "/es/a?b=1#c"),
                ("https://site.com", "/"),
                ("https://site.com/", "/"),
                ("https://site.com?a=1", "/?a=1"),
                ("https://site.com#a", "/#a"),
                ("HTTPS://SITE.com/A", "/A"),
            ] {
                assert_eq!(site.link(href), path, "{address}");
            }
            for href in [
                "https://site.com.evil.com/a",
                "https://site.com@evil.com/a",
                "https://site.com:8080/a",
                "https://site.comevil/a",
                "https://sub.site.com/a",
                "http://site.com/a",
                "//site.com/a",
                "https://site.com//evil.com",
                "https://site.com/\\evil.com",
                "https://evil.com/https://site.com/a",
                "https://ñ",
                "/a",
                "mailto:a@site.com",
                "",
            ] {
                assert_eq!(site.link(href), href, "{address}");
            }
        }
        assert_eq!(
            Site::new(Some("http://localhost:3000")).link("http://localhost:3000/a"),
            "/a"
        );
    }

    #[test]
    fn an_address_that_is_not_one_does_nothing() {
        for address in [
            None,
            Some(""),
            Some("site.com"),
            Some("https://"),
            Some("https:///a"),
            Some("javascript://x"),
            Some("https://a@site.com"),
        ] {
            let site = Site::new(address);
            for href in [
                "https://site.com/a",
                "javascript://x/a",
                "https:///a",
                "https://a@site.com/b",
            ] {
                assert_eq!(site.link(href), href, "{address:?}");
            }
        }
    }
}
