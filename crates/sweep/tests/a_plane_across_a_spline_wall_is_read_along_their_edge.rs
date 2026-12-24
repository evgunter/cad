//! **A plane that cuts a spline wall is read as holding their edge along the
//! wall's own image of it** (`topo::injective`'s `wall_row`): the pair is
//! asked alone, as two windows, since the bodies' other pairs are not all
//! read yet.

#![allow(clippy::unwrap_used, clippy::expect_used, clippy::panic)]

use std::collections::BTreeSet;

use geom_core::{Affine3, Band, Point2, Point3, Tol, Vec3};
use profile::{ProfileLoop, RawLoop as _, SketchPlane};
use topo::clearance::{
    BoundVerdict, Budgets, ClearanceBound, DEFAULT_MAX_CELL_DEPTH, EngineRefusal, SharedCell, Side,
    StrangerPart, Sweep, Which,
};
use topo::{AtRestBody, Body, EdgeKey, FaceKey, FinishedBody as _, LoopBoundary};

/// Four square sections a metre apart, swayed `0.3` to either side of the
/// `z` axis in turn: four spline walls, the two across `x` swaying with
/// their corner edges.
fn swaying_loft(tol: Tol) -> AtRestBody<f64> {
    let square = |dx: f64| {
        let corners = [(-1.0, -1.0), (1.0, -1.0), (1.0, 1.0), (-1.0, 1.0)];
        ProfileLoop::<f64>::polygon(corners.map(|(x, y)| Point2::new(dx + x, y)))
    };
    let sections = [-0.3, 0.3, -0.3, 0.3].map(|dx| vec![square(dx)]);
    let places = [0.0, 1.0, 2.0, 3.0].map(|z| SketchPlane::xy_at(Point3::new(0.0, 0.0, z)));
    sweep::loft_body::<f64>(&sections, &places, 2, tol)
        .expect("the sections loft")
        .body
}

fn edges_of(body: &Body<f64>, f: FaceKey) -> BTreeSet<EdgeKey> {
    let face = body.face(f).unwrap();
    face.loops()
        .flat_map(|(l, _, _)| match body.get_loop(l).unwrap().boundary {
            LoopBoundary::Empty { .. } => Vec::new(),
            LoopBoundary::Cycle { first } => body.loop_cycle(first).unwrap(),
        })
        .map(|he| body.get_half_edge(he).unwrap().edge)
        .collect()
}

/// **Refused for the rest of an edge that leaves the shared cut at its corner**,
/// the bracket of its distance from the wall astride the band's edge.
///
/// The edge itself leaves the wall at 45°: measured on the stored curves its
/// distance is 0.707 of its length, so it is past the band `2·10⁻¹¹` along and
/// goes on. Its rest is asked from where its head was last shown within `11 ε`,
/// and is owed `10 ε`. The edge is a spline of some 1,650 control points, whose
/// distance is bracketed `4.4·10⁻¹²` wide there, three times the ε between the
/// two
/// (`work/embed/a-rests-head-on-a-finely-fitted-spline-stops-inside-the-band.md`).
fn by_an_edges_rest<W>(verdict: &BoundVerdict<W>, band: Band) -> bool {
    let BoundVerdict::Refused(
        EngineRefusal::BracketBudget {
            predicate,
            near: Some(near),
            ..
        }
        | EngineRefusal::BandGap {
            predicate,
            near: Some(near),
            ..
        },
    ) = verdict
    else {
        return false;
    };
    let (lo, hi) = near.length;
    predicate.name() == "topo::ClearanceRead::SelfGap"
        && matches!(near.shared, SharedCell::Edge(_))
        && matches!(near.stranger, StrangerPart::Rest(_))
        && band.zero() < lo
        && lo < band.escalate()
        && band.escalate() < hi
}

/// The loft united with a block whose face lies in `x = 1`, as built and
/// turned, and each of the loft's walls that face `across` (0 for `x`, 1 for
/// `y`) with the plane face it shares an edge with.
fn united(across: usize) -> ([AtRestBody<f64>; 2], Vec<(FaceKey, FaceKey)>) {
    let tol = Tol::witness();
    let block = sweep::test_support::brick::<f64>((1.0, 3.0), (-3.0, 3.0), (-0.5, 3.5), tol);
    let block = topo::finish(topo::Built::of(block), tol).expect("the block finishes");
    let union = topo::union(&swaying_loft(tol), &block, tol).expect("the union builds");
    let body = union.body().expect("a body").body.clone();
    let faces = |spline: bool| -> Vec<FaceKey> {
        body.faces()
            .map(|(k, _)| k)
            .filter(|&f| match body.face_surface(f) {
                Ok(surface @ geom::Surface::Nurbs(_)) => {
                    let jet = surface.jet(0.5, 0.5);
                    let n = jet.du.cross(jet.dv);
                    spline && [n.x, n.y][across].abs() > 1.0
                }
                Ok(geom::Surface::Plane { frame }) => {
                    !spline && frame.axis().x.abs() > 0.5 && frame.origin().x == 1.0
                }
                _ => false,
            })
            .collect()
    };
    let pairs: Vec<(FaceKey, FaceKey)> = faces(true)
        .into_iter()
        .flat_map(|wall| faces(false).into_iter().map(move |plane| (wall, plane)))
        .filter(|&(wall, plane)| !edges_of(&body, wall).is_disjoint(&edges_of(&body, plane)))
        .collect();
    assert_eq!(pairs.len(), 2, "two walls meet the plane");
    let axis = Vec3::new(1.0, 2.0, 3.0) * (1.0 / 14.0_f64.sqrt());
    let turned = Affine3::rotation_about_axis(Point3::origin(), axis, 0.7);
    let turned = body
        .moved(&geom_core::test_support::rigid(&turned, tol), tol)
        .expect("turns");
    ([body, turned], pairs)
}

/// Every pair of [`united`]'s asked alone, each in both poses, holds, its cells in
/// fewer than `most` splits.
fn holds_with_the_plane(across: usize, most: usize) {
    let (bodies, pairs) = united(across);
    let sweep = Sweep {
        bound: ClearanceBound::StrictlyPositive,
        band: Band::linear(Tol::witness()).expect("a band"),
        budgets: Budgets {
            max_cell_depth: DEFAULT_MAX_CELL_DEPTH,
            max_cell_pairs: 4_096,
        },
    };
    for (pose, body) in ["as built", "turned"].into_iter().zip(&bodies) {
        let geometric = body.geometric();
        let window = |f, which| Side::windows_of(&geometric, vec![f], which).expect("a window");
        for &(wall, plane) in &pairs {
            let r = sweep.run(
                &window(wall, Which::First),
                &window(plane, Which::Second),
                true,
                |_| Err::<(), _>("no witness confirmed".to_owned()),
            );
            let asked = format!("{pose}: {wall:?} and {plane:?}");
            // This row's own reading: every cell clears. Refused `Departure`, a
            // cell does not.
            let cells = &r.receipt;
            assert_eq!(
                (cells.violated, cells.refused),
                (0, 0),
                "{asked}: {cells:?}"
            );
            assert_eq!(cells.discharged, cells.splits + 1, "{asked}: {cells:?}");
            assert!(cells.splits < most, "{asked}: {cells:?}");
            let least =
                test_utils::kernel_limit::at_row(Tol::witness().eps(), &[test_utils::least_eps()]);
            assert!(
                matches!(r.verdict, BoundVerdict::Holds)
                    || (least && by_an_edges_rest(&r.verdict, sweep.band)),
                "{asked} hold: {:?}",
                r.verdict
            );
        }
    }
}

/// **A spline wall that sways through a plane holds with it at their cut's
/// corners**: the two walls across `x`. The cut is a straight line across the
/// wall, and at its ends, where the loft's corner edges cross the plane, the
/// plane face's part is a corner of two spline edges, which is not presented.
/// So nothing but the plane itself is left to sign the wall there, and it has
/// to be read as holding the cut. Red, refused `Departure` at the cut, if it
/// is not. The cells clear in 55 to 157 splits.
///
/// **The least ε.** The cells of every ask clear there too, in as many splits.
/// What is asked beside what the two faces share may still refuse, naming the
/// rest of an edge of the plane that leaves their cut at a corner
/// ([`by_an_edges_rest`]). On 2026-12-24 all four asks did: the first as built by
/// `BracketBudget`, the second as built and both turned by `BandGap`.
#[test]
fn a_plane_cutting_a_swaying_wall_holds_with_it() {
    holds_with_the_plane(0, 200);
}

/// **A spline wall that a plane cuts lengthwise holds with it up to the
/// wall's end**: the two walls along `x`. Where the cut reaches the loft's
/// end, the plane face's corner is of the cut and the end's line, square to
/// each other and each along an axis of the plane's chart, and the face lies
/// round the outside of it. Red, refused `Departure` at the cut, if the
/// corner is read over the chart's own axes alone. The cells clear in 136 to 923
/// splits.
///
/// Not asked at the least ε, where the plane has no image of the cut itself and
/// both pairs spend any budget beside it
/// (`work/embedgate/a-finely-knotted-spline-edge-is-read-in-band-of-its-own-plane-at-1e-12.md`).
#[test]
fn a_plane_cutting_a_wall_to_its_end_holds_with_it() {
    if test_utils::kernel_limit::at_row(Tol::witness().eps(), &[test_utils::least_eps()]) {
        return;
    }
    holds_with_the_plane(1, 1_000);
}
