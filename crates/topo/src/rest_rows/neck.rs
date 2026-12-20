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

use std::collections::{BTreeMap, BTreeSet};

use geom::{Curve3, Surface};
use geom_brep::{EdgeCurveSpec, EdgeDescriptionSpec, SurfacePair};
use geom_core::{Point3, Tol, Vec3};

use crate::Body;
use crate::construction::{FaceSurface, MefSite, MevSite};
use crate::{EdgeKey, FaceKey, HalfEdgeKey, VertexKey};

type P = [f64; 3];
/// A body with its faces and corners by name.
pub(crate) struct Built<T: geom_core::Real> {
    pub(crate) body: Body<T>,
    pub(crate) faces: BTreeMap<&'static str, FaceKey>,
    pub(crate) vertices: BTreeMap<&'static str, VertexKey>,
}

type Faces = [(&'static str, &'static [&'static str])];

fn tol() -> Tol {
    Tol::witness()
}

fn pt<T: geom_core::Decide>(p: P) -> Point3<T> {
    Point3::new(T::from_f64(p[0]), T::from_f64(p[1]), T::from_f64(p[2]))
}

/// **A polyhedron's topology by Euler ops** from named corners and faces
/// (each a CCW cycle about its outward normal), every edge `spec(from,
/// to)`: greedy, a face closed by `mef` once one edge of it is missing.
fn topology<T: geom_core::Decide + crate::props::AtRestPolicy>(
    corners: &[(&'static str, P)],
    faces: &Faces,
    spec: &dyn Fn(&str, &str) -> EdgeCurveSpec<T>,
) -> Built<T> {
    let pos: BTreeMap<&str, P> = corners.iter().copied().collect();
    let t = tol();
    let nxt = |body: &Body<T>, he: HalfEdgeKey| body.get_half_edge(he).unwrap().next;
    let start = |body: &Body<T>, he: HalfEdgeKey| body.get_half_edge(he).unwrap().start;
    let mut body = Body::new();
    let f0 = faces[0].1;
    let seed = body
        .mvfs(pt(pos[f0[0]]), geom_brep::FaceSense::ALONG)
        .unwrap();
    let big = seed.face;
    let mut verts: BTreeMap<&'static str, VertexKey> = BTreeMap::new();
    verts.insert(f0[0], seed.vertex);
    let m = body
        .mev(
            MevSite::Lone {
                r#loop: seed.r#loop,
            },
            pt(pos[f0[1]]),
            spec(f0[0], f0[1]),
            t,
        )
        .unwrap();
    verts.insert(f0[1], m.vertex);
    let mut edges: BTreeSet<(&str, &str)> = BTreeSet::new();
    let ek = |a: &'static str, b: &'static str| if a < b { (a, b) } else { (b, a) };
    edges.insert(ek(f0[0], f0[1]));
    let mut closed: BTreeMap<&'static str, FaceKey> = BTreeMap::new();
    let mut guard = 0;
    while closed.len() < faces.len() - 1 {
        guard += 1;
        assert!(guard < 1000, "builder stuck");
        let mut progressed = false;
        for &(name, cyc) in faces {
            if closed.contains_key(name) || !cyc.iter().all(|c| verts.contains_key(c)) {
                continue;
            }
            let k = cyc.len();
            let missing: Vec<usize> = (0..k)
                .filter(|&i| !edges.contains(&ek(cyc[i], cyc[(i + 1) % k])))
                .collect();
            if missing.len() != 1 {
                continue;
            }
            let r = (missing[0] + 1) % k;
            let rot: Vec<&'static str> = (0..k).map(|i| cyc[(r + i) % k]).collect();
            let Some(he1) = body.find_half_edge(big, verts[rot[0]], verts[rot[1]]) else {
                continue;
            };
            let mut he = he1;
            let mut ok = true;
            for corner in &rot[..k - 1] {
                if start(&body, he) != verts[corner] {
                    ok = false;
                    break;
                }
                he = nxt(&body, he);
            }
            if !ok || start(&body, he) != verts[rot[k - 1]] {
                continue;
            }
            let face = body
                .lifting_rechart_refusals_for_tests(|body| {
                    body.mef(
                        MefSite::Chords { he1, he2: he },
                        spec(rot[0], rot[k - 1]),
                        FaceSurface::Inherit,
                        t,
                    )
                })
                .unwrap();
            edges.insert(ek(rot[0], rot[k - 1]));
            closed.insert(name, face.face);
            progressed = true;
            break;
        }
        if progressed {
            continue;
        }
        'outer: for &(name, cyc) in faces {
            if closed.contains_key(name) {
                continue;
            }
            let k = cyc.len();
            for i in 0..k {
                let (a, b, c) = (cyc[(i + k - 1) % k], cyc[i], cyc[(i + 1) % k]);
                if verts.contains_key(c) || !edges.contains(&ek(a, b)) {
                    continue;
                }
                let Some(inb) = body.find_half_edge(big, verts[a], verts[b]) else {
                    continue;
                };
                let h = nxt(&body, inb);
                let s = body
                    .mev(MevSite::Fan { he1: h, he2: h }, pt(pos[c]), spec(b, c), t)
                    .unwrap();
                verts.insert(c, s.vertex);
                edges.insert(ek(b, c));
                progressed = true;
                break 'outer;
            }
        }
        assert!(progressed, "no move");
    }
    let last = faces
        .iter()
        .find(|(n, _)| !closed.contains_key(n))
        .unwrap()
        .0;
    closed.insert(last, big);
    Built {
        body,
        faces: closed,
        vertices: verts,
    }
}

/// **The neck prism at `d`**, its faces by name: `X` the top cap, `Xb`
/// the bottom one, `Y` the wall over `PA`, `Z` the cylinder over the
/// arc, `W` over `BC`, `V` over `CP`.
pub(crate) fn neck<T: geom_core::Decide + crate::props::AtRestPolicy>(d: f64) -> Built<T> {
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
    let pos: BTreeMap<&str, P> = corners.iter().copied().collect();
    let arc = |z: f64, ccw: bool| -> EdgeCurveSpec<T> {
        let n: Vec3<T> = if ccw { Vec3::unit_z() } else { -Vec3::unit_z() };
        let circle = Curve3::circle(
            pt::<T>([c[0], c[1], z]),
            n,
            geom_core::Size::fixture(T::from_f64(rho)),
            Vec3::<T>::unit_x(),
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
    let Built {
        mut body,
        faces: names,
        vertices,
    } = topology::<T>(&corners, faces, &spec);
    crate::test_support_fixtures::plane_every_face(&mut body, tol());
    let cyl = Surface::Cylinder {
        frame: geom::Frame::new(
            pt::<T>([c[0], c[1], 0.0]),
            Vec3::<T>::unit_z(),
            Vec3::<T>::unit_x(),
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
