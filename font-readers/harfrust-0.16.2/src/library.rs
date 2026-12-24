//! harfrust, as this reader uses it, and what of skrifa its versions name
//! apart. The rest of the reader does not name either.

use std::ops::Range;

use harfrust::{Buffer, Direction, Font, Script, ShapeOptions, ShaperFont};
pub(crate) use skrifa::raw::ps::charstring::{CommandSink, NopFilterSink};

/// A glyph as it is set, its numbers in whole font units.
pub(crate) struct Set {
    pub(crate) glyph: u32,
    /// The byte of the text where its letter starts.
    pub(crate) at: usize,
    pub(crate) advance: [i32; 2],
    pub(crate) shift: [i32; 2],
    /// Whether its letter could be set otherwise without the letters before
    /// it in the text.
    pub(crate) joined: bool,
}

/// The text in pieces of one script each. A character that belongs to no
/// script goes with those before it, and at the start with those after.
pub(crate) fn scripts(text: &str) -> Vec<(Option<Script>, Range<usize>)> {
    let mut runs: Vec<(Option<Script>, Range<usize>)> = vec![];
    for (at, c) in text.char_indices() {
        let script = match harfrust::unicode::script(c as u32) {
            Script::COMMON | Script::INHERITED | Script::UNKNOWN => None,
            script => Some(script),
        };
        let end = at + c.len_utf8();
        match runs.last_mut() {
            Some((own, run)) if script.is_none() || own.is_none() || *own == script => {
                *own = own.or(script);
                run.end = end;
            }
            _ => runs.push((script, at..end)),
        }
    }
    runs
}

pub(crate) struct Shaper(Font);

impl Shaper {
    pub(crate) fn new(font: &[u8]) -> Option<Self> {
        Font::new(font.to_vec(), 0).map(Self)
    }

    /// The glyphs of one piece, from left to right, or `None` where the
    /// library gives up.
    pub(crate) fn shape(
        &self,
        text: &str,
        (script, run): (Option<Script>, Range<usize>),
        leftwards: bool,
    ) -> Option<Vec<Set>> {
        let mut buffer = Buffer::new();
        for (at, c) in text[run.clone()].char_indices() {
            buffer.push(c as u32, (run.start + at) as u32);
        }
        buffer.set_script(script);
        buffer.set_direction(if leftwards {
            Direction::RightToLeft
        } else {
            Direction::LeftToRight
        });
        harfrust::shape(&ShaperFont::new(&self.0), &mut buffer, ShapeOptions::new()).ok()?;
        buffer.allocation_successful().then(|| {
            buffer
                .glyph_infos()
                .iter()
                .zip(buffer.glyph_positions())
                .map(|(info, position)| Set {
                    glyph: info.glyph_id,
                    at: info.cluster as usize,
                    advance: [position.x_advance, position.y_advance],
                    shift: [position.x_offset, position.y_offset],
                    joined: info.unsafe_to_break(),
                })
                .collect()
        })
    }
}
