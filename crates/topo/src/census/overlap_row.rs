//! **A solid whose two jaws overlap between the points a run is read at does
//! not pass** ([`super::run_sheets::keep_apart`]).
//!
//! One shell: a C whose jaws rest on each other along a keel in the plane
//! `z = 0`, a pocket open at both ends between them, the touch on record. Each
//! jaw's wall is a spline face rising from the keel, `y = bow(x)·(1 − z) ± W·z`,
//! and one bulges into the other's by `C·hump(x)·z·(1 − z)`: past it over a
//! stretch of the keel that holds neither the keel's middle nor its ends, which
//! are where the sides are read.
//! The other wall's keel is a plain spline. The bulged wall's lies within ε of
//! it and ripples, so that its slope is off at the two places where the walls
//! leave the keel along one sheet.
//!
//! The keel is as long against ε at every ε, since what a ripple of ε does to
//! the keel's slope goes by that.
#![allow(clippy::unwrap_used, clippy::panic)]

use super::*;
use crate::construction::{Rechart, Redescription};
use crate::test_support_fixtures::{FaceGeometry, describe_as_intersections, prism_ops};
use geom::{Curve3, NurbsCurve2, NurbsCurve3, NurbsSurface, Surface};
use geom_brep::{EdgeCurveSpec, EdgeDescriptionSpec, FaceSense, StatedCurve};
use geom_core::spline::KnotVector;
use geom_core::{Point2, Tol};
use std::sync::Arc;

type P = Point3<f64>;

/// The keel runs over `u` in `−U..U`, at `x = scale()·(u − SHIFT)`.
const U: f64 = 0.7;
const SHIFT: f64 = 0.246_128_21;
/// The walls' lean, the bulge and the bow.
const W: f64 = 0.000_868_813_87;
const C: f64 = 0.021_520_802;
const BOW: f64 = 0.001_523_376_4;
/// The walls' charts run over `u` in `−R..R`.
const R: f64 = 0.795_150_83;
/// The ripple, in ε: at the two poles next to the keel's ends, up and out of
/// the other jaw; between the two crossings; after them.
const ENDS: f64 = 0.67;
const BETWEEN: f64 = -0.914_673_25;
const AFTER: f64 = 0.495_323_2;
/// The last knot's distance from the keel's end.
const LAST: f64 = 0.17;

fn tol() -> Tol {
    Tol::witness()
}

/// The keel is 22,646 ε long.
fn scale() -> f64 {
    11_322.853 / U * tol().eps()
}

fn x(u: f64) -> f64 {
    scale() * (u - SHIFT)
}

fn u(x: f64) -> f64 {
    x / scale() + SHIFT
}

/// `−BOW·(u² − U²)` as its blossom at `at`.
fn bow(at: &[f64]) -> f64 {
    let (mut pairs, mut n) = (0.0, 0.0);
    for i in 0..at.len() {
        for j in 0..i {
            pairs += at[i] * at[j];
            n += 1.0;
        }
    }
    -scale() * BOW * (pairs / n - U * U)
}

/// `t(1 − t)(1 − 2t)` over the keel, `t` in `0..1`.
fn hump(t: f64) -> f64 {
    t * (1.0 - t) * (1.0 - 2.0 * t)
}

/// [`hump`] in `u`, as a quartic's blossom.
fn bulge(at: [f64; 4]) -> f64 {
    let t = at.map(|u| (u + U) / (2.0 * U));
    let f = |a: f64, b: f64, c: f64| (a + b + c) / 3.0 - (a * b + b * c + c * a) + 2.0 * a * b * c;
    (f(t[0], t[1], t[2]) + f(t[0], t[1], t[3]) + f(t[0], t[2], t[3]) + f(t[1], t[2], t[3])) / 4.0
}

/// Where the two walls leave the keel along one sheet: `C·hump = 2W`.
fn crossings() -> [f64; 2] {
    let top = 0.5 - 0.5 / 3f64.sqrt();
    let root = |mut lo: f64, mut hi: f64| {
        for _ in 0..80 {
            let mid = 0.5 * (lo + hi);
            if C * hump(mid) < 2.0 * W {
                lo = mid
            } else {
                hi = mid
            }
        }
        (lo + hi) * U - U
    };
    [root(0.0, top), root(0.5, top)]
}

/// The wall on the side `side` of the pocket, its bulge `c`.
fn wall(side: f64, c: f64) -> Surface<f64> {
    let ends =
        |p: usize| KnotVector::clamped([vec![0.0; p + 1], vec![1.0; p + 1]].concat(), p).unwrap();
    let mut net = Vec::new();
    for i in 0..5 {
        let at: [f64; 4] = core::array::from_fn(|j| if j < i { R } else { -R });
        for (z, inside) in [(0.0, 0.0), (0.5, 0.5), (1.0, 0.0)] {
            net.push(P::new(
                x(at.iter().sum::<f64>() / 4.0),
                bow(&at) * (1.0 - z) + side * W * z + c * bulge(at) * inside,
                z,
            ));
        }
    }
    Surface::Nurbs(Arc::new(
        NurbsSurface::new(ends(4), ends(2), net, vec![1.0; 15]).unwrap(),
    ))
}

/// A keel along +x and its image on its wall's chart, the row `z = 0`.
fn keel(rippled: bool) -> (Curve3<f64>, NurbsCurve2<f64>) {
    let eps = tol().eps();
    let [r, s] = crossings();
    let knots = [-U, -U, -U, r, s, U - LAST, U, U, U];
    let poles: Vec<P> = (0..knots.len() - 3)
        .map(|i| {
            let at = [knots[i + 1], knots[i + 2]];
            // The poles: an end, before the crossings, between, after, before
            // the far end, an end.
            let (up, out) = match i {
                1 | 4 => (ENDS, ENDS),
                2 => (BETWEEN, 0.0),
                3 => (AFTER, 0.0),
                _ => (0.0, 0.0),
            };
            let by = if rippled { eps } else { 0.0 };
            P::new(x(0.5 * (at[0] + at[1])), bow(&at) - out * by, up * by)
        })
        .collect();
    let knots = KnotVector::clamped(knots.map(|k| (k + U) / (2.0 * U)).to_vec(), 2).unwrap();
    let image = poles
        .iter()
        .map(|p| Point2::new((u(p.x) + R) / (2.0 * R), 0.0))
        .collect();
    let one = vec![1.0; poles.len()];
    (
        Curve3::Nurbs(Arc::new(
            NurbsCurve3::new(knots.clone(), poles, one.clone()).unwrap(),
        )),
        NurbsCurve2::new(knots, image, one).unwrap(),
    )
}

/// The C over the outline that touches itself at the keel, and the touches of
/// the two keels on each other, for the record.
fn touching() -> (Body<f64>, Vec<(crate::Cell, crate::Cell)>) {
    let outline = [
        (0.0, 0.0),
        (1.0, 0.0),
        (1.0, 2.0),
        (-1.0, 2.0),
        (-1.0, 0.0),
        (0.0, 0.0),
        (-W, 1.0),
        (W, 1.0),
    ];
    let mut body = Body::<f64>::new();
    prism_ops(
        &mut body,
        &outline,
        (x(-U), x(U)),
        |y, z, x| P::new(x, y, z),
        FaceGeometry::Certified,
        tol(),
    );
    describe_as_intersections(&mut body, tol());
    let at = |v| body.get_point(body.get_vertex(v).unwrap().point).unwrap();
    let on_axis = |v: &VertexKey| at(*v).y == 0.0 && at(*v).z == 0.0;
    let tips: Vec<_> = body.vertices().map(|(v, _)| v).filter(on_axis).collect();
    let keels: Vec<_> = body
        .edges()
        .map(|(e, _)| e)
        .filter(|&e| {
            let (a, b) = body.edge_vertices(e).unwrap();
            on_axis(&a) && on_axis(&b)
        })
        .collect();
    let mut pairs = vec![(crate::Cell::Edge(keels[0]), crate::Cell::Edge(keels[1]))];
    for (i, &a) in tips.iter().enumerate() {
        for &b in &tips[i + 1..] {
            if at(a).x == at(b).x {
                pairs.push((crate::Cell::Vertex(a), crate::Cell::Vertex(b)));
            }
        }
    }
    assert_eq!((keels.len(), pairs.len()), (2, 3));
    (body, pairs)
}

fn body(rippled: bool) -> (Body<f64>, Vec<(crate::Cell, crate::Cell)>) {
    let (mut body, touches) = touching();
    assert_eq!((body.solids().count(), body.shells().count()), (1, 1));
    let normal = |body: &Body<f64>, f| {
        crate::face_normal::face_outward_normal(body, f)
            .unwrap()
            .vec()
    };
    let mut keels = Vec::new();
    for (side, c, rippled) in [(1.0, 0.0, false), (-1.0, C, rippled)] {
        // The keel of the planar wall that looks across the pocket.
        let on_axis = |v| {
            let p = body.get_point(body.get_vertex(v).unwrap().point).unwrap();
            p.y.abs() < 1e-9 && p.z.abs() < 1e-9
        };
        let (edge, wall_face, under) = body
            .edges()
            .find_map(|(e, _)| {
                let (a, b) = body.edge_vertices(e)?;
                let (f, g) = crate::readback::edge_sides(&body, e).ok()?.faces();
                let across = |f| {
                    crate::face_normal::face_outward_normal(&body, f)
                        .is_some_and(|n| n.vec().y * side < -0.9)
                };
                (on_axis(a) && on_axis(b)).then_some(())?;
                if across(f) {
                    Some((e, f, g))
                } else {
                    across(g).then_some((e, g, f))
                }
            })
            .unwrap();
        assert!(normal(&body, under).z < -0.9);
        let surface = |f: FaceKey| body.get_face(f).unwrap().surface;
        let bottom = surface(under);
        let (from, to) = body.edge_vertices(edge).unwrap();
        let [from, to] = [from, to].map(|v| body.get_vertex(v).unwrap().point);
        assert!(body.get_point(from).unwrap().x < body.get_point(to).unwrap().x);
        let first = match body
            .get_loop(body.get_face(wall_face).unwrap().outer)
            .unwrap()
            .boundary
        {
            crate::entity::LoopBoundary::Cycle { first } => first,
            _ => panic!("a wall has a cycle"),
        };
        let (curve, image) = keel(rippled);
        let spec = |description| EdgeCurveSpec {
            description,
            carrier: StatedCurve::new(curve.clone()),
            param_start: 0.0,
            param_end: 1.0,
        };
        // The wall's other three edges are lines in planes that stay.
        let describing: Vec<_> = body
            .loop_cycle(first)
            .unwrap()
            .into_iter()
            .map(|he| {
                let e = body.get_half_edge(he).unwrap().edge;
                let (f, g) = crate::readback::edge_sides(&body, e).unwrap().faces();
                let other = surface(if f == wall_face { g } else { f });
                let how = if e == edge {
                    Redescription::TakesCurve(spec(EdgeDescriptionSpec::chart(bottom)))
                } else {
                    Redescription::KeepsCurve(EdgeDescriptionSpec::chart(other))
                };
                (e, how)
            })
            .collect();
        let sense = if side < 0.0 {
            FaceSense::ALONG.reversed()
        } else {
            FaceSense::ALONG
        };
        body.lifting_rechart_refusals_for_tests(|b| {
            let chart = Rechart::new(wall(side, c), wall_face, sense);
            b.set_face_surfaces_describing(vec![chart], &describing, tol())
        })
        .unwrap();
        // The proof reads a stated image and no fitted one.
        let chart = body.get_face(wall_face).unwrap().surface;
        let image = geom_brep::Pcurve::General(Arc::new(image));
        keels.push((edge, spec(EdgeDescriptionSpec::chart_image(chart, image))));
    }
    for (edge, spec) in keels {
        body.set_edge_curve(edge, spec, tol()).unwrap();
    }
    crate::pcurves::mint_pcurves(&mut body, tol()).unwrap();
    (body, touches)
}

/// Whatever tier 3′ refuses it for. And the proof of the run says nothing of
/// it within 16,384 pairs, which is four times what tier 3′ spends.
///
/// Red where a sheet is a normal crossed with its edge's own slope and any
/// component of two sheets' product parts them: the proof then ends, after
/// 14,918 pairs at ε = 1e-6, and calls the two walls apart.
#[test]
fn jaws_that_overlap_between_the_points_read_do_not_pass() {
    let (body, touches) = body(true);
    let records = crate::test_support::records(&body, touches);
    crate::validate_geometric(&body, tol()).unwrap();
    assert!(
        crate::validate_pseudomanifold(&body, &records, tol()).is_err(),
        "the overlapping jaws pass"
    );
    let run = records.edge_edge().next().unwrap();
    let band = Band::linear(tol()).unwrap();
    // Both keels run along +x.
    let way = super::run_sheets::Run::Together;
    let proof = super::run_sheets::keep_apart_within(&body, run, way, band, 16_384);
    assert!(
        matches!(
            proof,
            Err(WedgeRefusal::Unread(
                _,
                TouchUnread::Curved(CurvedUnread::SheetsNotShownApart)
            ))
        ),
        "{proof:?}"
    );
}
