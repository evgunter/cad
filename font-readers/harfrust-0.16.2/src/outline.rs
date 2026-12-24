//! One glyph's outline, in counts of 2^-32 of a font unit, and whether it
//! shows anything.

use std::collections::BTreeMap;

use skrifa::instance::{LocationRef, Size};
use skrifa::outline::pen::PathStyle;
use skrifa::outline::{DrawSettings, OutlineGlyphCollection, OutlineGlyphFormat, OutlinePen};
use skrifa::raw::TableProvider;
use skrifa::raw::ps::cff::CffFontRef;
use skrifa::raw::types::Fixed;
use skrifa::{FontRef, GlyphId, MetadataProvider};

use crate::library::{CommandSink, NopFilterSink};

/// Inside this reader every number counts 2^-32 of a font unit. The answer
/// counts in the coarsest fraction that says them all.
pub(crate) const FINEST: u32 = 32;

pub(crate) type Point = [i64; 2];

pub(crate) struct Contour {
    pub(crate) start: Point,
    /// Each segment's control points after its first, one to three of them.
    pub(crate) segments: Vec<Vec<Point>>,
}

pub(crate) enum Fault {
    /// The font has no outline for the glyph that can be read.
    None,
    /// A coordinate does not fit.
    Number,
}

pub(crate) struct Outlines<'a> {
    drawn: OutlineGlyphCollection<'a>,
    postscript: Option<CffFontRef<'a>>,
}

impl<'a> Outlines<'a> {
    pub(crate) fn new(font: &FontRef<'a>, units_per_em: u16) -> Self {
        let drawn = font.outline_glyphs();
        let upem = Some(units_per_em.into());
        let postscript = match drawn.format() {
            Some(OutlineGlyphFormat::Cff) => font.cff().ok().and_then(|cff| {
                let bytes = cff.offset_data().as_bytes();
                CffFontRef::new_cff(bytes, 0, upem).ok()
            }),
            Some(OutlineGlyphFormat::Cff2) => font.cff2().ok().and_then(|cff| {
                let bytes = cff.offset_data().as_bytes();
                CffFontRef::new_cff2(bytes, upem).ok()
            }),
            _ => None,
        };
        Self { drawn, postscript }
    }

    /// The library's pen rounds PostScript outlines to whole units at every
    /// size, and TrueType's composites too unless it is asked for the style
    /// that is HarfBuzz's. So the first are taken from what evaluates them.
    pub(crate) fn outline(&self, glyph: u32) -> Result<Vec<Contour>, Fault> {
        let glyph = GlyphId::new(glyph);
        let mut pen = Pen::default();
        match &self.postscript {
            Some(font) => postscript(font, glyph, &mut pen),
            None => self.drawn.get(glyph).and_then(|glyph| {
                let settings = DrawSettings::unhinted(Size::unscaled(), LocationRef::default())
                    .with_path_style(PathStyle::HarfBuzz);
                glyph.draw(settings, &mut pen).ok().map(|_| ())
            }),
        }
        .ok_or(Fault::None)?;
        pen.finish();
        match pen.fault {
            Some(fault) => Err(fault),
            None => Ok(pen.contours),
        }
    }
}

fn postscript(font: &CffFontRef<'_>, glyph: GlyphId, pen: &mut Pen) -> Option<()> {
    let subfont = font.subfont(font.subfont_index(glyph)?, &[]).ok()?;
    let transform = font.transform(&subfont, None);
    let mut placed = Placed {
        matrix: transform.matrix.elements().map(|n| n.to_bits().into()),
        scale: transform.scale.map(|scale| scale.to_bits().into()),
        pen,
    };
    let mut sink = NopFilterSink::new(&mut placed);
    font.evaluate_charstring(&subfont, glyph, &[], &mut sink)
        .ok()?;
    sink.finish();
    Some(())
}

/// Every number inside this reader stays under this.
const BOUND: i64 = 1 << 61;

/// A whole number of font units, or `None` where it does not fit.
pub(crate) fn units(units: i32) -> Option<i64> {
    fits(i128::from(units) << FINEST)
}

/// `a + b`, or `None` where it does not fit.
pub(crate) fn sum(a: i64, b: i64) -> Option<i64> {
    fits(i128::from(a) + i128::from(b))
}

fn fits(count: i128) -> Option<i64> {
    i64::try_from(count)
        .ok()
        .filter(|count| count.abs() < BOUND)
}

#[derive(Default)]
struct Pen {
    contours: Vec<Contour>,
    open: Option<Contour>,
    fault: Option<Fault>,
}

impl Pen {
    fn point(&mut self, count: [Option<i64>; 2]) -> Point {
        count.map(|count| {
            count.unwrap_or_else(|| {
                self.fault = Some(Fault::Number);
                0
            })
        })
    }

    fn start(&mut self, at: [Option<i64>; 2]) {
        self.finish();
        let start = self.point(at);
        self.open = Some(Contour {
            start,
            segments: vec![],
        });
    }

    fn segment<const N: usize>(&mut self, points: [[Option<i64>; 2]; N]) {
        let points = points.map(|point| self.point(point)).to_vec();
        match &mut self.open {
            Some(contour) => contour.segments.push(points),
            None => self.fault = Some(Fault::None),
        }
    }

    /// Ends the open contour where it started. A lone point is no contour.
    fn finish(&mut self) {
        if let Some(mut contour) = self.open.take() {
            let end = contour.segments.last().and_then(|segment| segment.last());
            if end.is_some_and(|end| *end != contour.start) {
                contour.segments.push(vec![contour.start]);
            }
            if !contour.segments.is_empty() {
                self.contours.push(contour);
            }
        }
    }
}

/// The library gives TrueType's numbers as `f32`, which holds every number
/// that a simple glyph has. What it rounded of a scaled part stays as it is,
/// to the nearest count.
fn float([x, y]: [f32; 2]) -> [Option<i64>; 2] {
    [x, y].map(|units| {
        let count = (f64::from(units) * (1u64 << FINEST) as f64).round();
        // Not a number, and the infinities, fail this.
        (count.abs() < BOUND as f64).then_some(count as i64)
    })
}

impl OutlinePen for Pen {
    fn move_to(&mut self, x: f32, y: f32) {
        self.start(float([x, y]));
    }

    fn line_to(&mut self, x: f32, y: f32) {
        self.segment([[x, y]].map(float));
    }

    fn quad_to(&mut self, cx: f32, cy: f32, x: f32, y: f32) {
        self.segment([[cx, cy], [x, y]].map(float));
    }

    fn curve_to(&mut self, ax: f32, ay: f32, bx: f32, by: f32, x: f32, y: f32) {
        self.segment([[ax, ay], [bx, by], [x, y]].map(float));
    }

    fn close(&mut self) {
        self.finish();
    }
}

/// A PostScript outline, set by the font's own matrix.
struct Placed<'a> {
    /// `xx yx xy yy` in counts of 2^-16, and the shift in font units.
    matrix: [i128; 6],
    /// In counts of 2^-22.
    scale: Option<i128>,
    pen: &'a mut Pen,
}

impl Placed<'_> {
    fn place(&self, [x, y]: [Fixed; 2]) -> [Option<i64>; 2] {
        let [x, y] = [x, y].map(|n| i128::from(n.to_bits()));
        let [xx, yx, xy, yy, dx, dy] = self.matrix;
        [
            xx * x + xy * y + (dx << FINEST),
            yx * x + yy * y + (dy << FINEST),
        ]
        .map(|count| match self.scale {
            // To the nearest: the library's own scale is a rounded one.
            Some(scale) => fits((count * scale + (1 << 21)) >> 22),
            None => fits(count),
        })
    }
}

impl CommandSink for Placed<'_> {
    fn move_to(&mut self, x: Fixed, y: Fixed) {
        let at = self.place([x, y]);
        self.pen.start(at);
    }

    fn line_to(&mut self, x: Fixed, y: Fixed) {
        let points = [[x, y]].map(|point| self.place(point));
        self.pen.segment(points);
    }

    fn curve_to(&mut self, ax: Fixed, ay: Fixed, bx: Fixed, by: Fixed, x: Fixed, y: Fixed) {
        let points = [[ax, ay], [bx, by], [x, y]].map(|point| self.place(point));
        self.pen.segment(points);
    }

    fn close(&mut self) {
        self.pen.finish();
    }
}

/// Whether the outline encloses anything, by what is left of it once every
/// piece that it also runs backwards over is taken out. A contour encloses
/// nothing where what is left of it lies on one line, and contours enclose
/// nothing together where nothing is left of them.
pub(crate) fn shows(contours: &[Contour]) -> bool {
    let open = |contour: &&Contour| !on_one_line(&left(pieces(contour)));
    !left(contours.iter().filter(open).flat_map(pieces)).is_empty()
}

/// A contour's segments, each with the point that it starts at.
fn pieces(contour: &Contour) -> impl Iterator<Item = Vec<Point>> {
    let mut at = contour.start;
    contour.segments.iter().map(move |segment| {
        let piece = [&[at], &segment[..]].concat();
        at = piece[piece.len() - 1];
        piece
    })
}

fn left(pieces: impl Iterator<Item = Vec<Point>>) -> Vec<Vec<Point>> {
    let mut times: BTreeMap<Vec<Point>, i64> = BTreeMap::new();
    for piece in pieces {
        let back: Vec<Point> = piece.iter().rev().copied().collect();
        match piece.cmp(&back) {
            std::cmp::Ordering::Less => *times.entry(piece).or_default() += 1,
            std::cmp::Ordering::Greater => *times.entry(back).or_default() -= 1,
            // It runs back over itself.
            std::cmp::Ordering::Equal => {}
        }
    }
    times.retain(|_, times| *times != 0);
    times.into_keys().collect()
}

fn on_one_line(pieces: &[Vec<Point>]) -> bool {
    let mut points = pieces.iter().flatten();
    let Some(&[x, y]) = points.next() else {
        return true;
    };
    let mut from = points.map(|&[px, py]| [i128::from(px - x), i128::from(py - y)]);
    match from.find(|&away| away != [0, 0]) {
        Some([a, b]) => from.all(|[c, d]| a * d == b * c),
        None => true,
    }
}
