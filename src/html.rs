//! Finds the JSON-LD blocks of a page.

/// The contents of the page's `<script type="application/ld+json">` elements.
pub(crate) fn blocks_in(html: &str) -> Vec<&str> {
    let mut blocks = Vec::new();
    let mut rest = html;

    while let Some(start) = find_ignoring_case(rest, "<script") {
        rest = &rest[start + "<script".len()..];

        let Some(tag_end) = rest.find('>') else { break };
        let attributes = rest[..tag_end].to_ascii_lowercase();
        rest = &rest[tag_end + 1..];

        // A script's content ends at the next `</script`, whatever it holds.
        let end = find_ignoring_case(rest, "</script").unwrap_or(rest.len());
        let content = &rest[..end];
        rest = &rest[end..];

        if attributes.contains("ld+json") {
            blocks.push(without_wrapping(content));
        }
    }

    blocks
}

/// Some pages wrap the JSON in an HTML comment or a CDATA section, as scripts were wrapped long
/// ago.
fn without_wrapping(content: &str) -> &str {
    let mut content = content.trim();

    for (open, close) in [
        ("<!--", "-->"),
        ("<![CDATA[", "]]>"),
        ("//<![CDATA[", "//]]>"),
    ] {
        if let Some(inner) = content.strip_prefix(open) {
            content = inner.trim_end().strip_suffix(close).unwrap_or(inner).trim();
        }
    }

    content
}

fn find_ignoring_case(text: &str, needle: &str) -> Option<usize> {
    let (text, needle) = (text.as_bytes(), needle.as_bytes());

    text.windows(needle.len())
        .position(|window| window.eq_ignore_ascii_case(needle))
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn only_json_ld_scripts_are_blocks() {
        let blocks = blocks_in(
            r#"<script>var a = "<script type='application/ld+json'>";</script>
               <SCRIPT TYPE="application/ld+json" id=one>{"a": 1}</SCRIPT>
               <script type="text/javascript">{"b": 2}</script>
               <script type='application/ld+json; charset=utf-8'>
                   <!-- {"c": 3} -->
               </script>
               <script type="application/ld+json">//<![CDATA[
                   {"d": 4}
               //]]></script>
               <script type="application/ld+json">{"e": "never closed""#,
        );

        assert_eq!(
            blocks,
            [
                r#"{"a": 1}"#,
                r#"{"c": 3}"#,
                r#"{"d": 4}"#,
                r#"{"e": "never closed""#
            ]
        );
    }
}
