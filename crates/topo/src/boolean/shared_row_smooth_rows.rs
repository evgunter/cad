//! Rows on a smooth edge between two spline walls of their own records, each
//! wall ending along the edge on a side of its chart ([`describe_edges`]):
//! it is described as the row both walls share where that row certifies, and
//! refuses where it does not.

#![allow(clippy::unwrap_used, clippy::expect_used, clippy::panic)]

use std::sync::Arc;

use geom::{NurbsSurface, Surface};
use geom_brep::{
    CertifyError, CurveSelector, EdgeDescription, FaceSense, Pcurve, PcurveCache, Structural,
};
use geom_core::spline::KnotVector;
use geom_core::{Band, Tol, Vec3};

use crate::Body;
use crate::describe::describe_edges;
use crate::entity::EdgeKey;
use crate::euler::EulerOpError;
use crate::merge_faces::{DescribeRefusal, EdgeDescribeFailure};
use crate::test_support::{barrel_solid, straight_barrel};

fn band() -> Band {
    Band::linear(Tol::witness()).unwrap()
}

/// One wall beside the edge, from the straight barrel's generator at 0.2 to
/// its generator at 0.7, a quadratic between the two. It leaves the first
/// along `run` times the barrel's tangent there, and its side stands `off`
/// metres back from that generator, away from the wall. One that runs `past`
/// the generator goes on beyond it, and has it as its chart's middle line.
/// One that `turn`s leaves the edge that far up along the barrel's normal at
/// its start and that far down at its end, and along `run` at its middle.
#[derive(Clone, Copy)]
struct Wall {
    run: f64,
    off: f64,
    past: bool,
    turn: f64,
}

const ON: Wall = Wall {
    run: 1.0,
    off: 0.0,
    past: false,
    turn: 0.0,
};
const BACK: Wall = Wall { run: -1.0, ..ON };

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
    let normal = tangent.cross((p1 - p0).normalize());
    let far = barrel.eval(0.7, 0.0) - barrel.eval(0.2, 0.0);
    // A wall's chart turns its normal over with the way it leaves the edge, and
    // a face lies to the left of its half-edge. So the sense that puts a wall
    // on its own side of the edge is its half-edge's, whichever way it leaves.
    for (side, wall, sense) in [
        (sides.plus, walls[0], FaceSense::AGAINST),
        (sides.minus, walls[1], FaceSense::ALONG),
    ] {
        let ahead = tangent * wall.run;
        let back = (ahead + far).normalize();
        // The columns of control from the edge's own line. The far one is the
        // body's far generator, so the net holds every corner of its face.
        let net = |off: f64| {
            let columns = if wall.past {
                [far - ahead, (ahead - far * 2.0) * 0.5, far]
            } else {
                [back * -off, ahead - back * off, far]
            };
            NurbsSurface::new(
                KnotVector::clamped(vec![0.0, 0.0, 0.0, 1.0, 1.0, 1.0], 2).unwrap(),
                KnotVector::clamped(vec![0.0, 0.0, 0.0, 1.0, 1.0, 1.0], 2).unwrap(),
                columns
                    .iter()
                    .zip([0.0, wall.turn, 0.0])
                    .flat_map(|(&c, turn)| {
                        [(0.0, turn), (0.5, 0.0), (1.0, -turn)]
                            .map(|(s, up)| p0 + (p1 - p0) * s + c + normal * up)
                    })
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
/// in either order of the two, bent alike or one more than the other.
#[test]
fn a_smooth_edge_on_a_side_of_both_walls_is_their_row() {
    let bent = Wall { run: -0.5, ..ON };
    for walls in [[ON, BACK], [BACK, ON], [ON, bent], [bent, ON]] {
        let (mut body, edge) = edge_of(walls);
        let got = describe(&mut body, edge);
        assert!(got.is_ok(), "{got:?}");
        assert!(is_row(&body, edge));
    }
}

/// **The row stands on its certificate**: where one wall's side is within ε
/// of the edge it certifies, and where it is 5 ε or 30 ε off, the edge's
/// description refuses, though the edge reads smooth all the same.
#[test]
fn a_row_off_a_smooth_edge_refuses_at_its_certificate() {
    let eps = band().zero();
    for (times, holds) in [(0.5, true), (5.0, false), (30.0, false)] {
        let off = Wall {
            off: times * eps,
            ..BACK
        };
        for walls in [[ON, off], [off, ON]] {
            let (mut body, edge) = edge_of(walls);
            let got = describe(&mut body, edge);
            if holds {
                assert!(got.is_ok() && is_row(&body, edge), "{times} ε off: {got:?}");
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
                    "{times} ε off: {got:?}"
                );
            }
        }
    }
}

/// **The certificate reads the touch along the whole of the row.** A wall
/// that runs on from the other at the edge's middle, and leans to one side of
/// it before and to the other after, reads smooth where the edge is classed.
/// The two are a corner beside that point, one way and then the other, so the
/// row they share refuses.
#[test]
fn walls_that_turn_through_each_other_along_the_edge_refuse() {
    let turning = Wall { turn: 1e-2, ..BACK };
    for walls in [[ON, turning], [turning, ON]] {
        let (mut body, edge) = edge_of(walls);
        let got = describe(&mut body, edge);
        assert!(
            matches!(
                &got,
                Err(DescribeRefusal::Failed {
                    failure: EdgeDescribeFailure::Intersection,
                    cause: Some(cause),
                    ..
                }) if matches!(
                    **cause,
                    EulerOpError::DescriptionUncertified {
                        error: CertifyError::ContactTurns { .. },
                        ..
                    }
                )
            ),
            "{got:?}"
        );
    }
}

/// What the wedge of the described `edge` reads as.
fn wedge(body: &Body<f64>, edge: EdgeKey) -> Option<geom_brep::WedgeClass> {
    let points = crate::wedge_reach::FacePoints::of(body);
    crate::edge_wedge::edge_wedge_read(&points, edge, band()).map(|(class, _)| class)
}

/// **Two walls that leave the edge on one side make an end, a cusp or a
/// slit, and not a smooth seam.** The row they share says where the edge is
/// and nothing of how its faces meet there. That is the edge's wedge, which
/// reads a seam of two walls that run on into one another and an end of these.
#[test]
fn two_walls_on_one_side_of_the_edge_are_no_smooth_seam() {
    let deep = Wall { run: 2.0, ..ON };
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
        let as_drawn = match read {
            Some(geom_brep::WedgeClass::Seam { .. }) => runs_on,
            Some(geom_brep::WedgeClass::End { .. }) => !runs_on,
            _ => false,
        };
        assert!(as_drawn, "run on: {runs_on}, read {read:?}");
    }
}

/// **A smooth edge that is no side of one of its walls is not taken for a
/// row**: the wall runs on past it, and the edge is an inner line of its
/// chart. It is asked for the second order that a spline has no reading of,
/// and refuses.
#[test]
fn a_smooth_edge_inside_one_walls_chart_refuses() {
    let on_past = Wall { past: true, ..BACK };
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
