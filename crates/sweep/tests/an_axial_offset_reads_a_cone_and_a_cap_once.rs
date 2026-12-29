//! **The axial door chooses a moved cone's section with a moved cap once
//! for the pair** (`docs/DESIGN.md`, `[one-way.region]`), so two edges on
//! the pair hold parts of one curve wherever each stands from the apex.
#![allow(clippy::unwrap_used, clippy::expect_used, clippy::panic)]

use crate::common::charts::charts;
use geom::{Curve3, Surface};
use geom_brep::PlaneConeSection;
use geom_core::{Band, Point2, Point3, Tol, Vec3};
use sweep::Revolution;
use sweep::test_support::{brick, finished, revolved_about_y};
use topo::{AtRestBody, Body, ChartMove, EdgeKey, SurfaceKey};

/// The cone's `tan α`, its apex at the origin and its axis `+y`.
const TAN: f64 = 1.0 / 50.0;
/// The stations of the frustum's two ends, and of the notch's two walls.
const ENDS: (f64, f64) = (5.0, 20.0);
const NOTCH: (f64, f64) = (10.0, 11.0);
/// How far the flat stands off the axis, and the notch's floor past it.
const FLAT: f64 = 0.08;
const FLOOR: f64 = -0.05;

/// The frustum with a flat along it at `x = FLAT`, broken in two by a
/// notch: two edges between the wall and the flat on each side of it.
fn notched_flat(tol: Tol) -> AtRestBody<f64> {
    let (y0, y1) = ENDS;
    let frustum = revolved_about_y(
        vec![
            (Point2::new(0.0, y0), 0.0),
            (Point2::new(y0 * TAN, y0), 0.0),
            (Point2::new(y1 * TAN, y1), 0.0),
            (Point2::new(0.0, y1), 0.0),
        ],
        Revolution::Full,
        tol,
    );
    let plane = topo::test_support::split_plane(Point3::new(FLAT, 0.0, 0.0), Vec3::unit_x(), tol);
    let split = topo::splitting::split(&finished("the frustum", frustum, tol), &plane, tol)
        .expect("the flat cuts");
    let topo::splitting::SplitPart::Body(cut) = split.below else {
        panic!("the axis' side of the flat carries material");
    };
    let tool: Body<f64> = brick((FLOOR, 1.0), NOTCH, (-1.0, 1.0), tol);
    let notched =
        topo::subtract(&cut, &finished("the notch", tool, tol), tol).expect("the notch cuts");
    notched
        .body()
        .expect("the notch leaves material")
        .body
        .clone()
}

/// The wall, and the plane across `x` nearest `x = at`.
fn pair(body: &Body<f64>, at: f64) -> [(SurfaceKey, Surface<f64>); 2] {
    let of = |want: &dyn Fn(&Surface<f64>) -> bool| {
        body.described_surfaces()
            .find(|(_, s)| want(s))
            .map(|(k, s)| (k, s.clone()))
            .expect("the body wears the chart")
    };
    [
        of(&|s| matches!(s, Surface::Cone(_))),
        of(&|s| {
            matches!(s, Surface::Plane { frame }
                if frame.axis().x.abs() > 0.5 && (frame.origin().x - at).abs() < 1e-3)
        }),
    ]
}

/// An edge, its curve over its span, and the station of its middle.
struct PairEdge {
    key: EdgeKey,
    carrier: Curve3<f64>,
    span: (f64, f64),
    y: f64,
}

/// The edges between the wall and the flat at `x = at`, nearest the apex
/// first.
fn on_the_pair(body: &Body<f64>, at: f64) -> Vec<PairEdge> {
    let [(wall, _), (flat, _)] = pair(body, at);
    let mut edges: Vec<_> = body
        .edges()
        .map(|(e, _)| e)
        .filter(|&e| {
            let worn = topo::edge_faces(body, e).map(|f| body.get_face(f).unwrap().surface);
            worn == [wall, flat] || worn == [flat, wall]
        })
        .map(|key| {
            let curve = body
                .get_curve_geom(body.get_edge(key).unwrap().curve)
                .and_then(topo::CurveGeom::certified)
                .expect("a certified edge");
            let (t0, t1) = curve.params();
            let carrier = curve.carrier().clone();
            let y = carrier.mid_point(t0, t1).y;
            PairEdge {
                key,
                carrier,
                span: (t0, t1),
                y,
            }
        })
        .collect();
    edges.sort_by(|a, b| a.y.total_cmp(&b.y));
    edges
}

/// **Two edges on one cone and one cap hold one choice.** The wall moves
/// inward until its apex stands `20·ε` short of the near edges' nearer
/// ends, and the flat until it stands `±0.8·ε` off the axis. The moved
/// pair meets in a hyperbola whose branches start `0.8·ε/sin α = 40·ε`
/// from the apex. Read over a near edge alone the two rulings through the
/// apex miss it by more than the band, and over a far edge alone they
/// stand within ε of it. The pair is read over all four edges, and takes
/// the hyperbola.
///
/// Red where the door reads each edge over its own cover: the far edges
/// take the rulings.
#[test]
fn two_edges_at_different_reaches_of_the_apex_take_one_section() {
    let tol = Tol::witness();
    let (eps, band) = (tol.eps(), Band::linear(tol).unwrap());
    let sin = TAN / f64::sqrt(1.0 + TAN * TAN);
    let operand = notched_flat(tol);
    let old = on_the_pair(&operand, FLAT);
    assert_eq!(old.len(), 4, "FIXTURE: the notch parts each side's edge");
    for gap in [0.8 * eps, -0.8 * eps] {
        let mut body: Body<f64> = operand.clone().into_body();
        let moves: Vec<ChartMove<f64>> = charts(&body)
            .into_iter()
            .map(|faces| {
                let distance = match body.face_surface(faces[0]).unwrap() {
                    Surface::Cone(_) => -(ENDS.0 - 20.0 * eps) * sin,
                    Surface::Plane { frame } => {
                        let (at, n) = (frame.origin(), frame.axis());
                        if n.x.abs() > 0.5 && (at.x - FLAT).abs() < 1e-3 {
                            (gap - FLAT) * n.x
                        } else if n.y.abs() > 0.5 && (at.y - ENDS.0).abs() < 1e-3 {
                            n.y
                        } else {
                            0.0
                        }
                    }
                    other => panic!("FIXTURE: a wall that is a {:?}", other.kind()),
                };
                ChartMove { faces, distance }
            })
            .collect();
        topo::offset_charts_together(&mut body, &moves, band, tol)
            .unwrap_or_else(|e| panic!("gap {gap:e}: the charts move, got {e:?}"));

        let [(_, wall), (_, flat)] = pair(&body, gap);
        let alone = |edge: &PairEdge| {
            let reach =
                geom_brep::Reach::of_span(&edge.carrier, edge.span).expect("the edge has a cover");
            geom_brep::plane_cone_section(&flat, &wall, &reach, band).expect("the pose reads")
        };
        assert!(
            old[..2]
                .iter()
                .all(|e| matches!(alone(e), PlaneConeSection::OpenConic(_)))
                && old[2..]
                    .iter()
                    .all(|e| matches!(alone(e), PlaneConeSection::ApexLinePair { .. })),
            "FIXTURE, gap {gap:e}: read alone, the near edges take the hyperbola and the far \
             ones the rulings"
        );

        let moved = on_the_pair(&body, gap);
        assert_eq!(moved.len(), 4, "gap {gap:e}: the pair keeps its edges");
        for edge in &moved {
            assert!(
                matches!(edge.carrier, Curve3::Nurbs(_)),
                "gap {gap:e}: {:?} at y = {} is an arc of the pair's hyperbola, got {:?}",
                edge.key,
                edge.y,
                edge.carrier
            );
        }
        topo::finish(topo::Built::of(body), tol)
            .unwrap_or_else(|e| panic!("gap {gap:e}: the moved body finishes, got {e:?}"));
    }
}
