//! What the tour's SVG sheets share: how a string is escaped, and how a
//! density sheet writes a line of text. Each sheet's layout is its own.

use std::fmt::Write as _;

/// `s` as XML text.
pub(crate) fn escape(s: &str) -> String {
    s.replace('&', "&amp;")
        .replace('<', "&lt;")
        .replace('>', "&gt;")
}

/// One line of text on a density sheet, starting at `(x, y)`, its
/// baseline there.
pub(crate) fn text(out: &mut String, x: f64, y: f64, size: f64, fill: &str, weight: &str, s: &str) {
    let _ = writeln!(
        out,
        r##"<text x="{x:.1}" y="{y:.1}" font-family="DejaVu Sans, Helvetica, sans-serif" font-size="{size}" font-weight="{weight}" fill="{fill}">{}</text>"##,
        escape(s)
    );
}
