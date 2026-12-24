//! What the newest reader says through the host, beside what its libraries
//! give when they are called directly. None of the reader's code is used
//! here, so a fault in it, in the call or in the interpreter shows.

use harfrust::{Buffer, Font, ShapeOptions, ShaperFont};
use skrifa::instance::{LocationRef, Size};
use skrifa::outline::pen::PathStyle;
use skrifa::outline::{DrawSettings, OutlinePen};
use skrifa::raw::TableProvider;
use skrifa::raw::ps::cff::CffFontRef;
use skrifa::raw::ps::charstring::{CommandSink, NopFilterSink};
use skrifa::raw::types::Fixed;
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
    /// Refused because a letter has no shape. The libraries do draw nothing
    /// for a glyph there, or nothing that encloses anything.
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
    let draw = |glyph| draw(&drawn, glyph);

    let line = match text_outlines::outlines(text_outlines::newest(), font, text) {
        Ok(line) => line,
        Err(refusal) => {
            let gone = |glyph: u32| draw(glyph).is_none_or(|path| !encloses(&path));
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
                Refusal::NoOutline { glyph, .. } if draw(glyph).is_none() => {
                    Ok(Verdict::RefusedRightly)
                }
                Refusal::LeavesNothing { .. } if glyphs().any(gone) => Ok(Verdict::LeavesNothing),
                refusal => Err(format!("refused: {refusal}")),
            };
        }
    };

    let differs = |what: &str| Err(format!("{what} differs"));
    let stated = drawn.os2().ok().and_then(|os2| os2.s_cap_height());
    let top_of_h = || {
        let path = draw(drawn.charmap().map('H')?.to_u32())?;
        let ends = path.iter().map(|(_, points)| points[points.len() - 1]);
        ends.max_by(f64::total_cmp).filter(|&top| top > 0.0)
    };
    let height = stated.filter(|&height| height > 0).map(f64::from);
    if line.capital_height != height.or_else(top_of_h) {
        return differs("the height of the capitals");
    }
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
        if Some(path(glyph)) != draw(glyph.glyph) {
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

/// Whether some contour's points are not all on one line.
fn encloses(path: &Path) -> bool {
    path.split(|(degree, _)| *degree == 0).any(|contour| {
        let points: Vec<_> = contour.iter().flat_map(|(_, p)| p.chunks(2)).collect();
        let Some(&[x, y]) = points.first() else {
            return false;
        };
        let from = points.iter().map(|p| [p[0] - x, p[1] - y]);
        let from: Vec<_> = from.collect();
        from.iter()
            .any(|p| from.iter().any(|q| p[0] * q[1] != p[1] * q[0]))
    })
}

#[derive(Default)]
struct Pen(Path);

impl Pen {
    fn add<T: Into<f64>>(&mut self, degree: usize, numbers: impl IntoIterator<Item = T>) {
        let numbers = numbers.into_iter().map(Into::into).collect();
        self.0.push((degree, numbers));
    }

    fn end(&mut self) {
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

impl OutlinePen for Pen {
    fn move_to(&mut self, x: f32, y: f32) {
        self.add(0, [x, y]);
    }
    fn line_to(&mut self, x: f32, y: f32) {
        self.add(1, [x, y]);
    }
    fn quad_to(&mut self, a: f32, b: f32, x: f32, y: f32) {
        self.add(2, [a, b, x, y]);
    }
    fn curve_to(&mut self, a: f32, b: f32, c: f32, d: f32, x: f32, y: f32) {
        self.add(3, [a, b, c, d, x, y]);
    }
    fn close(&mut self) {
        self.end();
    }
}

/// The numbers of a PostScript outline as the font states them.
struct Exact(Pen);

impl CommandSink for Exact {
    fn move_to(&mut self, x: Fixed, y: Fixed) {
        self.0.add(0, [x, y].map(|n| n.to_f64()));
    }
    fn line_to(&mut self, x: Fixed, y: Fixed) {
        self.0.add(1, [x, y].map(|n| n.to_f64()));
    }
    fn curve_to(&mut self, a: Fixed, b: Fixed, c: Fixed, d: Fixed, x: Fixed, y: Fixed) {
        self.0.add(3, [a, b, c, d, x, y].map(|n| n.to_f64()));
    }
    fn close(&mut self) {
        self.0.end();
    }
}

fn draw(font: &skrifa::FontRef<'_>, glyph: u32) -> Option<Path> {
    let glyph = GlyphId::new(glyph);
    if let Ok(cff) = font.cff() {
        let upem = font.head().ok()?.units_per_em();
        let cff = CffFontRef::new_cff(cff.offset_data().as_bytes(), 0, Some(upem.into())).ok()?;
        let subfont = cff.subfont(cff.subfont_index(glyph)?, &[]).ok()?;
        let mut exact = Exact(Pen::default());
        let mut sink = NopFilterSink::new(&mut exact);
        cff.evaluate_charstring(&subfont, glyph, &[], &mut sink)
            .ok()?;
        sink.finish();
        return Some(exact.0.0);
    }
    let mut pen = Pen::default();
    let settings = DrawSettings::unhinted(Size::unscaled(), LocationRef::default())
        .with_path_style(PathStyle::HarfBuzz);
    let glyph = font.outline_glyphs().get(glyph)?;
    glyph.draw(settings, &mut pen).ok()?;
    Some(pen.0)
}
