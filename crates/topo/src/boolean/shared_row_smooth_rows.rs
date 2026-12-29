//! Rows on a smooth edge between two spline walls of their own records, each
//! wall ending along the edge on a side of its chart ([`describe_edges`]):
//! it is described as the row both walls share where that row certifies, and
//! refuses where it does not.

#![allow(clippy::unwrap_used, clippy::expect_used, clippy::panic)]

use std::sync::Arc;

use geom::{NurbsSurface, Surface};
use geom_brep::{CurveSelector, EdgeDescription, FaceSense, Pcurve, PcurveCache, Structural};
use geom_core::spline::KnotVector;
use geom_core::{Band, Tol, Vec3};

use crate::Body;
use crate::describe::describe_edges;
use crate::entity::EdgeKey;
use crate::merge_faces::{DescribeRefusal, EdgeDescribeFailure};
use crate::test_support::{barrel_solid, straight_barrel};

fn band() -> Band {
    Band::linear(Tol::witness()).unwrap()
}

/// One wall beside the edge, in the frame of the straight barrel's generator
/// at 0.2: it leaves the generator along `run` times the barrel's tangent
/// there, bent by `bend` off it, turned out by `slope`, and its side stands
/// `off` metres out from the generator. One that runs `past` it is as wide on
/// its other side, the generator its chart's middle line.
#[derive(Clone, Copy)]
struct Wall {
    run: f64,
    bend: f64,
    slope: f64,
    off: f64,
    past: bool,
}

const ON: Wall = Wall {
    run: 0.1,
    bend: 0.01,
    slope: 0.0,
    off: 0.0,
    past: false,
};
const BACK: Wall = Wall { run: -0.1, ..ON };

/// The barrel's solid with the two faces at its generator `u = 0.2` on
/// `walls`, two records, each with the generator as its chart's side `u = 0`.
fn edge_of(walls: [Wall; 2]) -> (Body<f64>, EdgeKey) {
    let barrel = straight_barrel();
    let mut body = barrel_solid(&barrel, (0.2, 0.7), Tol::witness());
    let foot = barrel.eval(0.2, 0.5);
    let (edge, curve) = body
        .edges()
        .find_map(|(e, _)| {
            let curve = body.edge(e)?.certified()?;
            ((curve.mid_point() - foot).norm() < 1e-6).then(|| (e, curve.clone()))
        })
        .expect("the generator at 0.2");
    let sides = crate::readback::edge_sides_of(&body, edge, body.get_edge(edge).unwrap());
    let (t0, t1) = curve.params();
    let (p0, p1) = (curve.carrier().eval(t0), curve.carrier().eval(t1));
    let tangent = barrel.eval(0.2 + 1e-4, 0.5) - barrel.eval(0.2 - 1e-4, 0.5);
    let tangent = Vec3::new(tangent.x, tangent.y, 0.0).normalize();
    let up = Vec3::new(0.0, 0.0, 1.0);
    let out = tangent.cross(up);
    // A wall's chart turns its normal over with the way it leaves the edge, and
    // a face lies to the left of its half-edge. So the sense that puts a wall
    // on its own side of the edge is its half-edge's, whichever way it leaves.
    for (side, wall, sense) in [
        (sides.plus, walls[0], FaceSense::AGAINST),
        (sides.minus, walls[1], FaceSense::ALONG),
    ] {
        let net = |off: f64| {
            let column = |k: f64| {
                tangent * (wall.run * k)
                    + out * (off + wall.slope * wall.run * k - wall.bend * k * (k - 1.0))
            };
            NurbsSurface::new(
                KnotVector::clamped(vec![0.0, 0.0, 0.0, 1.0, 1.0, 1.0], 2).unwrap(),
                KnotVector::clamped(vec![0.0, 0.0, 0.0, 1.0, 1.0, 1.0], 2).unwrap(),
                if wall.past {
                    [-2.0, 0.0, 2.0]
                } else {
                    [0.0, 1.0, 2.0]
                }
                .iter()
                .flat_map(|&k| [p0, p0 + (p1 - p0) * 0.5, p1].map(|p| p + column(k)))
                .collect(),
                vec![1.0; 9],
            )
            .unwrap()
        };
        // The stored image is the row the wall has where it stands on the
        // edge: what a wall `off` it is then asked is the shared row's
        // certificate.
        let image = PcurveCache::certify_stated_image(
            &Pcurve::iso_column(if wall.past { 0.5 } else { 0.0 }, (0.0, 1.0), (t0, t1)),
            (t0, t1),
            curve.carrier(),
            &Surface::Nurbs(Arc::new(net(0.0))),
            band(),
            <f64 as crate::props::AtRestPolicy>::fitted_lane(),
        )
        .unwrap();
        body.set_face_surface_unvouched_for_tests(
            side.face,
            crate::euler::FaceSurface::New {
                surface: Surface::Nurbs(Arc::new(net(wall.off))),
                sense,
            },
        )
        .unwrap();
        body.pcurves.insert(side.half_edge, image);
    }
    (body, edge)
}

fn describe(body: &mut Body<f64>, edge: EdgeKey) -> Result<(), DescribeRefusal> {
    describe_edges(body, [edge], &[], band(), Tol::witness())
}

/// Whether `edge` is stored as a row its two walls share.
fn is_row(body: &Body<f64>, edge: EdgeKey) -> bool {
    matches!(
        body.edge(edge).unwrap().certified().unwrap().description(),
        EdgeDescription::Intersection {
            selector: CurveSelector::Structural(Structural::SharedRow(_)),
            ..
        }
    )
}

/// **A smooth edge that is a side of both its walls is their shared row**,
/// in either order of the two, one wall flat beside it or both bent.
#[test]
fn a_smooth_edge_on_a_side_of_both_walls_is_their_row() {
    let flat = Wall { bend: 0.0, ..BACK };
    for walls in [[ON, BACK], [BACK, ON], [ON, flat], [flat, ON]] {
        let (mut body, edge) = edge_of(walls);
        let got = describe(&mut body, edge);
        assert!(got.is_ok(), "{got:?}");
        assert!(is_row(&body, edge));
    }
}

/// **The row stands on its certificate**: a wall whose side is within ε of
/// the edge certifies, and one 5 ε or 30 ε off it, to either side, refuses
/// at the edge's description, though the edge reads smooth all the same.
#[test]
fn a_row_off_a_smooth_edge_refuses_at_its_certificate() {
    let eps = band().zero();
    for (times, holds) in [(0.5, true), (5.0, false), (30.0, false)] {
        for off in [times * eps, -times * eps] {
            let (mut body, edge) = edge_of([ON, Wall { off, ..BACK }]);
            let got = describe(&mut body, edge);
            if holds {
                assert!(got.is_ok() && is_row(&body, edge), "{off:e} off: {got:?}");
            } else {
                assert!(
                    matches!(
                        got,
                        Err(DescribeRefusal::Failed {
                            failure: EdgeDescribeFailure::Intersection,
                            cause: Some(_),
                            ..
                        })
                    ),
                    "{off:e} off: {got:?}"
                );
            }
        }
    }
}

/// What the wedge of the described `edge` reads as.
fn wedge(body: &Body<f64>, edge: EdgeKey) -> Option<geom_brep::WedgeClass> {
    let points = crate::wedge_reach::FacePoints::of(body);
    crate::edge_wedge::edge_wedge_read(&points, edge, band()).map(|(class, _)| class)
}

/// **Two walls that leave the edge on one side make a cusp, and none reads it
/// as a smooth seam.** The row they share says where the edge is and nothing
/// of how its faces meet there. That is the edge's wedge, which reads a seam
/// of two walls that run on into one another and no seam of these.
#[test]
fn two_walls_on_one_side_of_the_edge_are_no_smooth_seam() {
    let deep = Wall { bend: 0.03, ..ON };
    for (walls, runs_on) in [
        ([ON, BACK], true),
        ([BACK, ON], true),
        ([ON, deep], false),
        ([deep, ON], false),
    ] {
        let (mut body, edge) = edge_of(walls);
        let got = describe(&mut body, edge);
        assert!(got.is_ok() && is_row(&body, edge), "{got:?}");
        let read = wedge(&body, edge);
        println!("WEDGE {runs_on} {read:?}");
        let seam = matches!(read, Some(geom_brep::WedgeClass::Seam { .. }));
        assert_eq!(seam, runs_on, "{read:?}");
    }
}

/// **A smooth edge that is no side of one of its walls is not taken for a
/// row**: the wall runs on past it, and the edge is an inner line of its
/// chart. It is asked for the second order that a spline has no reading of,
/// and refuses.
#[test]
fn a_smooth_edge_inside_one_walls_chart_refuses() {
    let on_past = Wall {
        past: true,
        bend: 0.0,
        ..BACK
    };
    for walls in [[ON, on_past], [on_past, ON]] {
        let (mut body, edge) = edge_of(walls);
        let got = describe(&mut body, edge);
        assert!(
            matches!(
                &got,
                Err(DescribeRefusal::Undecided { escalation, .. })
                    if escalation.rung() == geom_brep::MustCarryRung::Arm
                        && escalation.diag().margin.is_invalid()
            ),
            "{got:?}"
        );
    }
}
