//! One glyph's outline, in counts of 2^-16 of a font unit.

use skrifa::GlyphId;
use skrifa::instance::{LocationRef, Size};
use skrifa::outline::{DrawSettings, OutlineGlyphCollection, OutlinePen};

use crate::answer::FRACTION;

pub(crate) struct Contour {
    pub(crate) start: [i64; 2],
    /// Each segment's control points after its first, one to three of them.
    pub(crate) segments: Vec<Vec<[i64; 2]>>,
}

pub(crate) enum Fault {
    /// The font has no outline for the glyph that can be read.
    None,
    /// A coordinate does not fit.
    Number,
}

pub(crate) fn outline(
    outlines: &OutlineGlyphCollection<'_>,
    glyph: u32,
) -> Result<Vec<Contour>, Fault> {
    let mut pen = Pen::default();
    let settings = DrawSettings::unhinted(Size::unscaled(), LocationRef::default());
    outlines
        .get(GlyphId::new(glyph))
        .and_then(|glyph| glyph.draw(settings, &mut pen).ok())
        .ok_or(Fault::None)?;
    pen.finish();
    if pen.unfit {
        return Err(Fault::Number);
    }
    Ok(pen.contours)
}

/// The size of every number stays under this.
const BOUND: i64 = 1 << 53;

/// `units` font units as a number, or `None` where it does not fit.
pub(crate) fn number(units: f64) -> Option<i64> {
    let count = units * f64::from(1u32 << FRACTION);
    // Not a number, and the infinities, fail the first test.
    (count.abs() < BOUND as f64 && count.fract() == 0.0).then_some(count as i64)
}

/// `a + b`, or `None` where it does not fit.
pub(crate) fn sum(a: i64, b: i64) -> Option<i64> {
    a.checked_add(b).filter(|sum| sum.abs() < BOUND)
}

#[derive(Default)]
struct Pen {
    contours: Vec<Contour>,
    open: Option<Contour>,
    unfit: bool,
}

impl Pen {
    fn point(&mut self, x: f32, y: f32) -> [i64; 2] {
        [x, y].map(|units| {
            number(f64::from(units)).unwrap_or_else(|| {
                self.unfit = true;
                0
            })
        })
    }

    fn segment<const N: usize>(&mut self, points: [[f32; 2]; N]) {
        let points = points.map(|[x, y]| self.point(x, y)).to_vec();
        if let Some(contour) = &mut self.open {
            contour.segments.push(points);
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

impl OutlinePen for Pen {
    fn move_to(&mut self, x: f32, y: f32) {
        self.finish();
        let start = self.point(x, y);
        self.open = Some(Contour {
            start,
            segments: vec![],
        });
    }

    fn line_to(&mut self, x: f32, y: f32) {
        self.segment([[x, y]]);
    }

    fn quad_to(&mut self, cx: f32, cy: f32, x: f32, y: f32) {
        self.segment([[cx, cy], [x, y]]);
    }

    fn curve_to(&mut self, ax: f32, ay: f32, bx: f32, by: f32, x: f32, y: f32) {
        self.segment([[ax, ay], [bx, by], [x, y]]);
    }

    fn close(&mut self) {
        self.finish();
    }
}
