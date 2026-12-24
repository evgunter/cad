//! What the characters say before any font is asked: line breaks, which way
//! the text runs, and which characters may leave nothing.

use unicode_bidi::BidiInfo;

use crate::answer::Refusal;

/// Whether the text runs from right to left, by Unicode's bidirectional
/// algorithm (UAX #9) over one paragraph. Text at more than one level runs
/// both ways, as digits in Hebrew do.
pub(crate) fn runs_leftwards(text: &str) -> Result<bool, Refusal> {
    if let Some((at, _)) = text.char_indices().find(|&(_, c)| breaks_line(c)) {
        return Err(Refusal::LineBreak { at });
    }
    // By its first strong character, and rightwards where it has none.
    let levels = BidiInfo::new(text, None).levels;
    let Some(&first) = levels.first() else {
        return Ok(false);
    };
    match levels.iter().position(|&level| level != first) {
        Some(at) => Err(Refusal::RunsBothWays { at }),
        None => Ok(first.is_rtl()),
    }
}

fn breaks_line(c: char) -> bool {
    // The mandatory breaks of UAX #14, and what UAX #9 ends a paragraph at.
    matches!(
        c,
        '\u{a}'..='\u{d}' | '\u{1c}'..='\u{1e}' | '\u{85}' | '\u{2028}' | '\u{2029}'
    )
}

/// Whether a reader of the text would miss the character if it left nothing.
pub(crate) fn shows(c: char) -> bool {
    // White space, Unicode's Default_Ignorable_Code_Point, and two that are
    // blank by what they are: the braille cell with no dots, and the note with
    // no head.
    !(c.is_whitespace()
        || matches!(
            c,
            '\u{2800}'
                | '\u{1d159}'
                | '\u{ad}'
                | '\u{34f}'
                | '\u{61c}'
                | '\u{115f}'..='\u{1160}'
                | '\u{17b4}'..='\u{17b5}'
                | '\u{180b}'..='\u{180f}'
                | '\u{200b}'..='\u{200f}'
                | '\u{202a}'..='\u{202e}'
                | '\u{2060}'..='\u{206f}'
                | '\u{3164}'
                | '\u{fe00}'..='\u{fe0f}'
                | '\u{feff}'
                | '\u{ffa0}'
                | '\u{fff0}'..='\u{fff8}'
                | '\u{1bca0}'..='\u{1bca3}'
                | '\u{1d173}'..='\u{1d17a}'
                | '\u{e0000}'..='\u{e0fff}'
        ))
}
