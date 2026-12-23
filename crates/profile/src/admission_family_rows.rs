//! **The admission floor's family at the segment–circle site**: the row
//! calls the site's own generic formulas ([`crate::seg`]'s line segment
//! as [`crate::seg::build_constructed_seg`] builds it, its chord line's
//! height of the circle's centre, and [`crate::seg::circle_foot_miss`]),
//! at `f64` and at `Interval`, on a segment from one corner of the
//! session box's sketch plane to the opposite one, and holds the `f64`
//! value within the admission floor of both ends of the enclosure (the
//! geom-core README, "Float rounding"). The harness is shared
//! ([`test_utils::admission`]), and its draws pass the session-box door's
//! own predicate ([`geom_brep::session_box::admits_stored`]).

#![allow(clippy::unwrap_used, clippy::expect_used, clippy::panic)]

use geom_core::tolerance::{
    ADMISSION_FLOOR, SESSION_BOX_DIAGONAL, rounding_reach, stored_extent_bound,
};
use geom_core::{Band, Bounds, Decide, Interval, Point2, Tol, UNIT_ROUNDOFF};
use test_utils::admission::{
    Draw, Floor, Held, Reading, at_corners, family, in_the_box, one, up_to_the_box,
};

use crate::Segment;
use crate::seg::{build_constructed_seg, circle_foot_miss};

/// The run's band, at which the session-box door is asked.
fn band() -> geom_core::Band {
    geom_core::Band::linear(geom_core::Tol::witness()).unwrap()
}

/// The box the session-box door reads at the run's tolerance, and the
/// floor read at it ([`Floor`]).
fn floor() -> Floor {
    let b = band();
    let reach = rounding_reach(b.zero(), b.k());
    Floor {
        extent: stored_extent_bound(b.zero(), b.k()),
        diagonal: reach,
        roundoff: UNIT_ROUNDOFF,
        floor: ADMISSION_FLOOR * (reach / SESSION_BOX_DIAGONAL),
    }
}

/// The session-box door's own predicate, at the run's band: the draws'
/// stored points pass it ([`test_utils::admission::Admits`]).
fn admits(p: [f64; 3], radii: f64) -> bool {
    geom_brep::session_box::admits_stored(geom_core::Point3::new(p[0], p[1], p[2]), radii, band())
}

/// **A sketch segment clear of a circle** (`circle_foot_past_segment`):
/// the segment from `a` to `b` in the plane, the circle's centre's foot
/// `tc` along its chord line and the miss `min(tc, L − tc)`. The sketch's
/// corners: `a` at `p`, `b` at `q`, and the centre `c` along the second
/// direction from `a`, `l0` out. A segment that does not build at both
/// scalars reads nothing.
fn segment_circle<T: Decide>(d: &Draw) -> Option<Vec<T>> {
    let band = Band::linear(Tol::witness()).unwrap();
    let pt = |x: f64, y: f64| Point2::new(T::from_f64(x), T::from_f64(y));
    let (a, b) = (pt(d.p[0], d.p[1]), pt(d.q[0], d.q[1]));
    let c = pt(
        d.p[0] - d.b[0].abs() * d.lengths[0],
        d.p[1] - d.b[1].abs() * d.lengths[0],
    );
    let line = build_constructed_seg(a, b, Segment::Line, band).ok()?;
    let tc = line.chord_line().height(c);
    Some(vec![line.len, tc, circle_foot_miss(&line, tc)])
}

fn reads(d: &Draw) -> Vec<Reading> {
    match (segment_circle::<f64>(d), segment_circle::<Interval>(d)) {
        (Some(f), Some(i)) => f
            .into_iter()
            .zip(i)
            .map(|(value, e)| Reading {
                value,
                lo: e.lo(),
                hi: e.hi(),
            })
            .collect(),
        _ => Vec::new(),
    }
}

/// **The segment–circle family holds the floor at the diagonal**, read
/// by its site's own formulas on carriers the session-box door admits, at
/// the corners of its box and anywhere in it; it prints its worst reading
/// in `u·D`.
#[test]
fn the_segment_circle_family_holds_its_reading_within_the_floor_at_the_diagonal() {
    let f = floor();
    let tilt = one(1e-3, 2e2);
    let lengths = |rng: &mut test_utils::fuzz::Rng| [tilt(rng), 0.0, 0.0];
    // A segment's ends keep no radii; the circle's centre stands `l0` off
    // the first, and is a point of the box too.
    let radii = |[off, _, _]: [f64; 3]| [off, 0.0];
    family(
        &f,
        "segment_circle",
        Held::ToTheBudget,
        lengths,
        |rng, l| at_corners(&f, &admits, rng, l, radii(l)),
        reads,
    );
    family(
        &f,
        "segment_circle in the box",
        Held::ToTheBudget,
        up_to_the_box(lengths),
        |rng, l| in_the_box(&f, &admits, rng, l, radii(l)),
        reads,
    );
}

/// **The circle's foot miss reads its exact pose** at both scalars: along
/// a segment 13 long from (0, 0) to (5, 12), feet at 3, at 11 and at −2
/// miss by 3, 2 and −2. The family measures the two lanes' distance, which
/// a change made to the formula in both leaves alone. *Breaks if* the
/// site's formula moves (review 2's `+ tc · 1e-9`).
#[test]
fn the_circle_foot_miss_reads_its_exact_pose() {
    // sole-bounds: payload — a test's read of an exact pose's enclosure,
    // asserted equal to the closed form at both scalars, never a decision.
    fn lane<T: Decide + Bounds>() {
        let band = Band::linear(Tol::witness()).unwrap();
        let at = |x: f64, y: f64| Point2::new(T::from_f64(x), T::from_f64(y));
        let Ok(line) = build_constructed_seg(at(0.0, 0.0), at(5.0, 12.0), Segment::Line, band)
        else {
            panic!("the segment builds");
        };
        for (tc, want) in [(3.0, 3.0), (11.0, 2.0), (-2.0, -2.0)] {
            let got = circle_foot_miss(&line, T::from_f64(tc));
            assert!(
                got.lo() == want && got.hi() == want,
                "at {tc}: reads [{:e}, {:e}], the closed form {want}",
                got.lo(),
                got.hi()
            );
        }
    }
    lane::<f64>();
    lane::<Interval>();
}
