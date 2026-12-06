//! **A message pinned by its text, with each number it computes pinned
//! by a range.** A pin is literal text found anywhere in the message,
//! except that each `⟨lo..hi⟩` in it stands for a number the code
//! computes (a margin, a distance, a length read in metres), which must
//! print inside `[lo, hi)`. A computed number is pinned by its place in
//! a band or its decade, never by the last digits of its printing, which
//! an ulp moves; the literal text around it still pins the door, the
//! entity and the reading.
//!
//! A range reads one whole number token of the message: it does not
//! start inside a number (`⟨1e-10..1e-9⟩` does not read the `5e-10` of
//! `15e-10`), and it does not stop short of one's end (`⟨9e-10..1e-9⟩`
//! does not read the `9.5e-10` of `9.5e-100`). A sentence's full stop
//! after a number is not part of it. `⟨` and `⟩` delimit a range
//! because a pin may quote a verdict's `Debug` text, braces included.

#![allow(clippy::panic)]

/// **Whether `msg` reads as `pin`** (module docs).
///
/// # Panics
///
/// On a malformed pin: an empty one, one with no literal text (a range
/// alone would read any number in it), a `⟨` with no `⟩`, or a range
/// that is not `⟨lo..hi⟩` with `lo < hi`.
#[must_use]
pub fn reads(msg: &str, pin: &str) -> bool {
    let pieces = pieces(pin);
    msg.char_indices()
        .any(|(at, _)| reads_from(msg[..at].chars().next_back(), &msg[at..], &pieces))
}

/// A pin's literal text and its number ranges, in order.
enum Piece<'a> {
    Text(&'a str),
    Within(f64, f64),
}

fn pieces(pin: &str) -> Vec<Piece<'_>> {
    let mut pieces = Vec::new();
    let mut rest = pin;
    while let Some(open) = rest.find('⟨') {
        let close = rest[open..]
            .find('⟩')
            .unwrap_or_else(|| panic!("pin {pin:?}: a `⟨` with no `⟩`"))
            + open;
        let (lo, hi) = rest[open + '⟨'.len_utf8()..close]
            .split_once("..")
            .and_then(|(lo, hi)| Some((lo.parse::<f64>().ok()?, hi.parse::<f64>().ok()?)))
            .filter(|(lo, hi)| lo < hi)
            .unwrap_or_else(|| panic!("pin {pin:?}: a range must read `⟨lo..hi⟩`, lo < hi"));
        if open > 0 {
            pieces.push(Piece::Text(&rest[..open]));
        }
        pieces.push(Piece::Within(lo, hi));
        rest = &rest[close + '⟩'.len_utf8()..];
    }
    if !rest.is_empty() {
        pieces.push(Piece::Text(rest));
    }
    assert!(
        pieces
            .iter()
            .any(|p| matches!(p, Piece::Text(t) if !t.trim().is_empty())),
        "pin {pin:?}: a pin must carry literal text"
    );
    pieces
}

/// A character a printed number is made of.
fn in_number(c: char) -> bool {
    c.is_ascii_digit() || matches!(c, '.' | 'e' | 'E' | '-' | '+')
}

/// Whether `msg`, which follows the character `prev` in the message,
/// starts with `pieces`.
fn reads_from(prev: Option<char>, msg: &str, pieces: &[Piece<'_>]) -> bool {
    match pieces.split_first() {
        None => true,
        Some((Piece::Text(text), rest)) => msg
            .strip_prefix(text)
            .is_some_and(|tail| reads_from(text.chars().next_back(), tail, rest)),
        Some((&Piece::Within(lo, hi), rest)) => {
            if prev.is_some_and(|c| in_number(c) || c.is_alphanumeric() || c == '_') {
                return false;
            }
            let mut end = msg.find(|c: char| !in_number(c)).unwrap_or(msg.len());
            if msg[..end].parse::<f64>().is_err() && msg[..end].ends_with('.') {
                end -= 1;
            }
            if msg[end..]
                .chars()
                .next()
                .is_some_and(|c| c.is_alphanumeric() || c == '_')
            {
                return false;
            }
            msg[..end]
                .parse::<f64>()
                .is_ok_and(|x| (lo..hi).contains(&x))
                && reads_from(msg[..end].chars().next_back(), &msg[end..], rest)
        }
    }
}

#[cfg(test)]
mod tests {
    use super::reads;

    /// Either printing of a margin an ulp moves reads as the pin; a
    /// margin a decade off, the same range after other text, or other
    /// text after it does not.
    #[test]
    fn a_number_reads_by_its_range_not_its_digits() {
        let pin = "#56: margin ⟨9e-9..1e-8⟩ lies inside";
        for msg in [
            "face #56: margin 9.999999999789241e-9 lies inside the band",
            "face #56: margin 9.99999999978924e-9 lies inside the band",
        ] {
            assert!(reads(msg, pin), "{msg:?} must read as {pin:?}");
        }
        for msg in [
            "face #56: margin 9.99999999978924e-10 lies inside the band",
            "face #56: margin 1.0000000000000001e-8 lies inside the band",
            "face #57: margin 9.99999999978924e-9 lies inside the band",
            "face #56: margin 9.99999999978924e-9 lies outside the band",
        ] {
            assert!(!reads(msg, pin), "{msg:?} must not read as {pin:?}");
        }
    }

    /// A range reads a whole number: not a suffix of one, not a prefix
    /// of one, and not one glued to a word.
    #[test]
    fn a_range_reads_a_whole_number_token() {
        assert!(!reads("radius 15e-10 m", "⟨1e-10..1e-9⟩ m"));
        assert!(reads("radius 5e-10 m", "⟨1e-10..1e-9⟩ m"));
        assert!(!reads("below 9.5e-100", "below ⟨9e-10..1e-9⟩"));
        assert!(!reads("below 9.5e-10m", "below ⟨9e-10..1e-9⟩"));
        assert!(!reads("x9.5e-10 m", "⟨9e-10..1e-9⟩ m"));
        assert!(reads("tighten below 9.999e-10.", "below ⟨9e-10..1e-9⟩."));
        assert!(reads("tighten below 9.999e-10.", "below ⟨9e-10..1e-9⟩"));
    }

    /// A brace is literal text, as a verdict's `Debug` prints it.
    #[test]
    fn a_brace_is_literal_text() {
        assert!(reads(
            "error: Escalated { check: MapResidual, sample: 0 }",
            "Escalated { check: MapResidual"
        ));
    }

    #[test]
    #[should_panic(expected = "a pin must carry literal text")]
    fn an_empty_pin_is_refused() {
        let _ = reads("anything", "");
    }

    #[test]
    #[should_panic(expected = "a pin must carry literal text")]
    fn a_pin_of_ranges_alone_is_refused() {
        let _ = reads("margin 5e-9", " ⟨1e-9..1e-8⟩ ");
    }

    #[test]
    #[should_panic(expected = "with no `⟩`")]
    fn an_unclosed_range_is_refused() {
        let _ = reads("margin 5e-9", "margin ⟨1e-9..1e-8");
    }

    #[test]
    #[should_panic(expected = "lo < hi")]
    fn an_empty_range_is_refused() {
        let _ = reads("margin 5e-9", "margin ⟨1e-8..1e-9⟩");
    }
}
