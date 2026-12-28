//! HTML escaping: copies runs of safe bytes at once.

pub fn escape_into(out: &mut String, text: &str) {
    let bytes = text.as_bytes();
    let mut last = 0;
    while let Some(offset) = next_special(&bytes[last..]) {
        let i = last + offset;
        out.push_str(&text[last..i]);
        out.push_str(match bytes[i] {
            b'&' => "&amp;",
            b'<' => "&lt;",
            b'>' => "&gt;",
            b'"' => "&quot;",
            _ => "&#39;",
        });
        last = i + 1;
    }
    out.push_str(&text[last..]);
}

/// Position of the first byte that must be escaped.
fn next_special(bytes: &[u8]) -> Option<usize> {
    if bytes.len() < 16 {
        return bytes
            .iter()
            .position(|byte| matches!(byte, b'&' | b'<' | b'>' | b'"' | b'\''));
    }
    // Two vectorized scans beat a byte loop on longer text.
    let first = memchr::memchr3(b'&', b'<', b'>', bytes);
    let limit = first.unwrap_or(bytes.len());
    memchr::memchr2(b'"', b'\'', &bytes[..limit]).or(first)
}

pub fn escape(text: &str) -> String {
    let mut out = String::with_capacity(text.len() + 8);
    escape_into(&mut out, text);
    out
}

#[cfg(test)]
mod tests {
    #[test]
    fn escapes_html() {
        assert_eq!(
            super::escape("<a href=\"x\">'&'</a>"),
            "&lt;a href=&quot;x&quot;&gt;&#39;&amp;&#39;&lt;/a&gt;"
        );
        assert_eq!(super::escape("ñandú 😀"), "ñandú 😀");
        let long = "a long text without anything special, then <b> & \"quotes\" and 'single'";
        assert_eq!(
            super::escape(long),
            "a long text without anything special, then &lt;b&gt; &amp; &quot;quotes&quot; and &#39;single&#39;"
        );
    }
}
