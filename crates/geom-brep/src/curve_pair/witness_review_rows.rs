//! Review rows of PR 10372 at 431106284c3 (never merged from here).

#![allow(clippy::unwrap_used, clippy::panic)]

use geom::Curve3;
use geom_core::{Band, Point3, UnitVec3};

use super::{Span, meet};

fn band() -> Band {
    Band::new(1e-9, 1e-8).unwrap()
}

/// **An overlap of one to two zeros is one touch**: two spans of one line,
/// the second starting up to twice the zero before the first stops. Each end
/// is in the band's gap of the other, and the point halfway between them is
/// within the zero of both, one meeting whose ring holds the two. Main reads
/// it, by a witness halfway to the foot. Red at the reviewed head, where an
/// undecided foot gives no halfway point and the pair refuses.
#[test]
fn an_overlap_of_one_to_two_zeros_is_one_touch() {
    let l = Curve3::line(Point3::origin(), UnitVec3::exact_x());
    let a = Span::new(&l, (0.0, 1.0));
    for zeros in [0.9, 1.1, 1.5, 1.9] {
        let b = Span::new(&l, (1.0 - zeros * band().zero(), 2.0));
        for (p, q) in [(&a, &b), (&b, &a)] {
            let met = meet(p, q, band());
            let read = met.as_ref().map(|m| (m.shares_a_run(), m.points.len()));
            assert!(matches!(read, Ok((false, 1))), "{zeros} zeros: {met:?}");
        }
    }
}
