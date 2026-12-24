//! What the newest reader says through the host, beside what its libraries
//! give when they are called directly. None of the reader's code is used
//! here, so a fault in it, in the call or in the interpreter shows.

use harfrust::{Buffer, Font, ShapeOptions, ShaperFont};
use skrifa::instance::{LocationRef, Size};
use skrifa::outline::{DrawSettings, OutlinePen};
use skrifa::{GlyphId, MetadataProvider};
use text_outlines::{Refusal, Segment};

/// Each is one script, or belongs to none, and runs one way, so that one call
/// of the shaper is the whole of it.
pub const TEXTS: [&str; 32] = [
    "R2",
    "PN-4471 REV B",
    "AVATAR To We",
    "office affluent fjord first",
    "Ø12.5 ±0.1",
    "M6×1 -> == != <= >= www ***",
    "Größe ñandú",
    "e\u{301}cole",
    "Ёлка ГОСТ",
    "Ωμέγα",
    "سلام",
    "بِسْمِ اللَّهِ",
    "یہ ایک جملہ ہے",
    "שלום",
    "שָׁלוֹם",
    "नमस्ते कि क्ष र्क",
    "বাংলা ক্ষ",
    "ਪੰਜਾਬੀ",
    "ગુજરાતી",
    "தமிழ் கொ",
    "తెలుగు",
    "ಕನ್ನಡ",
    "മലയാളം",
    "සිංහල",
    "ไทยนี้",
    "ខ្មែរ",
    "မြန်မာ",
    "བོད་ཡིག",
    "漢字",
    "한국어",
    "ܫܠܡܐ",
    "ᠮᠣᠩᠭᠣᠯ",
];

/// How one text in one font came out.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Verdict {
    /// The same glyphs in the same places with the same outlines.
    Same,
    /// Refused for a character that the font does not have, or a glyph with no
    /// outline, and the libraries say so too.
    RefusedRightly,
    /// Refused because a letter leaves nothing. The libraries do draw nothing
    /// for a glyph there.
    LeavesNothing,
}

/// # Errors
///
/// What differs.
pub fn compare(font: &[u8], text: &str) -> Result<Verdict, String> {
    let own = Font::new(font.to_vec(), 0).ok_or("not a font")?;
    let mut buffer = Buffer::new();
    buffer.push_str(text);
    buffer.guess_segment_properties();
    harfrust::shape(&ShaperFont::new(&own), &mut buffer, ShapeOptions::new())
        .map_err(|e| e.to_string())?;
    let drawn = skrifa::FontRef::new(font).map_err(|e| e.to_string())?;
    let outlines = drawn.outline_glyphs();

    let line = match text_outlines::outlines(&text_outlines::newest(), font, text) {
        Ok(line) => line,
        Err(refusal) => {
            let gone = |glyph: u32| match draw(&outlines, glyph) {
                None => true,
                Some(path) => path.is_empty(),
            };
            let glyphs = || buffer.glyph_infos().iter().map(|info| info.glyph_id);
            return match refusal {
                Refusal::NoCharacter { character, .. }
                    if glyphs().any(|glyph| glyph == 0)
                        && drawn
                            .charmap()
                            .map(character)
                            .is_none_or(|g| g.to_u32() == 0) =>
                {
                    Ok(Verdict::RefusedRightly)
                }
                Refusal::NoOutline { glyph, .. } if draw(&outlines, glyph).is_none() => {
                    Ok(Verdict::RefusedRightly)
                }
                Refusal::LeavesNothing { .. } if glyphs().any(gone) => Ok(Verdict::LeavesNothing),
                refusal => Err(format!("refused: {refusal}")),
            };
        }
    };

    let differs = |what: &str| Err(format!("{what} differs"));
    if line.glyphs.len() != buffer.len() {
        return differs("the number of glyphs");
    }
    let mut pen = [0.0; 2];
    let set = buffer.glyph_infos().iter().zip(buffer.glyph_positions());
    for (glyph, (info, position)) in line.glyphs.iter().zip(set) {
        if glyph.glyph != info.glyph_id {
            return differs("a glyph");
        }
        if !glyph.from.contains(&(info.cluster as usize)) {
            return differs("where a glyph came from");
        }
        let advance = [position.x_advance, position.y_advance].map(f64::from);
        let shift = [position.x_offset, position.y_offset].map(f64::from);
        if glyph.place != [pen[0] + shift[0], pen[1] + shift[1]] || glyph.advance != advance {
            return differs("a place");
        }
        pen = [pen[0] + advance[0], pen[1] + advance[1]];
        if Some(path(glyph)) != draw(&outlines, glyph.glyph) {
            return differs("an outline");
        }
    }
    Ok(Verdict::Same)
}

/// Every contour's points, degree by degree, its closing line said.
type Path = Vec<(usize, Vec<f64>)>;

fn path(glyph: &text_outlines::Glyph) -> Path {
    let mut path = vec![];
    for contour in &glyph.contours {
        path.push((0, contour.start.to_vec()));
        path.extend(contour.segments.iter().map(|segment| match segment {
            Segment::Line(to) => (1, to.to_vec()),
            Segment::Quadratic(points) => (2, points.concat()),
            Segment::Cubic(points) => (3, points.concat()),
        }));
    }
    path
}

fn draw(outlines: &skrifa::outline::OutlineGlyphCollection<'_>, glyph: u32) -> Option<Path> {
    struct Pen(Path);
    impl Pen {
        fn add(&mut self, degree: usize, numbers: &[f32]) {
            let numbers = numbers.iter().map(|&number| number.into()).collect();
            self.0.push((degree, numbers));
        }
    }
    impl OutlinePen for Pen {
        fn move_to(&mut self, x: f32, y: f32) {
            self.add(0, &[x, y]);
        }
        fn line_to(&mut self, x: f32, y: f32) {
            self.add(1, &[x, y]);
        }
        fn quad_to(&mut self, a: f32, b: f32, x: f32, y: f32) {
            self.add(2, &[a, b, x, y]);
        }
        fn curve_to(&mut self, a: f32, b: f32, c: f32, d: f32, x: f32, y: f32) {
            self.add(3, &[a, b, c, d, x, y]);
        }
        fn close(&mut self) {
            let start = self.0.iter().rposition(|(degree, _)| *degree == 0);
            let Some(start) = start else { return };
            if start + 1 == self.0.len() {
                // A lone point is no contour.
                self.0.pop();
                return;
            }
            let from = self.0[start].1.clone();
            if !self.0[self.0.len() - 1].1.ends_with(&from) {
                self.0.push((1, from));
            }
        }
    }
    let mut pen = Pen(vec![]);
    let settings = DrawSettings::unhinted(Size::unscaled(), LocationRef::default());
    let glyph = outlines.get(GlyphId::new(glyph))?;
    glyph.draw(settings, &mut pen).ok()?;
    Some(pen.0)
}
