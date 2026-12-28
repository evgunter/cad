//! **A cone's seam that runs parallel to a generator of the other solid's
//! cone** (`geom_brep`'s `line_quadric::ConeRun`): the ruling crosses that
//! double cone at one point, or stands beside it, and either way the bodies
//! build. Two cones of one slope about one axis are the common way to it: a
//! wall of one thickness that flares, cut or put together again, and the two
//! sides of a symmetric V.
//!
//! Each volume is the frusta's own, or the halves' sum.

#![allow(clippy::unwrap_used, clippy::panic)]

use core::f64::consts::PI;

use geom_core::k_stats::{Bracket, Verdict};
use geom_core::sym::with_session;
use geom_core::{
    Affine3, Bounds, Decide, Interval, ParamSymbol, Point2, Point3, Sym, SymBudget, Tol, Vec3,
};
use sweep::Revolution;
use sweep::test_support::{brick, finished, revolved_about_y, revolved_about_y_at};
use topo::{AtRestBody, BooleanError, BooleanResult, intersect, subtract, union};

type Fin = AtRestBody<f64>;
type Run = Result<BooleanResult<f64>, BooleanError>;

fn tol() -> Tol {
    Tol::witness()
}

/// The full turn about `y` of a `(radius, height)` outline.
fn turned(outline: &[(f64, f64)]) -> Fin {
    let at = |&(x, y): &(f64, f64)| (Point2::new(x, y), 0.0);
    let body = revolved_about_y(outline.iter().map(at).collect(), Revolution::Full, tol());
    finished("a turned body", body, tol())
}

fn block(x: (f64, f64), y: (f64, f64), z: (f64, f64)) -> Fin {
    finished("a block", brick::<f64>(x, y, z, tol()), tol())
}

fn moved(body: &Fin, by: &Affine3<f64>) -> Fin {
    let by = geom_core::test_support::rigid(by, tol());
    finished("moved", topo::transform_rigid(body, &by).unwrap(), tol())
}

/// `run` is a body of `solids` solids at `volume`, through tier 3. One of a
/// single solid passes tier 3′ on its records.
fn builds(what: &str, run: Run, (solids, volume): (usize, f64)) -> Fin {
    let Ok(BooleanResult::Body(made)) = run else {
        panic!("{what}: {:?}", run.map(drop));
    };
    let body = &made.body;
    assert_eq!(body.solids().count(), solids, "{what}: its solids");
    assert_eq!(topo::validate_geometric(body, tol()), Ok(()), "{what}");
    if solids == 1 {
        let gate = topo::validate_pseudomanifold(body, made.contacts(), tol());
        assert_eq!(gate, Ok(()), "{what}");
    }
    let got = topo::test_support::pinned_volume(what, body, tol()).volume;
    assert!((got - volume).abs() < 1e-9 * volume, "{what}: {got}");
    made.body
}

/// The volume between a cone's two level discs, `h` apart.
fn frustum(a: f64, b: f64, h: f64) -> f64 {
    PI * h / 3.0 * (a * a + a * b + b * b)
}

/// The V-ring from below whose tip runs round the circle of radius 1 in the
/// plane `y = 1`, its foot at `y = −1/2` reaching `within` and `without` it.
fn v_ring(within: f64, without: f64) -> Fin {
    let ring = turned(&[(1.0, 1.0), (1.0 - within, -0.5), (1.0 + without, -0.5)]);
    let turn = Affine3::rotation_about_axis(Point3::origin(), Vec3::unit_y(), 0.3);
    moved(&ring, &turn)
}

/// **A body whose two solids touch along a circle is cut again**: a plate less
/// a V-ring, a disc free in it, and then less a box over the disc, met with one
/// inside it, and less either half. With a symmetric V the disc's seam is
/// parallel to a generator of the plate's cone, which it meets at the circle
/// alone; with a leaning one it is not, and the answers are the same. With a
/// square hole in the plate beside the disc too.
///
/// Red where a parallel line has no root: `SolidsOverlap` from every one.
#[test]
fn a_disc_that_a_symmetric_ring_cut_free_is_cut_again() {
    let far = 9.0;
    let deep = (-1.0, 3.0);
    for (within, without) in [(0.15, 0.15), (0.15, 0.2)] {
        // The disc above y = 0, and the hole left about it.
        let foot = |by: f64| by / 1.5;
        let disc = frustum(1.0 - foot(within), 1.0, 1.0);
        let gone = frustum(1.0 + foot(without), 1.0, 1.0);
        for bored in [false, true] {
            let what = format!("a ring {within} within and {without} without, bored {bored}");
            let mut plate = block((-2.0, 2.0), (0.0, 1.0), (-2.0, 2.0));
            let mut hole = 0.0;
            if bored {
                let bit = block((-1.7, -1.5), deep, (-1.7, -1.5));
                hole = 0.04;
                plate = builds(&what, subtract(&plate, &bit, tol()), (1, 16.0 - hole));
            }
            let whole = 16.0 - hole - gone + disc;
            let cut = subtract(&plate, &v_ring(within, without), tol());
            let two = builds(&what, cut, (2, whole));
            let over = block((-1.2, 1.2), deep, (-1.2, 1.2));
            let inside = block((-0.4, 0.4), deep, (-0.4, 0.4));
            let right = block((0.0, far), deep, (-far, far));
            let left = block((-far, 0.0), deep, (-far, far));
            let named = |then: &str| format!("{what}, {then}");
            builds(
                &named("less a box over the disc"),
                subtract(&two, &over, tol()),
                (1, 16.0 - hole - 5.76),
            );
            builds(
                &named("met with a box in the disc"),
                intersect(&two, &inside, tol()),
                (1, 0.64),
            );
            let half = (whole + hole) / 2.0;
            builds(
                &named("less its right half"),
                subtract(&two, &right, tol()),
                (2, half - hole),
            );
            builds(
                &named("less its left half"),
                subtract(&two, &left, tol()),
                (2, half),
            );
        }
    }
}

/// **A funnel of one wall thickness is cut from its solid**: a frustum and a
/// coaxial one of its slope, `0.2` further in and past both its ends, whose
/// surfaces do not meet. All three ops in both orders, the seams in one plane
/// and turned apart.
#[test]
fn a_funnel_of_one_thickness_builds_in_every_op() {
    let outside = turned(&[(0.0, 0.0), (2.0, 0.0), (1.0, 2.0), (0.0, 2.0)]);
    let inside = turned(&[(0.0, -1.0), (2.3, -1.0), (0.3, 3.0), (0.0, 3.0)]);
    let (out, within) = (frustum(2.0, 1.0, 2.0), frustum(2.3, 0.3, 4.0));
    let both = frustum(1.8, 0.8, 2.0);
    for by in [0.0, 0.7] {
        let turn = Affine3::rotation_about_axis(Point3::origin(), Vec3::unit_y(), by);
        let inside = moved(&inside, &turn);
        for (order, a, b, own) in [
            ("the funnel", &outside, &inside, (1, out)),
            ("its plug", &inside, &outside, (2, within)),
        ] {
            let what = format!("{order}, turned {by}");
            builds(&what, union(a, b, tol()), (1, out + within - both));
            builds(&what, intersect(a, b, tol()), (1, both));
            builds(&what, subtract(a, b, tol()), (own.0, own.1 - both));
        }
    }
}

/// The verdicts of the funnel cut with its outside wider by `by`.
fn funnel_wider<T: topo::AtRestPolicy + Decide + Bounds>(by: T) -> Vec<Verdict> {
    let k = T::from_f64;
    let solid = |outline: [(T, T); 4]| {
        let at = |(x, y): (T, T)| (Point2::new(x, y), T::zero());
        let outline = outline.into_iter().map(at).collect();
        let body = revolved_about_y_at::<T>(outline, Revolution::Full, tol());
        finished("a turned body", body, tol())
    };
    let outside = solid([
        (T::zero(), T::zero()),
        (k(2.0) + by, T::zero()),
        (k(1.0) + by, k(2.0)),
        (T::zero(), k(2.0)),
    ]);
    let inside = solid([
        (T::zero(), k(-1.0)),
        (k(2.3), k(-1.0)),
        (k(0.3), k(3.0)),
        (T::zero(), k(3.0)),
    ]);
    let bracket = Bracket::open();
    let cut = subtract(&outside, &inside, tol());
    let log = bracket.finish();
    assert!(
        matches!(cut, Ok(BooleanResult::Body(_))),
        "{:?}",
        cut.map(drop)
    );
    assert!(log.escalations.is_empty(), "{:?}", log.escalations);
    log.verdicts
}

/// **A funnel certifies over a box of its radius with its members' record**: the
/// ruling is parallel to the other cone's generator at every member, and the
/// lead of its quadratic is a zero that the box does not decide by value.
#[test]
fn a_funnel_of_a_boxed_radius_records_as_its_members() {
    // Some readings are off by the width's square, which has to stay under the band.
    let half = 1e-6 * (tol().eps() / 1e-9).sqrt().min(1.0);
    let budget = SymBudget {
        max_terms: 4096,
        max_degree: 128,
    };
    let (over, _) = with_session(budget, || {
        let by = ParamSymbol::new(test_utils::symbol_id("funnel_radius"));
        let range = Interval::from_bounds(-half, half);
        funnel_wider(Sym::param_over(by, range, -half, half))
    });
    for by in [-half, 0.0, half] {
        let member = funnel_wider(by);
        let parts = member.iter().zip(&over).position(|(a, b)| a != b);
        assert!(
            parts.is_none() && member.len() == over.len(),
            "wider by {by:e}: {} verdicts against {}, apart at {parts:?}",
            member.len(),
            over.len()
        );
    }
}

/// The tapered tube of one wall thickness: `(radius, height)`.
const TUBE: [(f64, f64); 4] = [(0.2, 0.0), (0.3, 0.0), (0.48, 0.6), (0.38, 0.6)];

/// **A tapered tube cut in two unites again**, level and at a slant, the seam
/// of one half's bore parallel to the other half's outside; and so do two
/// sections drawn apart and stacked.
#[test]
fn a_tapered_tube_cut_in_two_unites_again() {
    let tube = turned(&TUBE);
    let whole = frustum(0.3, 0.48, 0.6) - frustum(0.2, 0.38, 0.6);
    let above = block((-5.0, 5.0), (0.3, 5.0), (-5.0, 5.0));
    let mid = Point3::new(0.0, 0.3, 0.0);
    for tilt in [0.0, 0.05, 0.3, 0.6, 0.9, 1.2] {
        let above = moved(
            &above,
            &Affine3::rotation_about_axis(mid, Vec3::unit_z(), tilt),
        );
        let half = |run: Run| {
            let Ok(BooleanResult::Body(made)) = run else {
                panic!("cut at {tilt}: {:?}", run.map(drop));
            };
            made.body
        };
        let lower = half(subtract(&tube, &above, tol()));
        let upper = half(intersect(&tube, &above, tol()));
        let what = format!("cut at {tilt}");
        builds(&what, union(&lower, &upper, tol()), (1, whole));
        builds(&what, union(&upper, &lower, tol()), (1, whole));
    }
    let lower = turned(&[(0.2, 0.0), (0.3, 0.0), (0.39, 0.3), (0.29, 0.3)]);
    let upper = turned(&[(0.29, 0.3), (0.39, 0.3), (0.48, 0.6), (0.38, 0.6)]);
    let below = frustum(0.3, 0.39, 0.3) - frustum(0.2, 0.29, 0.3);
    builds("stacked", union(&lower, &upper, tol()), (1, whole));
    builds("stacked", union(&upper, &lower, tol()), (1, whole));
    builds(
        "the lower less",
        subtract(&lower, &upper, tol()),
        (1, below),
    );
    let shared = intersect(&lower, &upper, tol());
    assert!(matches!(shared, Ok(BooleanResult::Empty)), "{shared:?}");
}

/// **A bar sunk a little into the wall of a slightly tapered shaft is not read
/// apart from it**: a level square bar laid across the shaft, one corner edge
/// inside the wall at its middle and both its ends outside, by 16 to 10,000 zeros
/// of the band, by tapers from a ten-thousandth to a millionth, whose apexes stand
/// up to thousands of kilometres off. The two overlap, so a union is one solid, a
/// meet is not empty and neither is cut whole: each operation gives that, or
/// refuses.
///
/// Red where the edge is read against the cone off its distance from the apex.
#[test]
fn a_bar_sunk_in_a_slightly_tapered_shaft_is_not_apart_from_it() {
    let eps = tol().eps();
    let mut poses = vec![(2.4e-5, 2.848, 16.5)];
    for taper in [3e-4, 1e-4, 1e-5, 3e-6, 1e-6] {
        for radius in [0.7, 1.31, 2.848] {
            poses.extend([16.0, 160.0, 2500.0].map(|deep| (taper, radius, deep)));
        }
    }
    let mut asked = 0;
    for (taper, radius, deep) in poses {
        let outline = [(0.0, 0.0), (radius, 0.0), (radius - taper, 1.0), (0.0, 1.0)];
        // At the least ε the narrowest are no body: a rim is off its own cone.
        let Ok(shaft) = std::panic::catch_unwind(|| turned(&outline)) else {
            continue;
        };
        let bar = block((0.0, 0.2), (0.0, 0.2), (-0.3, 0.3));
        let at = Vec3::new(radius - taper / 2.0 - deep * eps, 0.5, 0.0);
        let lean = Affine3::rotation_about_axis(
            Point3::origin(),
            Vec3::unit_z(),
            -core::f64::consts::FRAC_PI_4,
        );
        for about in [0.3, 2.1, 4.4] {
            let turn = Affine3::rotation_about_axis(Point3::origin(), Vec3::unit_y(), about);
            let bar = moved(&bar, &(turn * Affine3::translation(at) * lean));
            let what =
                format!("taper {taper:e}, radius {radius}, {deep} zeros deep, turned {about}");
            for (a, b) in [(&shaft, &bar), (&bar, &shaft)] {
                asked += 1;
                if let Ok(BooleanResult::Body(made)) = union(a, b, tol()) {
                    assert_eq!(made.body.solids().count(), 1, "{what}: united");
                }
                assert!(
                    !matches!(intersect(a, b, tol()), Ok(BooleanResult::Empty)),
                    "{what}: met"
                );
                if let Ok(BooleanResult::Body(made)) = subtract(a, b, tol()) {
                    assert_ne!(made.body.faces().count(), a.faces().count(), "{what}: cut");
                }
            }
        }
    }
    assert!(asked > 30, "{asked} poses");
}
