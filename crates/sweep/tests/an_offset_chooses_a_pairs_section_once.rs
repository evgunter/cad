//! **An offset chooses what two surfaces meet in once for the pair**
//! (`docs/DESIGN.md`, `[one-way.region]`), so two edges on one pair hold
//! parts of one curve whatever their lengths.
#![allow(clippy::unwrap_used, clippy::expect_used, clippy::panic)]

use crate::common::charts::charts;
use geom::{Curve3, Surface};
use geom_core::{Point2, Point3, Tol, Vec3, WorkAllowance};
use sweep::Revolution;
use sweep::test_support::{brick, finished, revolved_about_y};
use topo::{AtRestBody, Body};

/// The rod's radius: small enough that the leaned flat's ellipse, of
/// half-length `2·r²/ε`, rounds by less than ε.
fn radius(eps: f64) -> f64 {
    (1e7 * eps).min(0.05)
}

/// A rod of radius `r` about `+y`, `200·r` long, with a flat at `x = r/2`
/// that leans `ε/2r` off the axis, broken by a notch over
/// `y ∈ [0.4·r, 0.8·r]`: a short edge and a long one on each side.
fn notched_flat(r: f64, tol: Tol) -> AtRestBody<f64> {
    let len = 200.0 * r;
    let rod = revolved_about_y(
        vec![
            (Point2::new(0.0, 0.0), 0.0),
            (Point2::new(r, 0.0), 0.0),
            (Point2::new(r, len), 0.0),
            (Point2::new(0.0, len), 0.0),
        ],
        Revolution::Full,
        tol,
    );
    let plane = topo::test_support::split_plane(
        Point3::new(0.5 * r, 0.0, 0.0),
        Vec3::new(1.0, 0.5 * tol.eps() / r, 0.0),
        tol,
    );
    let split =
        topo::splitting::split(&finished("the rod", rod, tol), &plane, tol).expect("the flat cuts");
    let topo::splitting::SplitPart::Body(cut) = split.below else {
        panic!("the axis' side of the flat carries material");
    };
    let tool: Body<f64> = brick(
        (0.2 * r, 2.0 * r),
        (0.4 * r, 0.8 * r),
        (-2.0 * r, 2.0 * r),
        tol,
    );
    let notched =
        topo::subtract(&cut, &finished("the notch", tool, tol), tol).expect("the notch cuts");
    notched
        .body()
        .expect("the notch leaves material")
        .body
        .clone()
}

/// **The short edge and the long one take one curve.** The flat moves by
/// `r/10`, either way. Over a short edge the lean is within ε, and over a
/// long one it is `50·ε`: chosen for each edge alone, the short ones take
/// the wall's rulings and the long ones the ellipse, which part by
/// `100·ε` where the long edge ends.
#[test]
fn a_short_and_a_long_edge_on_a_leaned_flat_take_one_section() {
    let tol = Tol::witness();
    let r = radius(tol.eps());
    let operand = notched_flat(r, tol);
    for by in [-0.1 * r, 0.1 * r] {
        let mut body: Body<f64> = operand.clone().into_body();
        let flat = charts(&body)
            .into_iter()
            .find(|faces| {
                matches!(body.face_surface(faces[0]).unwrap(), Surface::Plane { frame }
                    if frame.axis().x.abs() > 0.5 && (frame.origin().x - 0.5 * r).abs() < 0.1 * r)
            })
            .expect("FIXTURE: the flat");
        assert_eq!(flat.len(), 2, "FIXTURE: the notch parts the flat");
        let Surface::Plane { frame } = body.face_surface(flat[0]).unwrap() else {
            unreachable!("a flat")
        };
        let d = by * frame.axis().x.signum();
        topo::replace_faces_offset(&mut body, &flat, d, tol, WorkAllowance::ONE)
            .unwrap_or_else(|e| panic!("by {by:e}: the flat moves, got {e:?}"));

        let mut edges: Vec<_> = body
            .edges()
            .map(|(e, _)| e)
            .filter(|&e| {
                let worn = topo::edge_faces(&body, e);
                worn.iter().any(|f| flat.contains(f))
                    && worn
                        .iter()
                        .any(|&f| matches!(body.face_surface(f).unwrap(), Surface::Cylinder { .. }))
            })
            .map(|e| {
                let curve = body
                    .get_curve_geom(body.get_edge(e).unwrap().curve)
                    .and_then(topo::CurveGeom::certified)
                    .expect("a certified edge");
                let (t0, t1) = curve.params();
                (
                    e,
                    curve.carrier().clone(),
                    curve.carrier().mid_point(t0, t1).y,
                )
            })
            .collect();
        edges.sort_by(|a, b| a.2.total_cmp(&b.2));
        assert_eq!(edges.len(), 4, "by {by:e}: the pair keeps its edges");
        let ellipse = |c: &Curve3<f64>| matches!(c, Curve3::Ellipse(..));
        let kinds: Vec<_> = edges.iter().map(|(_, c, _)| ellipse(c)).collect();
        assert!(
            kinds.iter().all(|&k| k == kinds[0]),
            "by {by:e}: the four edges on one plane and one cylinder take one curve, and the \
             nearer two are ellipses {:?} where the farther two are {:?}: {edges:?}",
            &kinds[..2],
            &kinds[2..]
        );
    }
}
