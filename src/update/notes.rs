//! A release's notes as Qt's StyledText for the About page. StyledText colours links with the
//! label's `linkColor`, taken from the window's palette that the theme sets; Markdown would take
//! them from the application's palette, dark blue on the dark theme in Windows light mode.
//!
//! Reads the Markdown the Release workflow writes (see `CHANGELOG.md`): `###` sections of `*`
//! bullets with `**bold**`, `*italics*`, `` `code` `` and `[links](url)`. Anything else stays as
//! written, escaped, so a release body can't inject markup.

use super::parse_version;

/// The notes of a release body, without its version heading (`## [0.12.2](…) (2026-12-11)`):
/// the About page names the version just above them. Headings become bold lines, since Qt draws
/// them huge.
pub fn notes(body: &str) -> String {
    let mut html = String::new();
    let mut in_list = false;
    for line in body.lines().map(str::trim).filter(|l| !l.is_empty() && !is_version_heading(l)) {
        let item = line.strip_prefix("* ");
        if item.is_some() != in_list {
            html.push_str(if in_list { "</ul>" } else { "<ul>" });
            in_list = !in_list;
        }
        match (item, heading(line)) {
            (Some(item), _) => html.push_str(&format!("<li>{}</li>", inline(item))),
            (None, Some(heading)) => html.push_str(&format!("<p><b>{}</b></p>", inline(heading))),
            (None, None) => html.push_str(&format!("<p>{}</p>", inline(line))),
        }
    }
    if in_list {
        html.push_str("</ul>");
    }
    html
}

/// A heading's text, without the `#`s and the space that make it one (`#99` isn't a heading).
fn heading(line: &str) -> Option<&str> {
    let text = line.strip_prefix('#')?.trim_start_matches('#');
    text.strip_prefix(' ').map(str::trim)
}

/// The heading the Release workflow starts the notes with: the version, linked to the changes
/// since the last release when there is one (`[0.12.2](…) (date)`, `0.1.0 (date)`).
fn is_version_heading(line: &str) -> bool {
    heading(line).and_then(|h| h.trim_start_matches('[').split([']', ' ']).next()).is_some_and(|version| parse_version(version).is_some())
}

/// One line's text in StyledText: the spans it marks up, and the rest as it is.
fn inline(text: &str) -> String {
    let mut html = String::new();
    let mut rest = text;
    while let Some(c) = rest.chars().next() {
        let (markup, after) = span(rest).unwrap_or_else(|| {
            let (plain, after) = rest.split_at(c.len_utf8());
            (escape(plain), after)
        });
        html.push_str(&markup);
        rest = after;
    }
    html
}

/// The span `text` starts with, if it's one we mark up, and the text after it.
fn span(text: &str) -> Option<(String, &str)> {
    bold(text).or_else(|| code(text)).or_else(|| italic(text)).or_else(|| link(text))
}

/// The text between `open` at the start of `text` and the next `close`, and the text after it.
fn delimited<'a>(text: &'a str, open: &str, close: &str) -> Option<(&'a str, &'a str)> {
    text.strip_prefix(open)?.split_once(close)
}

fn bold(text: &str) -> Option<(String, &str)> {
    let (inner, after) = delimited(text, "**", "**")?;
    Some((format!("<b>{}</b>", inline(inner)), after))
}

/// Code as plain text: StyledText has no monospace span, and `**` or `[` in it isn't markup.
fn code(text: &str) -> Option<(String, &str)> {
    let (inner, after) = delimited(text, "`", "`")?;
    Some((escape(inner), after))
}

/// Emphasis hugs its text, so a lone `*` (`2 * 3 * 4`) stays as it is.
fn italic(text: &str) -> Option<(String, &str)> {
    let (inner, after) = delimited(text, "*", "*")?;
    let hugs = !inner.is_empty() && inner.trim() == inner;
    hugs.then(|| (format!("<i>{}</i>", inline(inner)), after))
}

fn link(text: &str) -> Option<(String, &str)> {
    let (label, rest) = delimited(text, "[", "](")?;
    let (url, after) = rest.split_once(')')?;
    Some((format!("<a href=\"{}\">{}</a>", escape(url), inline(label)), after))
}

/// `text` as StyledText shows it literally, in text or in a quoted attribute.
fn escape(text: &str) -> String {
    text.replace('&', "&amp;").replace('<', "&lt;").replace('>', "&gt;").replace('"', "&quot;")
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn release_notes_become_styled_text_without_the_version_line() {
        let release = crate::mock::response("GET", super::super::LATEST).unwrap();
        assert_eq!(
            notes(release["body"].as_str().unwrap()),
            "<p><b>Features</b></p>\
             <ul><li><b>overlay:</b> a mock feature (<a href=\"https://example.invalid\">#99</a>)</li></ul>\
             <p><b>Bug Fixes</b></p>\
             <ul><li>a mock fix</li></ul>"
        );
    }

    #[test]
    fn release_notes_of_a_real_release() {
        // The 0.12.2 notes in CHANGELOG.md, as the Release workflow wrote them.
        let body = "## [0.12.2](https://github.com/looting-glass/desktop/compare/v0.12.1...v0.12.2) (2026-12-11)\n\n\
                    ### Bug Fixes\n\n\
                    * **overlay:** keep the card wide enough for its buttons ([#219](https://github.com/looting-glass/desktop/pull/219))\n\n\
                    ### Performance\n\n\
                    * build a smaller release binary ([#216](https://github.com/looting-glass/desktop/pull/216))\n";
        assert_eq!(
            notes(body),
            "<p><b>Bug Fixes</b></p><ul><li><b>overlay:</b> keep the card wide enough for its buttons \
             (<a href=\"https://github.com/looting-glass/desktop/pull/219\">#219</a>)</li></ul>\
             <p><b>Performance</b></p><ul><li>build a smaller release binary \
             (<a href=\"https://github.com/looting-glass/desktop/pull/216\">#216</a>)</li></ul>"
        );
    }

    #[test]
    fn release_notes_keep_italics_and_code_from_real_releases() {
        // Lines from the 0.12.1 and 0.12.0 notes in CHANGELOG.md.
        let body = "### Upgrading\n\n\
                    * To include sellers who trade in person, pick *Instant buyout and in person* in Settings → Trade.\n\
                    * **windows:** `[shortcuts]` in `config.toml` now lists hotkeys by shortcut id (`price-check = \"Ctrl+D\"`).\n";
        assert_eq!(
            notes(body),
            "<p><b>Upgrading</b></p><ul>\
             <li>To include sellers who trade in person, pick <i>Instant buyout and in person</i> in Settings → Trade.</li>\
             <li><b>windows:</b> [shortcuts] in config.toml now lists hotkeys by shortcut id (price-check = &quot;Ctrl+D&quot;).</li>\
             </ul>"
        );
    }

    #[test]
    fn release_notes_drop_only_the_version_heading() {
        assert_eq!(notes("## 0.1.0 (2026-01-02)\n\n### Features\n\n* first"), "<p><b>Features</b></p><ul><li>first</li></ul>");
        assert_eq!(notes("## [Unreleased](https://x.invalid)"), "<p><b><a href=\"https://x.invalid\">Unreleased</a></b></p>");
    }

    #[test]
    fn release_notes_of_an_empty_release_are_empty() {
        assert_eq!(notes(""), "");
        assert_eq!(notes("\n  \n"), "");
    }

    #[test]
    fn release_notes_close_a_list_before_a_paragraph() {
        assert_eq!(notes("* one\n* two\nThen this.\n* three"), "<ul><li>one</li><li>two</li></ul><p>Then this.</p><ul><li>three</li></ul>");
    }

    #[test]
    fn release_notes_keep_what_isnt_markup_as_written() {
        assert_eq!(notes("#99 and **half, [x](, 2 * 3 * 4"), "<p>#99 and **half, [x](, 2 * 3 * 4</p>");
    }

    #[test]
    fn release_notes_escape_markup() {
        let body = "* parse Vec<String> & <b>tags</b> ([#1](https://x.invalid/?a=1&b=\"2\"))";
        assert_eq!(
            notes(body),
            "<ul><li>parse Vec&lt;String&gt; &amp; &lt;b&gt;tags&lt;/b&gt; \
             (<a href=\"https://x.invalid/?a=1&amp;b=&quot;2&quot;\">#1</a>)</li></ul>"
        );
    }
}
