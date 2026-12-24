//! NEVER MERGE AS IT STANDS: a row of the third read of PR 10287, at
//! `06754acc3`, for the implementer to take in. The rows of the earlier reads
//! are in `found_meeting_rows` now.

#![allow(clippy::unwrap_used, clippy::panic)]

use geom::{Curve3, Ellipse, Frame};
use geom_core::{Band, Point3, Size, UnitVec3, Vec3};

use super::{Span, meet};

const Z: f64 = 1e-9;

fn v([x, y, z]: [f64; 3]) -> Vec3<f64> {
    Vec3::new(x, y, z)
}

/// **The bound by the lean is taken only where twice the swing of the line's
/// height over the conic is within the zero.** `found_meeting_rows`'
/// `a_line_from_a_thin_ellipses_tip_in_its_plane_is_one_meeting`, the line
/// leaning: from the tip of an ellipse `8 ε` round, stopping short of the
/// ellipse's side, its height over the plane swinging `swing` zeros either way
/// round the whole ellipse. At `0.45` the whole turn is `0.9` zeros and the
/// root past the line's end is dropped: one meeting. At `0.6` it is `1.2`, no
/// bound holds at that tip, and the pair refuses
/// (`work/cpair/a-line-leaning-over-a-tip-tighter-than-the-band-refuses-for-a-root-past-an-end.md`).
///
/// Red for two mutants of `Slant::way_out` that all of `curve_pair`'s rows
/// leave green at `06754acc3`: the swing not asked against the zero, which
/// answers at any lean, and one swing taken for the whole turn, which answers
/// at `0.6`.
#[test]
fn a_line_leaning_from_a_thin_ellipses_tip_asks_its_whole_turn() {
    let band = Band::new(Z, 10.0 * Z).unwrap();
    let (a, b) = (2.645e-4, 1.4674e-6);
    let frame = Frame::new(
        Point3::new(0.0, 0.0, 0.0),
        v([0.0, 0.0, 1.0]),
        v([1.0, 0.0, 0.0]),
    );
    let c = Curve3::Ellipse(Ellipse::new(frame, Size::fixture(a), Size::fixture(b)));
    let arc = Span::new(&c, (-0.0455, 0.047));
    let turn = 0.233_f64;
    let read = |swing: f64, long: f64| {
        let dir = v([-turn.cos(), turn.sin(), swing * Z / a]);
        let l = Curve3::line(Point3::new(a, 0.0, 0.0), UnitVec3::squared(dir));
        let own = Span::new(&l, (0.0, long));
        [meet(&arc, &own, band), meet(&own, &arc, band)].map(|m| m.ok().map(|m| m.points.len()))
    };
    for long in [35e-9, 37.5e-9, 40e-9] {
        assert_eq!(read(0.45, long), [Some(1); 2], "{long:e} long");
        assert_eq!(read(0.6, long), [None; 2], "{long:e} long");
    }
}
