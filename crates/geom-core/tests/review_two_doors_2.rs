//! **The named reads, each at the scalars its sentence names**
//! (`geom_core::scalar_map::Reads`, the review of PR 9104): the lanes'
//! bracket read, the certified points and the three `f64` shadows, read
//! through a record's map as a caller reads them.

#![allow(clippy::unwrap_used, clippy::expect_used, clippy::float_cmp)]

use geom_core::scalar_map::{Included, MapScalar, Reads};
use geom_core::{Bounds, CertifiedEnclosure, Dual64, Interval, Point3, Real};
use geom_core::test_support::RawEnds as _;

/// Signed zeros, a non-dyadic fraction, a subnormal and the largest.
const EDGES: [f64; 6] = [0.0, -0.0, 0.1, -2.5, f64::MIN_POSITIVE / 4.0, f64::MAX];

fn ends(x: Interval) -> (u64, u64) {
    (x.lo().to_bits(), x.hi().to_bits())
}

/// A value whose computation left its domain: sound ends, no certificate.
fn uncertified() -> Interval {
    Interval::from_bounds(-1.0, 4.0).sqrt()
}

/// **At `f64` the bracket read is the inclusion, and at `Interval` the
/// value itself**: every stored number its own point with both ends its
/// bits, a wide bracket its two ends, an uncertified one its ends still
/// and not certified. Red with the read moving an end, deciding a
/// bracket to one of its points, or the `f64` read parting from
/// `included`.
#[test]
fn the_bracket_read_is_the_inclusion_at_f64_and_the_value_at_interval() {
    for x in EDGES {
        let read = x.bracket_read();
        assert_eq!(ends(read), (x.to_bits(), x.to_bits()), "f64 {x:e}");
        assert!(read.is_certified(), "a finite f64's point certifies");
        let p = Point3::new(x, -x, x);
        let (by_read, by_inclusion) = (p.read_brackets(), p.included::<Interval>());
        for (a, b) in [
            (by_read.x, by_inclusion.x),
            (by_read.y, by_inclusion.y),
            (by_read.z, by_inclusion.z),
        ] {
            assert_eq!(ends(a), ends(b), "the read at f64 is the inclusion: {x:e}");
            assert_eq!(a.is_certified(), b.is_certified());
        }
    }
    let wide = Interval::from_bounds(-1.0, 2.0);
    assert_eq!(
        ends(wide.bracket_read()),
        ends(wide),
        "a straddling bracket keeps both ends"
    );
    assert!(wide.bracket_read().is_certified());
    let refused = uncertified();
    assert!(!refused.is_certified(), "the fixture is uncertified");
    assert_eq!(
        ends(refused.bracket_read()),
        ends(refused),
        "its ends are read"
    );
    assert!(
        !refused.bracket_read().is_certified(),
        "and no certificate is minted for it"
    );
}

/// **`read_brackets_whole` answers only where every bracket certifies**,
/// and `read_brackets` reads the record either way. Red with the whole
/// read answering over an uncertified or poisoned number, or refusing a
/// wide certified one.
#[test]
fn a_whole_bracket_read_refuses_one_uncertified_number() {
    let wide = Interval::from_bounds(0.25, 2.0);
    let whole = Point3::new(wide, Interval::from_f64(1.0), wide);
    let read = whole
        .read_brackets_whole()
        .expect("every bracket certifies");
    assert_eq!(ends(read.x), ends(wide));
    for (name, bad) in [
        ("uncertified", uncertified()),
        ("poison", Interval::from_f64(f64::NAN)),
    ] {
        let holed = Point3::new(wide, bad, wide);
        assert!(
            holed.read_brackets_whole().is_none(),
            "{name}: one bracket does not certify"
        );
        let read = holed.read_brackets();
        assert_eq!(
            ends(read.x),
            ends(wide),
            "{name}: the other brackets are read"
        );
        assert!(
            !read.y.is_certified(),
            "{name}: and that one is read uncertified"
        );
    }
    assert!(
        Point3::new(1.0, f64::NAN, 2.0)
            .read_brackets_whole()
            .is_none(),
        "a NaN at f64 has no certified bracket"
    );
    assert!(Point3::new(1.0, -0.0, 2.0).read_brackets_whole().is_some());
}

/// **A certified point is a bracket whose two ends are one number**: a
/// point reads as itself, and a wide, an uncertified or a poisoned value
/// reads NaN and makes the whole read `None`. Red with a wide bracket
/// answered by an end or its middle, or an uncertified point answered.
#[test]
fn a_certified_point_is_read_only_off_a_certified_point_bracket() {
    let point = Interval::from_f64(0.1);
    let all = Point3::new(
        point,
        Interval::from_f64(-0.0),
        Interval::from_f64(f64::MAX),
    );
    let read = all.certified_points_whole().expect("three points");
    assert_eq!(
        [read.x, read.y, read.z].map(f64::to_bits),
        [0.1, -0.0, f64::MAX].map(f64::to_bits)
    );
    let trv_point = Interval::from_bounds(-1.0, -1.0).sqrt();
    for (name, bad) in [
        ("wide", Interval::from_bounds(0.25, 2.0)),
        ("uncertified", uncertified()),
        ("an uncertified point", trv_point),
        ("poison", Interval::from_f64(f64::INFINITY)),
    ] {
        let holed = Point3::new(point, bad, point);
        assert!(holed.certified_points_whole().is_none(), "{name}");
        let read = holed.certified_points();
        assert_eq!(
            read.x.to_bits(),
            0.1f64.to_bits(),
            "{name}: the points are read"
        );
        assert!(read.y.is_nan(), "{name}: reads NaN, got {}", read.y);
    }
    let at_f64 = Point3::new(1.0, f64::NAN, -0.0);
    assert!(
        at_f64.certified_points_whole().is_none(),
        "a NaN f64 has no point"
    );
    assert_eq!(at_f64.certified_points().z.to_bits(), (-0.0f64).to_bits());
}

/// **The three `f64` shadows read what their names state**: a bracket's
/// lower end, its middle, and its point value (NaN where it is wide).
/// Red with any of the three answered by another's rule.
#[test]
fn the_f64_shadows_read_the_end_the_middle_and_the_point() {
    let p = Point3::new(
        Interval::from_bounds(0.25, 2.0),
        Interval::from_f64(-0.0),
        Interval::from_bounds(-3.0, 1.0),
    );
    let (lo, mid, point) = (p.lower_ends(), p.bracket_middles(), p.point_values());
    assert_eq!((lo.x, lo.z), (0.25, -3.0), "lower ends");
    assert_eq!(
        lo.y.to_bits(),
        (-0.0f64).to_bits(),
        "a point's lower end is its bits"
    );
    assert_eq!((mid.x, mid.z), (1.125, -1.0), "middles");
    assert!(
        point.x.is_nan() && point.z.is_nan(),
        "a wide value has no point value"
    );
    assert_eq!(
        point.y.to_bits(),
        (-0.0f64).to_bits(),
        "a point's value is its bits"
    );
    let at_f64 = Point3::new(0.1, -0.0, f64::MAX);
    for read in [at_f64.lower_ends(), at_f64.point_values()] {
        assert_eq!(
            [read.x, read.y, read.z].map(f64::to_bits),
            [0.1, -0.0, f64::MAX].map(f64::to_bits),
            "at f64 the lower ends and the point values are the record's bits"
        );
    }
    // A point's middle is the point as a number; `-0`'s is `+0`
    // (`geom_core::param::bracket_mid`), so it is compared as one.
    let mid = at_f64.bracket_middles();
    assert_eq!(
        [mid.x, mid.y, mid.z],
        [0.1, 0.0, f64::MAX],
        "at f64 the middles"
    );
}

/// **A dual record's shadows are its value parts**: its `point_values`
/// agree with its projection bit for bit and its `bracket_middles` as
/// numbers, so a shadow of a dual record carries no tangent into what it
/// places. Red with a shadow reading a tangent.
#[test]
fn a_dual_records_shadows_are_its_projection() {
    let d = |v: f64, t: f64| Dual64::new(v, t);
    let p = Point3::new(d(0.1, 7.0), d(-0.0, -3.0), d(f64::MAX, 1.0));
    let projected = p.projected();
    let read = p.point_values();
    assert_eq!(
        [read.x, read.y, read.z].map(f64::to_bits),
        [projected.x, projected.y, projected.z].map(f64::to_bits),
        "the point values are the value parts, bit for bit"
    );
    let mid = p.bracket_middles();
    assert_eq!(
        [mid.x, mid.y, mid.z],
        [projected.x, projected.y, projected.z],
        "the middles are the value parts as numbers"
    );
    assert_eq!(
        projected.x.to_bits(),
        d(0.1, 7.0).without_tangent().to_bits()
    );
}
