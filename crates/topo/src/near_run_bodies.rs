//! **Closed solids with a face that is narrow beside a shared edge and
//! wide elsewhere along its line**, each with a control, read through
//! the verdict door ([`crate::clearance::embedded`]) at both scalars.
//!
//! In each body `S` leaves the plate `P` about their shared edge at a
//! sine of `5e-5` and is cut back to the width `a` over part of that
//! edge, so `S`'s boundary first ends `a` from the edge while its far
//! side stands a metre off. At `a = 1e-7` that first end is `5e-12`
//! above `P`, inside the band; at `a = 1e-3` it is `5e-8` above, five
//! bands (sizes at `ε = 1e-9`, [`scale`]). The pair `S`, `P` holds the shared edge and has to answer for
//! that end (`docs/DESIGN.md` `[topology.tiers]`): it is never
//! `Embedded` on the first and is `Embedded` on the second.
#![allow(clippy::unwrap_used, clippy::expect_used, clippy::panic)]

use crate::Body;
use crate::clearance::{Budgets, Embedding, EngineRefusal};
use crate::construction::{FaceSurface, MefSite, MevSite};
use crate::injective::CertificateArm;
use crate::test_support_fixtures::{describe_as_intersections, line, plane_every_face};
use crate::{EdgeKey, FaceKey, HalfEdgeKey, VertexKey};
use geom_core::{Band, Point3, Tol};
use std::collections::{BTreeMap, BTreeSet};

type P = [f64; 3];

/// A scalar the verdict door reads a body at.
trait Lane: geom_core::Certifies + geom_core::CertifiedBounds + crate::props::AtRestPolicy {}
impl<T: geom_core::Certifies + geom_core::CertifiedBounds + crate::props::AtRestPolicy> Lane for T {}

fn tol() -> Tol {
    Tol::witness()
}

fn pt<T: Lane>(p: P) -> Point3<T> {
    Point3::new(T::from_f64(p[0]), T::from_f64(p[1]), T::from_f64(p[2]))
}

/// A polyhedron's topology with its faces by name.
struct Built<T: Lane> {
    body: Body<T>,
    faces: BTreeMap<&'static str, FaceKey>,
}

type Faces = [(&'static str, &'static [&'static str])];
type Spec<'a, T> = dyn Fn(&str, &str) -> geom_brep::EdgeCurveSpec<T> + 'a;

/// A polyhedron by Euler ops from named corners and faces (each a CCW
/// cycle of corner names about its outward normal), every edge
/// `spec(from, to)` and every face on the seed's placeholder; with each
/// edge and its two corner names in the direction its spec was stated.
/// Greedy: struts along face cycles, a face closed by `mef` once one
/// edge of it is missing and its run is contiguous in the seed face's
/// loop.
fn topology<T: Lane>(
    corners: &[(&'static str, P)],
    faces: &Faces,
    spec: &Spec<'_, T>,
) -> (Built<T>, Vec<(EdgeKey, &'static str, &'static str)>) {
    let pos: BTreeMap<&str, P> = corners.iter().copied().collect();
    let t = tol();
    let nxt = |body: &Body<T>, he: HalfEdgeKey| body.get_half_edge(he).unwrap().next;
    let start = |body: &Body<T>, he: HalfEdgeKey| body.get_half_edge(he).unwrap().start;
    let mut made: Vec<(EdgeKey, &'static str, &'static str)> = Vec::new();
    let mut body = Body::<T>::new();
    let f0 = faces[0].1;
    let seed = body.mvfs(pt(pos[f0[0]]), true).unwrap();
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
    made.push((m.edge, f0[0], f0[1]));
    verts.insert(f0[1], m.vertex);
    let mut edges: BTreeSet<(&str, &str)> = BTreeSet::new();
    let ek = |a: &'static str, b: &'static str| if a < b { (a, b) } else { (b, a) };
    edges.insert(ek(f0[0], f0[1]));
    let mut closed: BTreeMap<&'static str, FaceKey> = BTreeMap::new();
    let mut guard = 0;
    while closed.len() < faces.len() - 1 {
        guard += 1;
        assert!(guard < 1000, "builder stuck: closed {:?}", closed.keys());
        // A face with one edge missing and a contiguous run is closed.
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
            made.push((face.edge, rot[0], rot[k - 1]));
            edges.insert(ek(rot[0], rot[k - 1]));
            closed.insert(name, face.face);
            progressed = true;
            break;
        }
        if progressed {
            continue;
        }
        // Else a strut along some face: its last edge present, its next
        // corner new.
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
                made.push((s.edge, b, c));
                verts.insert(c, s.vertex);
                edges.insert(ek(b, c));
                progressed = true;
                break 'outer;
            }
        }
        assert!(progressed, "no move: closed {:?}", closed.keys());
    }
    let last = faces
        .iter()
        .find(|(n, _)| !closed.contains_key(n))
        .unwrap()
        .0;
    closed.insert(last, big);
    (
        Built {
            body,
            faces: closed,
        },
        made,
    )
}

/// **Where a plane-faced body is built**: its corners are moved before
/// it is built, so each pose is a body stated at its own coordinates.
#[derive(Clone, Copy)]
struct Pose {
    name: &'static str,
    map: fn(P) -> P,
    /// A reflection: every face's cycle is then run the other way.
    mirrored: bool,
}

fn turned(p: P) -> P {
    // 0.7 rad about (1, 2, 3) through (0.3, −0.2, 0.1).
    let n = 14.0_f64.sqrt();
    let k = [1.0 / n, 2.0 / n, 3.0 / n];
    let c = [0.3, -0.2, 0.1];
    let w = [p[0] - c[0], p[1] - c[1], p[2] - c[2]];
    let (sin, cos) = 0.7_f64.sin_cos();
    let dot = k[0] * w[0] + k[1] * w[1] + k[2] * w[2];
    let cross = [
        k[1] * w[2] - k[2] * w[1],
        k[2] * w[0] - k[0] * w[2],
        k[0] * w[1] - k[1] * w[0],
    ];
    core::array::from_fn(|i| c[i] + w[i] * cos + cross[i] * sin + k[i] * dot * (1.0 - cos))
}

fn mirrored(p: P) -> P {
    // Across the plane through (0.1, −0.2, 0.3) with normal (1, 2, 3).
    let c = [0.1, -0.2, 0.3];
    let n = [1.0, 2.0, 3.0];
    let d = (0..3).map(|i| (p[i] - c[i]) * n[i]).sum::<f64>() / 14.0;
    core::array::from_fn(|i| p[i] - 2.0 * d * n[i])
}

const POSES: [Pose; 5] = [
    Pose {
        name: "as built",
        map: |p| p,
        mirrored: false,
    },
    Pose {
        name: "turned about a generic axis",
        map: turned,
        mirrored: false,
    },
    Pose {
        name: "a hundred units out",
        map: |p| [p[0] + 100.0, p[1] - 100.0, p[2] + 100.0],
        mirrored: false,
    },
    Pose {
        name: "mirrored across a generic plane",
        map: mirrored,
        mirrored: true,
    },
    Pose {
        name: "at non-dyadic coordinates",
        map: |p| [p[0] + 1.0 / 3.0, p[1] + 0.13, p[2] - 0.7],
        mirrored: false,
    },
];

/// A plane-faced body in `pose`: straight edges, a Newell plane on
/// every face, every edge described as its two faces' intersection.
fn polyhedron<T: Lane>(corners: &[(&'static str, P)], faces: &Faces, pose: Pose) -> Built<T> {
    let corners: Vec<(&'static str, P)> =
        corners.iter().map(|&(n, p)| (n, (pose.map)(p))).collect();
    let reversed: Vec<(&'static str, Vec<&'static str>)> = faces
        .iter()
        .map(|&(name, cycle)| {
            let mut cycle = cycle.to_vec();
            if pose.mirrored {
                cycle.reverse();
            }
            (name, cycle)
        })
        .collect();
    // The cycles outlive the build: leaked, a few names per test.
    let faces: Vec<(&'static str, &'static [&'static str])> = reversed
        .into_iter()
        .map(|(name, cycle)| (name, &*Box::leak(cycle.into_boxed_slice())))
        .collect();
    let pos: BTreeMap<&str, P> = corners.iter().copied().collect();
    let spec = |a: &str, b: &str| line(pt::<T>(pos[a]), pt::<T>(pos[b]));
    let (mut built, _) = topology(&corners, &faces, &spec);
    plane_every_face(&mut built.body, tol());
    describe_as_intersections(&mut built.body, tol());
    built
}

/// The bodies' sizes are stated at `ε = 1e-9` and scaled to the run's
/// ε: the sine and the narrow width each by the root of the ratio, so
/// the first end's height over the plate keeps its count of bands.
fn scale() -> f64 {
    (tol().eps() / 1e-9).sqrt()
}

/// The sine at which `S` leaves `P`: `5e-5` at `ε = 1e-9`.
fn sine() -> f64 {
    5e-5 * scale()
}

/// The narrow arm's width in band: its end `5e-4` of the band over `P`.
fn in_band() -> f64 {
    1e-7 * scale()
}

/// The control's: its end five bands over `P`.
fn clear() -> f64 {
    1e-3 * scale()
}

/// `S`'s slope, its width `a` laid flat, and the height of the wall
/// that closes the body above the narrow arm.
fn slope(a_width: f64) -> (f64, f64, f64) {
    let sine = sine();
    let t = sine / (1.0 - sine * sine).sqrt();
    let a = a_width * (1.0 - sine * sine).sqrt();
    (t, a, a * t + (1.0 - a))
}

/// **The L**: `P` is `z = 0` over `[0, 2] × [0, 1]`; `S` leaves it about
/// the `x` axis, `a` across for `x` in `[0, 1]` and out to `y = 1` for
/// `x` in `[1, 2]`; `T` rises from `S`'s narrow far edge at 45° to the
/// back wall.
fn the_l<T: Lane>(a_width: f64, pose: Pose) -> Built<T> {
    let (t, a, h) = slope(a_width);
    polyhedron(
        &[
            ("P0", [0.0, 0.0, 0.0]),
            ("P1", [2.0, 0.0, 0.0]),
            ("P2", [2.0, 1.0, 0.0]),
            ("P3", [0.0, 1.0, 0.0]),
            ("S2", [2.0, 1.0, t]),
            ("S3", [1.0, 1.0, t]),
            ("S4", [1.0, a, a * t]),
            ("S5", [0.0, a, a * t]),
            ("T0", [0.0, 1.0, h]),
            ("T1", [1.0, 1.0, h]),
        ],
        &[
            ("S", &["P0", "P1", "S2", "S3", "S4", "S5"]),
            ("P", &["P0", "P3", "P2", "P1"]),
            ("T", &["S5", "S4", "T1", "T0"]),
            ("step", &["S4", "S3", "T1"]),
            ("end0", &["P0", "S5", "T0", "P3"]),
            ("end2", &["P1", "P2", "S2"]),
            ("back", &["P3", "T0", "T1", "S3", "S2", "P2"]),
        ],
        pose,
    )
}

const NOTCH_CORNERS: fn(f64) -> [(&'static str, P); 12] = |a_width| {
    let (t, a, h) = slope(a_width);
    [
        ("P0", [0.0, 0.0, 0.0]),
        ("P1", [2.0, 0.0, 0.0]),
        ("P2", [2.0, 1.0, 0.0]),
        ("P3", [0.0, 1.0, 0.0]),
        ("A0", [0.0, 1.0, t]),
        ("A1", [0.5, 1.0, t]),
        ("N0", [0.5, a, a * t]),
        ("N1", [1.5, a, a * t]),
        ("B1", [1.5, 1.0, t]),
        ("B2", [2.0, 1.0, t]),
        ("T0", [0.5, 1.0, h]),
        ("T1", [1.5, 1.0, h]),
    ]
};

const NOTCH_FACES: &Faces = &[
    ("S", &["P0", "P1", "B2", "B1", "N1", "N0", "A1", "A0"]),
    ("P", &["P0", "P3", "P2", "P1"]),
    ("T", &["N0", "N1", "T1", "T0"]),
    ("stepL", &["N0", "T0", "A1"]),
    ("stepR", &["N1", "B1", "T1"]),
    ("end0", &["P0", "A0", "P3"]),
    ("end2", &["P1", "P2", "B2"]),
    ("back", &["P3", "A0", "A1", "T0", "T1", "B1", "B2", "P2"]),
];

/// **The notch**: the narrow arm in the middle (`x` in `[0.5, 1.5]`),
/// wide arms both sides, so no vertex of the narrow end sits on an end
/// wall.
fn the_notch<T: Lane>(a_width: f64, pose: Pose) -> Built<T> {
    polyhedron(&NOTCH_CORNERS(a_width), NOTCH_FACES, pose)
}

/// **The taper**: `S`'s far edge runs from `P0`, on the shared edge, up
/// to `(1, a, a·t)`, so the narrow end meets the shared edge at one
/// end and hangs over `P` at the other; `T` holds that tapering edge.
fn the_taper<T: Lane>(a_width: f64, pose: Pose) -> Built<T> {
    let (t, a, h) = slope(a_width);
    // T's plane through P0, S4, T1; T0 at x = 0, y = 1 on it.
    let s4 = [1.0, a, a * t];
    let t1 = [1.0, 1.0, h];
    let n = [
        s4[1] * t1[2] - s4[2] * t1[1],
        s4[2] * t1[0] - s4[0] * t1[2],
        s4[0] * t1[1] - s4[1] * t1[0],
    ];
    polyhedron(
        &[
            ("P0", [0.0, 0.0, 0.0]),
            ("P1", [2.0, 0.0, 0.0]),
            ("P2", [2.0, 1.0, 0.0]),
            ("P3", [0.0, 1.0, 0.0]),
            ("S2", [2.0, 1.0, t]),
            ("S3", [1.0, 1.0, t]),
            ("S4", s4),
            ("T0", [0.0, 1.0, -n[1] / n[2]]),
            ("T1", t1),
        ],
        &[
            ("S", &["P0", "P1", "S2", "S3", "S4"]),
            ("P", &["P0", "P3", "P2", "P1"]),
            ("T", &["P0", "S4", "T1", "T0"]),
            ("step", &["S4", "S3", "T1"]),
            ("end0", &["P0", "T0", "P3"]),
            ("end2", &["P1", "P2", "S2"]),
            ("back", &["P3", "T0", "T1", "S3", "S2", "P2"]),
        ],
        pose,
    )
}

/// **The notch revolved**: the notch's `(x, y, z)` is the cylindrical
/// `(θ = −0.6·x, r = 1 + y, z)`, moved by `shift`. `P` is a plane
/// annular sector; `S` the flat cone leaving it about its inner arc at
/// the same sine, narrow over the middle of the sector; `T` the 45°
/// cone from `S`'s narrow far ARC up to the outer cylinder; the walls
/// in planes through the axis. The first end of `S` is an arc of two
/// cones, with two radial edges that end beside the shared arc.
fn the_revolved_notch<T: Lane>(a_width: f64, shift: P) -> Built<T> {
    use geom::{Curve3, Surface};
    use geom_core::Vec3;
    const K: f64 = 0.6;
    let (t, a, _) = slope(a_width);
    let local = NOTCH_CORNERS(a_width);
    let moved = |[x, y, z]: P| [x + shift[0], y + shift[1], z + shift[2]];
    let to3 = |[x, y, z]: P| {
        let (r, th) = (1.0 + y, -K * x);
        moved([r * th.cos(), r * th.sin(), z])
    };
    let corners: Vec<(&'static str, P)> = local.iter().map(|&(n, p)| (n, to3(p))).collect();
    let loc: BTreeMap<&str, P> = local.iter().copied().collect();
    // (radius, height, θ0, θ1) of an arc: both ends at one r and z.
    let arc_of = |p: P, q: P| {
        (p[1] == q[1] && p[2] == q[2] && p[0] != q[0])
            .then(|| (1.0 + p[1], p[2], -K * p[0], -K * q[0]))
    };
    let mid_of = |a_: &str, b_: &str| -> Point3<T> {
        let (p, q) = (loc[a_], loc[b_]);
        if arc_of(p, q).is_some() {
            pt(to3([f64::midpoint(p[0], q[0]), p[1], p[2]]))
        } else {
            let (u, v) = (to3(p), to3(q));
            pt(core::array::from_fn(|i| f64::midpoint(u[i], v[i])))
        }
    };
    let vec = |v: P| Vec3::new(T::from_f64(v[0]), T::from_f64(v[1]), T::from_f64(v[2]));
    let spec = |a_: &str, b_: &str| -> geom_brep::EdgeCurveSpec<T> {
        let (p, q) = (loc[a_], loc[b_]);
        match arc_of(p, q) {
            Some((r, z, th0, th1)) => {
                let (n, t0, t1) = if th0 < th1 {
                    ([0.0, 0.0, 1.0], th0, th1)
                } else {
                    ([0.0, 0.0, -1.0], -th0, -th1)
                };
                let c = Curve3::circle(
                    pt(moved([0.0, 0.0, z])),
                    vec(n),
                    T::from_f64(r),
                    vec([1.0, 0.0, 0.0]),
                );
                geom_brep::EdgeCurveSpec::arc_of_circle(c, T::from_f64(t0), T::from_f64(t1))
                    .expect("a circle")
            }
            None => line(pt(to3(p)), pt(to3(q))),
        }
    };
    let (mut built, edges) = topology(&corners, NOTCH_FACES, &spec);
    let tl = tol();
    let frame = |origin: P, axis: P, u: P| geom::Frame::new(pt(moved(origin)), vec(axis), vec(u));
    let wall = |th: f64, out: f64| Surface::Plane {
        frame: frame(
            [0.0; 3],
            [-th.sin() * out, th.cos() * out, 0.0],
            [0.0, 0.0, 1.0],
        ),
    };
    let z = [0.0, 0.0, 1.0];
    let x = [1.0, 0.0, 0.0];
    let surfaces: Vec<(&str, Surface<T>, bool)> = vec![
        (
            "P",
            Surface::Plane {
                frame: frame([0.0; 3], [0.0, 0.0, -1.0], x),
            },
            true,
        ),
        (
            "S",
            Surface::Cone {
                frame: frame([0.0, 0.0, -t], z, x),
                half_angle: T::from_f64((1.0 / t).atan()),
            },
            false,
        ),
        (
            "T",
            Surface::Cone {
                frame: frame([0.0, 0.0, a * t - 1.0 - a], z, x),
                half_angle: T::from_f64(core::f64::consts::FRAC_PI_4),
            },
            false,
        ),
        (
            "back",
            Surface::Cylinder {
                frame: frame([0.0; 3], z, x),
                radius: T::from_f64(2.0),
            },
            true,
        ),
        ("end0", wall(0.0, 1.0), true),
        ("stepL", wall(-0.5 * K, 1.0), true),
        ("stepR", wall(-1.5 * K, -1.0), true),
        ("end2", wall(-2.0 * K, -1.0), true),
    ];
    for (name, surface, sense) in surfaces {
        let f = built.faces[name];
        built
            .body
            .lifting_rechart_refusals_for_tests(|body| {
                body.set_face_surface(f, FaceSurface::New { surface, sense })
            })
            .unwrap_or_else(|e| panic!("surface of {name}: {e:?}"));
    }
    for (e, a_, b_) in edges {
        let (s1, s2) = crate::readback::edge_sides(&built.body, e)
            .unwrap()
            .surfaces();
        let mut sp = spec(a_, b_);
        sp.description = geom_brep::EdgeDescriptionSpec::Intersection {
            pair: geom_brep::SurfacePair::new(s1, s2),
            selector: geom_brep::CurveSelector::Witness(mid_of(a_, b_)),
        };
        built
            .body
            .lifting_rechart_refusals_for_tests(|body| body.set_edge_curve(e, sp, tl))
            .unwrap_or_else(|err| panic!("edge {a_}-{b_}: {err:?}"));
    }
    crate::pcurves::mint_pcurves(&mut built.body, tl).expect("pcurves");
    built
}

/// **The low step**: a block whose top steps up by `rise` at `x = 1`.
/// The riser is a wall `rise` tall, square to the two treads it joins.
fn the_step<T: Lane>(rise: f64, pose: Pose) -> Built<T> {
    let top = 1.0 + rise;
    polyhedron(
        &[
            ("A0", [0.0, 0.0, 0.0]),
            ("A1", [2.0, 0.0, 0.0]),
            ("A2", [2.0, 1.0, 0.0]),
            ("A3", [0.0, 1.0, 0.0]),
            ("L0", [0.0, 0.0, 1.0]),
            ("L1", [1.0, 0.0, 1.0]),
            ("L2", [1.0, 1.0, 1.0]),
            ("L3", [0.0, 1.0, 1.0]),
            ("H1", [1.0, 0.0, top]),
            ("H2", [1.0, 1.0, top]),
            ("H0", [2.0, 0.0, top]),
            ("H3", [2.0, 1.0, top]),
        ],
        &[
            ("S", &["L1", "H1", "H2", "L2"]),
            ("P", &["L0", "L1", "L2", "L3"]),
            ("high", &["H1", "H0", "H3", "H2"]),
            ("floor", &["A0", "A3", "A2", "A1"]),
            ("front", &["A0", "A1", "H0", "H1", "L1", "L0"]),
            ("back", &["A3", "L3", "L2", "H2", "H3", "A2"]),
            ("left", &["A0", "L0", "L3", "A3"]),
            ("right", &["A1", "A2", "H3", "H0"]),
        ],
        pose,
    )
}

fn budgets() -> Budgets {
    Budgets {
        max_cell_depth: crate::clearance::DEFAULT_MAX_CELL_DEPTH,
        max_cell_pairs: 65_536,
    }
}

/// What the door reads of `S` against `P`, and of the whole body, on
/// tier 3's own facts: a body tier 3 refuses is no row here.
fn read<T: Lane>(what: &str, built: &Built<T>) -> (Embedding, Embedding) {
    let band = Band::linear(tol()).unwrap();
    let geometric = crate::geometric(&built.body, tol())
        .unwrap_or_else(|e| panic!("{what}: tier 3 passes: {e:?}"));
    let pair = vec![built.faces["S"], built.faces["P"]];
    let all: Vec<FaceKey> = built.body.faces().map(|(k, _)| k).collect();
    (
        crate::clearance::embedded(&geometric, pair, band, budgets()).verdict,
        crate::clearance::embedded(&geometric, all, band, budgets()).verdict,
    )
}

/// The pair holding the shared edge refuses across it, at the departure.
fn refuses_at_the_edge(verdict: &Embedding) -> bool {
    matches!(
        verdict,
        Embedding::Refused(EngineRefusal::Uncertified {
            arm: CertificateArm::Departure,
            ..
        })
    )
}

/// `S` against `P` over one body, in band ([`in_band`]) and its control
/// ([`clear`]): the first never `Embedded`, by the pair's own refusal
/// across the shared edge, and the whole body never `Embedded`; the
/// second `Embedded`.
fn the_pair_answers<T: Lane>(what: &str, build: &dyn Fn(f64) -> Built<T>) {
    let scalar = core::any::type_name::<T>();
    let (pair, body) = read(what, &build(in_band()));
    assert!(
        refuses_at_the_edge(&pair),
        "{what} at {scalar}, in band: S against P refuses across their edge: {pair:?}"
    );
    assert!(
        !matches!(body, Embedding::Embedded),
        "{what} at {scalar}, in band: the body is never embedded: {body:?}"
    );
    let (pair, _) = read(what, &build(clear()));
    assert!(
        matches!(pair, Embedding::Embedded),
        "{what} at {scalar}, the control: S against P holds: {pair:?}"
    );
}

/// **A face in the band beside a shared edge beyond its first end is
/// never certified by the pair that holds the edge**, on the L, the
/// notch and the taper, in every pose of [`POSES`], at `f64` and at
/// `Interval`; each control holds. Red where the run is the face's far
/// side (`S` stands a metre from the edge's line and the pair
/// certifies), or the nearest part is read from above.
#[test]
fn a_face_in_the_band_beyond_its_first_end_is_never_certified_by_its_pair() {
    for pose in POSES {
        for (name, body) in [("the L", 0), ("the notch", 1), ("the taper", 2)] {
            let what = format!("{name}, {}", pose.name);
            fn one<T: Lane>(what: &str, body: usize, pose: Pose) {
                the_pair_answers::<T>(what, &|a| match body {
                    0 => the_l(a, pose),
                    1 => the_notch(a, pose),
                    _ => the_taper(a, pose),
                });
            }
            one::<f64>(&what, body, pose);
            one::<geom_core::Interval>(&what, body, pose);
        }
    }
}

/// **The same on cones**: the notch revolved, its narrow end an arc of
/// two cones with radial edges that end beside the shared arc, as built
/// and a hundred units out, at both scalars. Red as above, and where a
/// straight edge beside a shared circle is read through the circle's
/// chords alone (the control's near run then falls a bulge short).
#[test]
fn a_cone_face_in_the_band_beyond_its_first_end_is_never_certified_by_its_pair() {
    for (pose, shift) in [
        ("as built", [0.0; 3]),
        ("a hundred units out", [100.0, -100.0, 100.0]),
    ] {
        let what = format!("the revolved notch, {pose}");
        the_pair_answers::<f64>(&what, &|a| the_revolved_notch(a, shift));
        the_pair_answers::<geom_core::Interval>(&what, &|a| the_revolved_notch(a, shift));
    }
}

/// **A riser under a band tall is never certified against its tread,
/// at a right angle**: the low step with a rise of `0.8·K·ε`, in every
/// pose of [`POSES`] at both scalars. No point of the riser is more than
/// its height from the tread's plane, and the angle between them reads
/// one, not more. The same step `1.5·K·ε` tall holds. Red where the
/// two faces' sines are summed (a plane between the faces then reads
/// `√2` and the low riser certifies at 1.13 bands).
#[test]
fn a_riser_under_a_band_tall_is_never_certified_against_its_tread() {
    fn one<T: Lane>(pose: Pose) {
        let band = Band::linear(tol()).unwrap().escalate();
        let what = format!(
            "the step, {}, at {}",
            pose.name,
            core::any::type_name::<T>()
        );
        let (low, _) = read(&what, &the_step::<T>(0.8 * band, pose));
        assert!(
            !matches!(low, Embedding::Embedded),
            "{what}: 0.8 of the band tall: {low:?}"
        );
        let (clear, _) = read(&what, &the_step::<T>(1.5 * band, pose));
        assert!(
            matches!(clear, Embedding::Embedded),
            "{what}: 1.5 bands tall: {clear:?}"
        );
    }
    for pose in POSES {
        one::<f64>(pose);
        one::<geom_core::Interval>(pose);
    }
}

/// **A control holds whole**: the L, the notch and the revolved notch
/// with the narrow end five bands clear are `Embedded` over every pair,
/// at `f64`, as built, a hundred units out and at non-dyadic
/// coordinates. Two of their walls are read by parts that pass beside a
/// shared edge's end and run on past it:
/// - the L's end wall has a vertex hanging five bands over its own
///   foot, an edge that passes under the low end of the slanted edge the
///   wall shares with the next. The wall's run from that edge is those
///   five bands; read off the slanted edge's line alone it is none;
/// - the revolved notch's outer cylinder has a rim passing `5e-5` under
///   the low end of a ruling it shares with a step wall, nearer than the
///   rim's pieces' bulge. Its run from the ruling is that `5e-5`, the
///   ruling read about the rim's whole circle; by chords alone it is
///   none.
///
/// Not asserted, and the same on this unit's base: the taper runs out
/// of depth between `T` and `P` in every pose, and the L and the notch
/// between `P` and a step wall when turned or mirrored
/// (`work/embedwalk/a-plate-against-a-step-wall-runs-out-of-depth-turned-or-mirrored.md`).
#[test]
fn the_controls_are_embedded_whole() {
    let holds = |what: &str, built: &Built<f64>| {
        let (_, body) = read(what, built);
        assert!(matches!(body, Embedding::Embedded), "{what}: {body:?}");
    };
    for pose in [POSES[0], POSES[2], POSES[4]] {
        holds(&format!("the L, {}", pose.name), &the_l(clear(), pose));
        holds(
            &format!("the notch, {}", pose.name),
            &the_notch(clear(), pose),
        );
    }
    holds("the revolved notch", &the_revolved_notch(clear(), [0.0; 3]));
    holds(
        "the revolved notch, a hundred units out",
        &the_revolved_notch(clear(), [100.0, -100.0, 100.0]),
    );
}
