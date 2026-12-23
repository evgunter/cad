//! **No body holds an edge that doubles back along its section** by more
//! than ε: the doors that make one refuse it, and one within ε finishes.
//!
//! A unit cube, one straight edge described again as the section of its
//! two planes (`Construct::set_edge_curve`) on a carrier that runs past a
//! point, backs up and goes on, its turns hairpins 0.8 ε wide. The
//! reversal lies between two of tier 3's seven stations, so its
//! `MixedDihedral` sees nothing. The strut of `Construct::mev` is the same
//! carrier along the edge's line, out from its corner.
//!
//! A lofted prism's rim, between its flat cap and a spline wall, is
//! described on its pair (`OnPair`), whose certificate proves incidence
//! and no tube. With the sides' images minted anew nothing at rest sees
//! the reversal either.
//!
//! Red under the reading of how a carrier runs left out, at a section's
//! certificate or at a pair's (`2 ε` and past), and under a carrier
//! refused for backing up at all (`0.9 ε`).

#![allow(clippy::unwrap_used, clippy::expect_used, clippy::panic)]

use std::sync::Arc;

use geom::Curve3;
use geom::test_support::hairpin::hairpin;
use geom_brep::ssi::OneArcRefusal;
use geom_brep::{
    AnalyticRung3Refusal, CertifyError, CurveSelector, EdgeCurveSpec, EdgeDescriptionSpec,
    SurfacePair,
};
use geom_core::{Point3, Tol, Vec3};
use topo::construction::Construct as _;
use topo::euler::MevSite;
use topo::{Body, Built, EdgeKey, EulerOpError};

/// A body, an edge of it, and the edge's ends.
type Pose = (Body<f64>, EdgeKey, (Point3<f64>, Point3<f64>));

fn cube(tol: Tol) -> Pose {
    let body: Body<f64> = sweep::test_support::cube(1.0, tol);
    let (key, edge) = body.edges().next().unwrap();
    let curve = body
        .get_curve_geom(edge.curve)
        .unwrap()
        .certified()
        .unwrap();
    let ends = curve.params();
    let at = (curve.carrier().eval(ends.0), curve.carrier().eval(ends.1));
    (body, key, at)
}

/// The segment `from to` on the line `on` of two of `body`'s planes,
/// described as their section on a carrier that backs up by `back`.
fn doubled(
    body: &Body<f64>,
    on: (Point3<f64>, Point3<f64>),
    (from, to): (Point3<f64>, Point3<f64>),
    back: f64,
    tol: Tol,
) -> EdgeCurveSpec<f64> {
    let planes: Vec<_> = body
        .faces()
        .filter_map(|(key, face)| {
            let geom::Surface::Plane { frame, .. } = body.face_surface(key).unwrap() else {
                panic!("a cube's faces are planes");
            };
            let holds = |x: Point3<f64>| (x - frame.origin()).dot(frame.axis()).abs() < 1e-12;
            (holds(on.0) && holds(on.1)).then(|| (face.surface, frame.axis()))
        })
        .collect();
    let [(a, na), (b, nb)] = planes[..] else {
        panic!("two faces hold the edge: {}", planes.len());
    };
    let side = (na + nb).normalize();
    let net = hairpin((from, to), side, 0.8 * tol.eps(), back, 0.5);
    EdgeCurveSpec {
        description: EdgeDescriptionSpec::Intersection {
            pair: SurfacePair::new(a, b),
            selector: CurveSelector::Witness(net.eval(0.5)),
        },
        carrier: Curve3::Nurbs(Arc::new(net)),
        param_start: 0.0,
        param_end: 1.0,
    }
}

/// Whether `e` refuses the carrier for doubling back.
fn turns_back(e: &EulerOpError) -> bool {
    matches!(
        e,
        EulerOpError::DescriptionUncertified {
            error: CertifyError::AnalyticRung3(AnalyticRung3Refusal::TubeNotOneArc {
                cause: OneArcRefusal::ComesBack { .. },
                ..
            }),
            ..
        } | EulerOpError::DescriptionUncertified {
            error: CertifyError::CarrierComesBack { by: Some(_) },
            ..
        }
    )
}

#[test]
fn an_edge_that_doubles_back_enters_no_body() {
    let tol = Tol::witness();
    let eps = tol.eps();
    for back in [0.0, 0.9 * eps, 2.0 * eps, 0.2] {
        let (mut described, edge, ends) = cube(tol);
        let spec = doubled(&described, ends, ends, back, tol);
        let set = described.set_edge_curve(edge, spec, tol);

        let (mut grown, _, (p, q)) = cube(tol);
        let tip = q + (q - p);
        let spec = doubled(&grown, (p, q), (q, tip), back, tol);
        let at = grown
            .half_edges()
            .find(|(_, h)| {
                let start = grown.get_vertex(h.start).unwrap().point;
                (*grown.get_point(start).unwrap() - q).norm() < 1e-9
            })
            .unwrap()
            .0;
        let strut = grown.mev(MevSite::Fan { he1: at, he2: at }, tip, spec, tol);

        if back <= eps {
            set.unwrap_or_else(|e| panic!("backing up {back:e} m is within ε: {e:?}"));
            strut.unwrap_or_else(|e| panic!("backing up {back:e} m is within ε: {e:?}"));
            topo::finish(Built::of(described), tol)
                .unwrap_or_else(|e| panic!("the cube finishes at {back:e} m: {e:?}"));
        } else {
            let e = set.map(drop).expect_err("the described edge doubles back");
            assert!(turns_back(&e), "{back:e} m: {e:?}");
            let e = strut.map(drop).expect_err("the strut doubles back");
            assert!(turns_back(&e), "{back:e} m: {e:?}");
        }
    }
}

/// The rim of a lofted prism, on its cap and a wall at once.
#[test]
fn a_pairs_edge_that_doubles_back_enters_no_body() {
    let tol = Tol::witness();
    let eps = tol.eps();
    let body: Body<f64> = sweep::test_support::loft_prism(tol);
    let (key, sides, faces, ends) = body
        .edges()
        .find_map(|(key, e)| {
            let curve = body.get_curve_geom(e.curve)?.certified()?;
            let Curve3::Line { .. } = curve.carrier() else {
                return None;
            };
            let sides = [e.he_plus, e.he_minus];
            let on = sides.map(|h| {
                let face = body.face_of_half_edge(h).unwrap();
                body.get_face(face).unwrap().surface
            });
            let (from, to) = curve.params();
            let at = (curve.carrier().eval(from), curve.carrier().eval(to));
            Some((key, sides, on, at))
        })
        .expect("a prism has a straight rim");
    let along = (ends.1 - ends.0).normalize();
    let side = Vec3::unit_z().cross(along);
    for back in [0.0, 0.9 * eps, 2.0 * eps, 0.05] {
        let net = hairpin(ends, side, 0.8 * eps, back, 0.5);
        let mut body = body.clone();
        let spec = EdgeCurveSpec {
            description: EdgeDescriptionSpec::on_pair(SurfacePair::new(faces[0], faces[1])),
            carrier: Curve3::Nurbs(Arc::new(net)),
            param_start: 0.0,
            param_end: 1.0,
        };
        let set = body.set_edge_curve(key, spec, tol).map(drop);
        if back <= eps {
            set.unwrap_or_else(|e| panic!("backing up {back:e} m is within ε: {e:?}"));
            for h in sides {
                body.detach_pcurve(h);
            }
            topo::mint_pcurves(&mut body, tol).unwrap();
            topo::finish(Built::of(body), tol)
                .unwrap_or_else(|e| panic!("the prism finishes at {back:e} m: {e:?}"));
        } else {
            let e = set.expect_err("the rim doubles back");
            assert!(turns_back(&e), "{back:e} m: {e:?}");
        }
    }
}
