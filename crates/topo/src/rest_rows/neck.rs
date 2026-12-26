//! **The neck prism**: the profile `P(−2, 0) → A(0, 0)`, a semicircle
//! counterclockwise from `A` over to `B(−1, d)`, then `C(−2, 1)` and back
//! to `P`, over `z ∈ [0, 1]`. `B` stands `d` over the segment `PA`, and
//! the arc's circle passes through `(−1, 0)` on it. The top cap `X`
//! shares the arc's top copy with the cylinder wall `Z`; `X`'s edge from
//! `A` to `P` leaves `Z` at a right angle at `A`, swings half a unit off
//! it and comes back within `d` of it at `B` (the shallow pinch, at `d`
//! inside the band; its control, past it). Hand-built: the profile door
//! refuses a loop that comes within the band of itself.
#![allow(clippy::unwrap_used, clippy::expect_used, clippy::panic)]

use std::collections::BTreeMap;

use geom::{Curve3, Surface};
use geom_brep::{EdgeCurveSpec, EdgeDescriptionSpec, SurfacePair};
use geom_core::{Point3, Tol, Vec3};

use crate::EdgeKey;
use crate::construction::FaceSurface;
pub(crate) use crate::polyhedron_by_euler_ops::Built;
use crate::polyhedron_by_euler_ops::{Faces, P, topology};
use crate::poses::{POSES, Pose};

fn tol() -> Tol {
    Tol::witness()
}

fn pt<T: geom_core::Decide>(p: P) -> Point3<T> {
    Point3::new(T::from_f64(p[0]), T::from_f64(p[1]), T::from_f64(p[2]))
}

/// [`neck_in`], as built.
pub(crate) fn neck<T: geom_core::Decide + crate::props::AtRestPolicy>(d: f64) -> Built<T> {
    neck_in(d, POSES[0])
}

/// **The neck prism at `d`**, placed by `at`, its faces by name: `X` the
/// top cap, `Xb` the bottom one, `Y` the wall over `PA`, `Z` the cylinder
/// over the arc, `W` over `BC`, `V` over `CP`.
pub(crate) fn neck_in<T: geom_core::Decide + crate::props::AtRestPolicy>(
    d: f64,
    at: Pose,
) -> Built<T> {
    let vec = |v: P| -> Vec3<T> {
        let v = (at.turn)(v);
        Vec3::new(T::from_f64(v[0]), T::from_f64(v[1]), T::from_f64(v[2]))
    };
    let c = [-0.5, d / 2.0];
    let rho = 0.5 * (1.0 + d * d).sqrt();
    let theta_a = (-d / 2.0).atan2(0.5);
    let corners: Vec<(&'static str, P)> = vec![
        ("Pb", [-2.0, 0.0, 0.0]),
        ("Ab", [0.0, 0.0, 0.0]),
        ("Bb", [-1.0, d, 0.0]),
        ("Cb", [-2.0, 1.0, 0.0]),
        ("Pt", [-2.0, 0.0, 1.0]),
        ("At", [0.0, 0.0, 1.0]),
        ("Bt", [-1.0, d, 1.0]),
        ("Ct", [-2.0, 1.0, 1.0]),
    ];
    let faces: &Faces = &[
        ("Y", &["Pb", "Ab", "At", "Pt"]),
        ("Z", &["Ab", "Bb", "Bt", "At"]),
        ("W", &["Bb", "Cb", "Ct", "Bt"]),
        ("V", &["Cb", "Pb", "Pt", "Ct"]),
        ("X", &["Pt", "At", "Bt", "Ct"]),
        ("Xb", &["Pb", "Cb", "Bb", "Ab"]),
    ];
    let corners: Vec<(&'static str, P)> =
        corners.iter().map(|&(n, p)| (n, (at.place)(p))).collect();
    // The cycles outlive the build: leaked, a few names per test.
    let faces: Vec<(&'static str, &'static [&'static str])> = faces
        .iter()
        .map(|&(name, cycle)| {
            let mut cycle = cycle.to_vec();
            if at.mirrored {
                cycle.reverse();
            }
            (name, &*Box::leak(cycle.into_boxed_slice()))
        })
        .collect();
    let pos: BTreeMap<&str, P> = corners.iter().copied().collect();
    let arc = |z: f64, ccw: bool| -> EdgeCurveSpec<T> {
        let up = if ccw == at.mirrored { -1.0 } else { 1.0 };
        let circle = Curve3::circle(
            pt::<T>((at.place)([c[0], c[1], z])),
            vec([0.0, 0.0, up]),
            geom_core::Size::fixture(T::from_f64(rho)),
            vec([1.0, 0.0, 0.0]),
        );
        let (t0, t1) = if ccw {
            (theta_a, theta_a + core::f64::consts::PI)
        } else {
            (-(theta_a + core::f64::consts::PI), -theta_a)
        };
        EdgeCurveSpec::arc_of_circle(
            geom_brep::StatedCurve::new(circle),
            T::from_f64(t0),
            T::from_f64(t1),
        )
        .unwrap()
    };
    let spec = |a: &str, b: &str| -> EdgeCurveSpec<T> {
        match (a, b) {
            ("Ab", "Bb") => arc(0.0, true),
            ("Bb", "Ab") => arc(0.0, false),
            ("At", "Bt") => arc(1.0, true),
            ("Bt", "At") => arc(1.0, false),
            _ => EdgeCurveSpec::line_between(pt(pos[a]), pt(pos[b])),
        }
    };
    let (
        Built {
            mut body,
            faces: names,
            vertices,
        },
        _,
    ) = topology::<T>(&corners, &faces, &spec);
    crate::test_support_fixtures::plane_every_face(&mut body, tol());
    let cyl = Surface::Cylinder {
        frame: geom::Frame::new(
            pt::<T>((at.place)([c[0], c[1], 0.0])),
            vec([0.0, 0.0, 1.0]),
            vec([1.0, 0.0, 0.0]),
        ),
        radius: geom::Radius::fixture(T::from_f64(rho), tol()),
    };
    body.set_face_surface(
        names["Z"],
        FaceSurface::New {
            surface: cyl,
            sense: geom_brep::FaceSense::ALONG,
        },
    )
    .unwrap();
    // Every edge described as its two faces' intersection.
    let edges: Vec<EdgeKey> = body.edges().map(|(k, _)| k).collect();
    for e in edges {
        let (s1, s2) = crate::readback::edge_sides(&body, e).unwrap().surfaces();
        let curve = body.get_edge(e).unwrap().curve;
        let cert = body.get_curve_geom(curve).unwrap().certified().unwrap();
        let (carrier, (t0, t1)) = (cert.carrier().clone(), cert.params());
        let mid = carrier.eval(geom::mid_param(t0, t1));
        let spec = EdgeCurveSpec {
            description: EdgeDescriptionSpec::Intersection {
                pair: SurfacePair::new(s1, s2),
                selector: geom_brep::CurveSelector::Witness(mid),
            },
            carrier: geom_brep::StatedCurve::new(carrier),
            param_start: t0,
            param_end: t1,
        };
        body.set_edge_curve(e, spec, tol()).unwrap();
    }
    crate::pcurves::mint_pcurves(&mut body, tol()).expect("pcurves");
    Built {
        body,
        faces: names,
        vertices,
    }
}
