//! **A loft over a box is built and finished on the decisions its `f64`
//! witness takes** (ERROR-DESIGN E6): a `2 × 1` rectangle lofted `1` up
//! to its copy, straight and with the far section sheared, its width or
//! its height over a box.
//!
//! Plain `Interval` is read on the straight loft at the box of no width
//! alone. It cannot see that a value with width equals itself, so it
//! leaves a span's own end undecided against itself
//! (`pcurve_span_covered`) over any box, and beside an oblique side, whose
//! length rounding alone gives width. A drive's leaves run at
//! `Sym<Interval>`, where that is an identity, and E6 certifies none at
//! `Interval` alone.
#![allow(clippy::unwrap_used, clippy::expect_used, clippy::panic)]

use geom_core::k_stats::{Bracket, Recorded};
use geom_core::{Decide, Interval, ParamSymbol, Point2, Point3, Sym, SymBudget, Tol};
use profile::test_support::bulge_loop;
use profile::{Profile, SketchPlane};

/// What a build and its finish decided of the loft of width `w` and
/// height `h`, the far section's far side `shear` along, with nothing
/// left undecided. Sheared, one wall is twisted and stays a net, and its two
/// struts are held on it beside the planes; straight, every wall is a plane.
fn record<T: Decide + topo::AtRestPolicy>(what: &str, w: T, h: T, shear: f64) -> Recorded {
    let tol = Tol::witness();
    let (zero, one) = (T::zero(), T::one());
    let section = |z: T, shear: f64| {
        let corners = [
            (zero, zero),
            (w, zero),
            (w + T::from_f64(shear), one),
            (zero, one),
        ];
        let chain = corners.map(|(x, y)| (Point2::new(x, y), zero)).to_vec();
        Profile::new(
            SketchPlane::xy_at(Point3::new(zero, zero, z)),
            vec![bulge_loop(chain)],
        )
        .validate(tol)
        .expect("the section validates")
    };
    let sections = [section(zero, 0.0), section(h, shear)];
    let bracket = Bracket::open();
    let lofted = sweep::test_support::loft_profiles_construction(
        &sections,
        &sweep::LoftMatch::InOrder,
        1,
        tol,
    )
    .unwrap_or_else(|e| panic!("{what}: the loft builds: {e}"));
    let held: Vec<_> = lofted.one_wall_junctions.iter().map(|j| j.1).collect();
    let twisted = if shear == 0.0 { 0 } else { 2 };
    assert_eq!(
        held,
        vec![sweep::OneWall::BesidePlane; twisted],
        "{what}: held on one wall"
    );
    topo::finish(topo::Built::of(lofted.body), tol)
        .unwrap_or_else(|e| panic!("{what}: the loft finishes: {e}"));
    let recorded = bracket.finish();
    let undecided: Vec<_> = recorded.escalations.iter().map(|e| e.predicate()).collect();
    assert!(
        undecided.is_empty(),
        "{what}: left undecided: {undecided:?}"
    );
    recorded
}

/// Asserts `other` records what `f64` does, naming the first difference.
fn alike(what: &str, f64s: &Recorded, other: &Recorded) {
    let named = |r: &Recorded, k: usize| r.verdicts.get(k).map(|v| (v.predicate, v.sign));
    let n = f64s.verdicts.len().max(other.verdicts.len());
    let first = (0..n).find(|&k| f64s.verdicts.get(k) != other.verdicts.get(k));
    if let Some(k) = first {
        panic!(
            "{what}: the records part at {k}: f64 {:?}, the box {:?}",
            named(f64s, k),
            named(other, k)
        );
    }
}

/// The records of the loft whose width is `2 ± half`, or whose height is
/// `1 ± half` where `tall`, at `Sym<Interval>`, held to `f64`'s.
fn over_a_box(half: f64, shear: f64, tall: bool) {
    let at_f64 = record("f64", 2.0, 1.0, shear);
    let c = if tall { 1.0 } else { 2.0 };
    let budget = SymBudget {
        max_terms: 4096,
        max_degree: 32,
    };
    let what = format!("± {half:e}, shear {shear}, tall {tall}");
    let ((), _) = geom_core::sym::with_session(budget, || {
        let boxed: Sym<Interval> = Sym::param_over(
            ParamSymbol::new(test_utils::symbol_id("boxed_loft")),
            Interval::from_bounds(c - half, c + half),
            c - half,
            c + half,
        );
        let (w, h) = if tall {
            (Sym::from_f64(2.0), boxed)
        } else {
            (boxed, Sym::from_f64(1.0))
        };
        alike(&what, &at_f64, &record(&what, w, h, shear));
    });
}

use geom_core::Real as _;

/// **At the box of no width the lanes record `f64`'s vector**, `Interval`
/// on the straight loft and `Sym<Interval>` on the sheared one too. Red
/// where two nets' rows are compared value for value, or a chart's arm is
/// read only where every number is a point.
#[test]
fn at_no_width_the_lanes_record_what_f64_does() {
    let [w, h] = [2.0, 1.0].map(Interval::from_f64);
    let straight = record("f64", 2.0, 1.0, 0.0);
    alike("Interval", &straight, &record("Interval", w, h, 0.0));
    for shear in [0.0, 0.3] {
        over_a_box(0.0, shear, false);
    }
}

/// **Over a box the loft records what `f64` does**, from a sixteenth of
/// the tolerance to a centimeter, its width boxed or its height.
#[test]
fn over_a_box_the_loft_records_what_f64_does() {
    let eps = Tol::witness().eps();
    for (half, shear, tall) in [
        (eps / 16.0, 0.0, false),
        (eps / 16.0, 0.0, true),
        (1e-3, 0.3, false),
        (1e-2, 0.0, false),
        (1e-2, 0.3, false),
    ] {
        over_a_box(half, shear, tall);
    }
}
