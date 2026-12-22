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

fn tol() -> Tol {
    Tol::witness()
}

fn pt<T: geom_core::Decide>(p: P) -> Point3<T> {
    Point3::new(T::from_f64(p[0]), T::from_f64(p[1]), T::from_f64(p[2]))
}

/// **Where the neck is built**: each point stated at `place` and each
/// direction turned by `turn`, its linear part, so a pose is a body
/// stated at its own coordinates.
#[derive(Clone, Copy)]
pub(crate) struct Place {
    pub(crate) name: &'static str,
    place: fn(P) -> P,
    turn: fn(P) -> P,
    /// A reflection: every face's cycle is run the other way, and every
    /// circle's normal turned about, so its parameter still runs along the
    /// stated arc.
    mirrored: bool,
}

/// 0.7 rad about `(1, 2, 3)`.
fn turn(w: P) -> P {
    let n = 14.0_f64.sqrt();
    let k = [1.0 / n, 2.0 / n, 3.0 / n];
    let (sin, cos) = geom_core::Real::sin_cos(0.7_f64);
    let dot = k[0] * w[0] + k[1] * w[1] + k[2] * w[2];
    let cross = [
        k[1] * w[2] - k[2] * w[1],
        k[2] * w[0] - k[0] * w[2],
        k[0] * w[1] - k[1] * w[0],
    ];
    core::array::from_fn(|i| w[i] * cos + cross[i] * sin + k[i] * dot * (1.0 - cos))
}

/// Across the plane through the origin with normal `(1, 2, 3)`.
fn mirror(w: P) -> P {
    let n = [1.0, 2.0, 3.0];
    let d = (0..3).map(|i| w[i] * n[i]).sum::<f64>() / 14.0;
    core::array::from_fn(|i| w[i] - 2.0 * d * n[i])
}

/// The five poses, the first as built.
pub(crate) const PLACES: [Place; 5] = [
    Place {
        name: "as built",
        place: |p| p,
        turn: |v| v,
        mirrored: false,
    },
    Place {
        name: "turned about a generic axis",
        place: |p| {
            let w = turn([p[0] - 0.3, p[1] + 0.2, p[2] - 0.1]);
            [w[0] + 0.3, w[1] - 0.2, w[2] + 0.1]
        },
        turn,
        mirrored: false,
    },
    Place {
        name: "a hundred units out",
        place: |p| [p[0] + 100.0, p[1] - 100.0, p[2] + 100.0],
        turn: |v| v,
        mirrored: false,
    },
    Place {
        name: "mirrored across a generic plane",
        place: mirror,
        turn: mirror,
        mirrored: true,
    },
    Place {
        name: "at non-dyadic coordinates",
        place: |p| [p[0] + 1.0 / 3.0, p[1] + 0.13, p[2] - 0.7],
        turn: |v| v,
        mirrored: false,
    },
];

/// [`neck_in`], as built.
pub(crate) fn neck<T: geom_core::Decide + crate::props::AtRestPolicy>(d: f64) -> Built<T> {
    neck_in(d, PLACES[0])
}

/// **The neck prism at `d`**, placed by `at`, its faces by name: `X` the
/// top cap, `Xb` the bottom one, `Y` the wall over `PA`, `Z` the cylinder
/// over the arc, `W` over `BC`, `V` over `CP`.
pub(crate) fn neck_in<T: geom_core::Decide + crate::props::AtRestPolicy>(
    d: f64,
    at: Place,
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
        EdgeCurveSpec::arc_of_circle(circle, T::from_f64(t0), T::from_f64(t1)).unwrap()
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
            carrier,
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
