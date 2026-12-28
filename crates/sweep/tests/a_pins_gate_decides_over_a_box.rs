//! **A round pin's gate leaves nothing undecided over a box on its
//! radius and its height** (`topo`'s census): a pin of two half circles,
//! as a document's circle is swept, finished, slid and gathered beside a
//! cube its seam runs through. Every member of the box is the same
//! assembly. Each row is red where a rim's two halves are compared as
//! ellipses: that comparison divides, and holds the radius's box to second
//! order.
#![allow(clippy::unwrap_used, clippy::expect_used, clippy::panic)]

use std::sync::Arc;

use geom_core::k_stats::{Bracket, Escalation};
use geom_core::{
    Arc2, Interval, ParamSymbol, Point2, Real, RigidMotion, Sym, SymBudget, Tol, Vec3,
};
use profile::{Profile, ProfileLoop, RawLoop, Segment, SketchPlane};
use sweep::{ExtrudeSide, Extrusion, extrude};
use topo::{AtRestBody, FinishedBody, Isometry};

type Boxed = Sym<Interval>;

fn tol() -> Tol {
    Tol::witness()
}

fn f(x: f64) -> Boxed {
    Boxed::from_f64(x)
}

fn boxed(name: &str, at: f64, half: f64) -> Boxed {
    let (lo, hi) = (at - half, at + half);
    Boxed::param_over(
        ParamSymbol::new(test_utils::symbol_id(name)),
        Interval::from_bounds(lo, hi),
        lo,
        hi,
    )
}

fn swept(outline: ProfileLoop<Boxed>, depth: Boxed) -> Arc<AtRestBody<Boxed>> {
    let profile = Profile::new(SketchPlane::<Boxed>::xy(), vec![outline])
        .validate(tol())
        .expect("the profile validates over the box");
    let depth = Extrusion::straight(depth, ExtrudeSide::Along);
    let leaf = extrude(&profile, depth, tol()).expect("it extrudes").body;
    topo::take::<Boxed>(&Arc::new(leaf), tol()).expect("it finishes in its own frame")
}

/// What the gate of a pin and, where `cube` gives one, a cube at that
/// corner leaves undecided, by predicate; `Err` where the gate refuses.
fn undecided(
    (radius, height): (Boxed, Boxed),
    cube: Option<[Boxed; 3]>,
) -> Result<Vec<geom_core::Predicate>, String> {
    let half = Segment::Arc(Arc2 {
        centre: Point2::new(f(0.0), f(0.0)),
        radius,
        sweep: Boxed::pi(),
    });
    let rim = RawLoop::new([
        (Point2::new(radius, f(0.0)), half),
        (Point2::new(-radius, f(0.0)), half),
    ]);
    let moved = |body: &AtRestBody<Boxed>, [x, y, z]: [Boxed; 3]| {
        let by = RigidMotion::translation(Vec3::new(x, y, z)).unwrap();
        FinishedBody::moved_by(body, &Isometry::Proper(by), tol()).expect("it moves")
    };
    let mut assembled = topo::Assembled::<Boxed>::new();
    let pin = moved(&swept(rim, height), [f(0.2), f(-0.1), f(0.4)]);
    assembled.graft_finished(&pin, None, tol()).unwrap();
    if let Some(corner_at) = cube {
        let corner = |x: f64, y: f64| (Point2::new(f(x), f(y)), Segment::Line);
        let square = RawLoop::new([
            corner(0.0, 0.0),
            corner(1.0, 0.0),
            corner(1.0, 1.0),
            corner(0.0, 1.0),
        ]);
        let cube = moved(&swept(square, f(1.0)), corner_at);
        assembled.graft_finished(&cube, None, tol()).unwrap();
    }
    let bracket = Bracket::open();
    let leaf = <Boxed as topo::AtRestPolicy>::leaf_assembled(assembled, tol())
        .map_err(|e| format!("{e}"))?
        .into_leaf();
    topo::take::<Boxed>(&leaf, tol()).map_err(|e| format!("{e}"))?;
    let left = bracket.finish().escalations;
    Ok(left.iter().map(Escalation::predicate).collect())
}

fn in_session<R>(read: impl FnOnce() -> R) -> R {
    let budget = SymBudget {
        max_terms: 4096,
        max_degree: 128,
    };
    geom_core::sym::with_session(budget, read).0
}

/// The pin alone: its two rims are each one circle in two halves.
#[test]
fn a_pin_alone_over_a_box_on_its_radius() {
    for half in [1e-4, 1e-3] {
        let left = in_session(|| undecided((boxed("pin_radius", 0.5, half), f(2.0)), None));
        assert_eq!(left, Ok(vec![]), "± {half:e}");
    }
}

/// The pin's seam runs up through a cube's floor and lid.
#[test]
fn a_pin_through_a_cube_over_a_box_on_its_radius_and_height() {
    let left = in_session(|| {
        let pin = (
            boxed("pin_radius", 0.5, 1e-4),
            boxed("pin_height", 2.0, 1e-4),
        );
        undecided(pin, Some([f(0.5), f(-0.55), f(0.9)]))
    });
    assert_eq!(left, Ok(vec![]));
}

/// **An assembly whose cells change inside the box is still not decided**:
/// a cube's edge along the pin's seam at the nominal radius, clear of the
/// pin at a smaller one and inside it at a larger. The seam's ends off the
/// cube's face and the gap of the two bodies' faces are undecided. Whether
/// the pin's own two half circles are one curve is not in question, and is
/// decided.
#[test]
fn a_pin_that_meets_a_cubes_edge_inside_the_box_is_left_undecided() {
    // Pinned red since PR 10503 changed what a search records of a pair:
    // the gap of the two bodies' faces is decided over the box, where the
    // row wants it left undecided
    // (`work/attempts/the-pins-gate-decides-the-bodies-gap-over-the-box-since-pr-10503.md`).
    test_utils::pinned_red::row(
        geom_core::Tol::witness().eps(),
        &test_utils::pinned_red::every_row(),
        "a pin that meets a cubes edge inside the box is left undecided",
        &["topo::SeparatingRead::Gap was decided"],
        a_pin_that_meets_a_cubes_edge_inside_the_box_is_left_undecided_row,
    );
}

/// The row [`a_pin_that_meets_a_cubes_edge_inside_the_box_is_left_undecided`] runs, under its pin.
fn a_pin_that_meets_a_cubes_edge_inside_the_box_is_left_undecided_row() {
    let left = in_session(|| {
        let pin = (boxed("pin_radius", 0.5, 1e-4), f(2.0));
        undecided(pin, Some([f(0.7), f(-0.1), f(0.9)]))
    });
    let left = left.expect("the gate answers, its readings left undecided");
    for contact in [
        topo::CensusRead::EdgeFace.erased(),
        topo::SeparatingRead::Gap.erased(),
    ] {
        assert!(left.contains(&contact), "{contact} was decided: {left:?}");
    }
    assert!(
        !left.contains(&geom_brep::EdgePairPose::OneCurve.erased()),
        "{left:?}"
    );
}
