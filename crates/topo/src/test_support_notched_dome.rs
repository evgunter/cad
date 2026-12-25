//! **A solid whose spline face is two faces of one record**
//! ([`notched_dome`]): the cube with a domed top
//! ([`cube_topped_at`] on its [`dome`]), its top cut along iso
//! lines of the net.

#![allow(clippy::unwrap_used, clippy::expect_used, clippy::panic)]

use std::sync::Arc;

use geom::{Curve3, NurbsCurve3};
use geom_brep::{EdgeCurveSpec, EdgeDescriptionSpec, Pcurve};
use geom_core::spline::KnotVector;
use geom_core::{Point3, Tol};

use crate::construction::{FaceSurface, MefSite, MevSite};
use crate::entity::{FaceKey, HalfEdgeKey, LoopBoundary};
use crate::test_support_fixtures::{cube_topped_at, dome};
use crate::{Body, SurfaceKey};

/// The dome's iso line from `p` to `q`, which share a coordinate and run
/// the way the other grows: the dome's own row or column there, in the
/// chart's parameter.
pub(crate) fn iso(key: SurfaceKey, p: [f64; 2], q: [f64; 2]) -> EdgeCurveSpec<f64> {
    let row = p[1] == q[1];
    let (held, span) = if row {
        (p[1], (p[0], q[0]))
    } else {
        assert!(p[0] == q[0], "{p:?} to {q:?} is one iso line");
        (p[0], (p[1], q[1]))
    };
    let image = if row {
        Pcurve::iso_row(held, span, span)
    } else {
        Pcurve::iso_column(held, span, span)
    };
    let raised = 1.0 + 0.8 * held * (1.0 - held);
    let control = [(0.0, 1.0), (0.5, raised), (1.0, 1.0)]
        .into_iter()
        .map(|(t, z)| {
            if row {
                Point3::new(t, held, z)
            } else {
                Point3::new(held, t, z)
            }
        })
        .collect();
    let knots = KnotVector::clamped(vec![0.0, 0.0, 0.0, 1.0, 1.0, 1.0], 2).unwrap();
    EdgeCurveSpec {
        description: EdgeDescriptionSpec::chart_image(key, image),
        carrier: geom_brep::StatedCurve::new(Curve3::Nurbs(Arc::new(
            NurbsCurve3::new(knots, control, vec![1.0; 3]).unwrap(),
        ))),
        param_start: span.0,
        param_end: span.1,
    }
}

/// The domed cube with its rows dropped, so that its top can be cut and
/// the whole minted after, and the top face.
pub(crate) fn unminted_dome(tol: Tol) -> (Body<f64>, FaceKey) {
    let (mut body, top) = cube_topped_at(dome(), tol);
    body.pcurves.clear();
    (body, top)
}

/// The half-edge of `face`'s outline that starts at `(x, y)`.
pub(crate) fn leaving(body: &Body<f64>, face: FaceKey, [x, y]: [f64; 2]) -> HalfEdgeKey {
    let outer = body.get_face(face).unwrap().outer;
    let LoopBoundary::Cycle { first } = body.get_loop(outer).unwrap().boundary else {
        panic!("the top's outline is a cycle")
    };
    body.loop_cycle(first)
        .unwrap()
        .into_iter()
        .find(|&he| {
            let v = body.get_half_edge(he).unwrap().start;
            let p = body.get_point(body.get_vertex(v).unwrap().point).unwrap();
            (p.x - x).abs() < 1e-3 && (p.y - y).abs() < 1e-3
        })
        .expect("a corner stands there")
}

/// Splits the domed top's front edge at `x`.
pub(crate) fn split_front(body: &mut Body<f64>, top: FaceKey, x: f64, tol: Tol) {
    let front = body
        .get_half_edge(leaving(body, top, [0.0, 0.0]))
        .unwrap()
        .edge;
    // The outline runs along `+x` there, and no cut yet stands past `x`.
    let curve = body.proven_edge(front).certified().unwrap();
    let (t0, t1) = curve.params();
    let (a, b) = (curve.carrier().eval(t0).x, curve.carrier().eval(t1).x);
    body.split_edge(front, t0 + (t1 - t0) * (x - a) / (b - a), tol)
        .unwrap();
}

/// The strut from the start of `from` along the iso line to `q`.
pub(crate) fn strut(
    body: &mut Body<f64>,
    key: SurfaceKey,
    from: HalfEdgeKey,
    [p, q]: [[f64; 2]; 2],
    tol: Tol,
) -> crate::euler::MevCreated {
    let spec = iso(key, p, q);
    let tip = spec.carrier.eval(spec.param_end);
    let site = MevSite::Fan {
        he1: from,
        he2: from,
    };
    body.mev(site, tip, spec, tol).unwrap()
}

/// The domed cube, its top cut in two by three iso lines: a notch over
/// `[¼, ¾] × [0, ½]` and the rest, on one record, minted; and the two
/// faces.
#[must_use]
pub fn notched_dome(tol: Tol) -> (Body<f64>, [FaceKey; 2]) {
    let (mut body, top) = unminted_dome(tol);
    let key = body.get_face(top).unwrap().surface;
    split_front(&mut body, top, 0.75, tol);
    split_front(&mut body, top, 0.25, tol);
    let [a, b, c, d] = [[0.25, 0.0], [0.25, 0.5], [0.75, 0.5], [0.75, 0.0]];
    let from = leaving(&body, top, a);
    let up = strut(&mut body, key, from, [a, b], tol);
    let across = strut(&mut body, key, up.he_minus, [b, c], tol);
    let he1 = leaving(&body, top, d);
    let chords = MefSite::Chords {
        he1,
        he2: across.he_minus,
    };
    let cut = body
        .mef(chords, iso(key, d, c), FaceSurface::Inherit, tol)
        .unwrap();
    crate::mint_pcurves(&mut body, tol).unwrap();
    (body, [top, cut.face])
}
