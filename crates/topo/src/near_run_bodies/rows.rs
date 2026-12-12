//! **Closed solids with a face that is narrow beside a shared edge and
//! wide elsewhere along its line**, each with a control, read through
//! the verdict door ([`crate::clearance::embedded`]). The file is
//! compiled once per scalar, under a module that names its `Scalar`
//! (`at_f64`, `at_interval`): the rows are stated at those two scalars
//! and are generic over none.
//!
//! In each body `S` leaves the plate `P` about their shared edge at a
//! sine of `5e-5` and is cut back to the width `a` over part of that
//! edge, so `S`'s boundary first ends `a` from the edge while its far
//! side stands a metre off. At `a = 2e-7` that first end is `1e-11`
//! above `P`, inside the band; at `a = 1e-3` it is `5e-8` above, five
//! bands (sizes at `ε = 1e-9`; [`in_band`] and [`clear`] at any). The pair `S`, `P` holds the shared edge and has to answer for
//! that end (`docs/DESIGN.md` `[topology.tiers]`): it is never
//! `Embedded` on the first and is `Embedded` on the second.
#![allow(clippy::unwrap_used, clippy::expect_used, clippy::panic)]

use crate::Body;
use crate::clearance::{Budgets, CertificateArm, Embedding, EngineRefusal};
use crate::construction::{FaceSurface, MefSite, MevSite};
use crate::test_support_fixtures::{describe_as_intersections, line, plane_every_face};
use crate::{EdgeKey, FaceKey, HalfEdgeKey, VertexKey};
use geom_core::{Band, Point3, Real as _, Tol};
use std::collections::{BTreeMap, BTreeSet};

type P = [f64; 3];

use super::{SCALAR, Scalar as T};

fn tol() -> Tol {
    Tol::witness()
}

fn pt(p: P) -> Point3<T> {
    Point3::new(T::from_f64(p[0]), T::from_f64(p[1]), T::from_f64(p[2]))
}

/// A polyhedron's topology with its faces by name.
struct Built {
    body: Body<T>,
    faces: BTreeMap<&'static str, FaceKey>,
}

type Faces = [(&'static str, &'static [&'static str])];
type Spec<'a> = dyn Fn(&str, &str) -> geom_brep::EdgeCurveSpec<T> + 'a;

/// A polyhedron by Euler ops from named corners and faces (each a CCW
/// cycle of corner names about its outward normal), every edge
/// `spec(from, to)` and every face on the seed's placeholder; with each
/// edge and its two corner names in the direction its spec was stated.
/// Greedy: struts along face cycles, a face closed by `mef` once one
/// edge of it is missing and its run is contiguous in the seed face's
/// loop.
fn topology(
    corners: &[(&'static str, P)],
    faces: &Faces,
    spec: &Spec<'_>,
) -> (Built, Vec<(EdgeKey, &'static str, &'static str)>) {
    let pos: BTreeMap<&str, P> = corners.iter().copied().collect();
    let t = tol();
    let nxt = |body: &Body<T>, he: HalfEdgeKey| body.get_half_edge(he).unwrap().next;
    let start = |body: &Body<T>, he: HalfEdgeKey| body.get_half_edge(he).unwrap().start;
    let mut made: Vec<(EdgeKey, &'static str, &'static str)> = Vec::new();
    let mut body = Body::new();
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

/// **The poses a row reads**: all of [`POSES`], and the body as built
/// alone at an ε under `1e-9`. There a Newell plane through corners a
/// hundred units out does not close within the band at `Interval`
/// (`newell_plane_residual` is indeterminate at `1e-12`), so the posed
/// body is not built at all.
fn poses() -> Vec<Pose> {
    if tol().eps() < 1e-9 {
        vec![POSES[0]]
    } else {
        POSES.to_vec()
    }
}

/// A plane-faced body in `pose`: straight edges, a Newell plane on
/// every face, every edge described as its two faces' intersection.
fn polyhedron(corners: &[(&'static str, P)], faces: &Faces, pose: Pose) -> Built {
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
    let spec = |a: &str, b: &str| line(pt(pos[a]), pt(pos[b]));
    let (mut built, _) = topology(&corners, &faces, &spec);
    plane_every_face(&mut built.body, tol());
    describe_as_intersections(&mut built.body, tol());
    built
}

/// The band the run decides with, `K·ε`.
fn band() -> f64 {
    Band::linear(tol()).unwrap().escalate()
}

/// The sine at which `S` leaves `P`: `5e-5`, and more at an ε past
/// `1e-9`, by the root of the ratio, so that the control's narrow arm
/// stays narrow.
fn sine() -> f64 {
    5e-5 * (tol().eps() / 1e-9).sqrt().max(1.0)
}

/// The narrow arm's width in band: twenty bands, the least a door
/// builds comfortably, so its end stands a thousandth of the band over
/// `P` at `ε = 1e-9`.
fn in_band() -> f64 {
    20.0 * band()
}

/// The control's: its end five bands over `P`.
fn clear() -> f64 {
    5.0 * band() / sine()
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
fn the_l(a_width: f64, pose: Pose) -> Built {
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
fn the_notch(a_width: f64, pose: Pose) -> Built {
    polyhedron(&NOTCH_CORNERS(a_width), NOTCH_FACES, pose)
}

/// **The taper**: `S`'s far edge runs from `P0`, on the shared edge, up
/// to `(1, a, a·t)`, so the narrow end meets the shared edge at one
/// end and hangs over `P` at the other; `T` holds that tapering edge.
fn the_taper(a_width: f64, pose: Pose) -> Built {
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
fn the_revolved_notch(a_width: f64, shift: P) -> Built {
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
                    geom_core::Size::fixture(T::from_f64(r)),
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
                half_angle: geom::HalfAngle::fixture(T::from_f64((1.0 / t).atan())),
            },
            false,
        ),
        (
            "T",
            Surface::Cone {
                frame: frame([0.0, 0.0, a * t - 1.0 - a], z, x),
                half_angle: geom::HalfAngle::fixture(T::from_f64(core::f64::consts::FRAC_PI_4)),
            },
            false,
        ),
        (
            "back",
            Surface::Cylinder {
                frame: frame([0.0; 3], z, x),
                radius: geom::Radius::fixture(T::from_f64(2.0), tol()),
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

fn budgets() -> Budgets {
    Budgets {
        max_cell_depth: crate::clearance::DEFAULT_MAX_CELL_DEPTH,
        max_cell_pairs: 65_536,
    }
}

/// What the door reads of `S` against `P`, and of the whole body, on
/// tier 3's own facts: a body tier 3 refuses is no row here.
fn read(what: &str, built: &Built) -> (Embedding, Embedding) {
    read_pair(what, built, ["S", "P"])
}

/// [`read`] of the pair `faces`.
fn read_pair(what: &str, built: &Built, faces: [&str; 2]) -> (Embedding, Embedding) {
    let band = Band::linear(tol()).unwrap();
    let geometric = crate::geometric(&built.body, tol())
        .unwrap_or_else(|e| panic!("{what}: tier 3 passes: {e:?}"));
    let pair = faces.map(|name| built.faces[name]).to_vec();
    let all: Vec<FaceKey> = built.body.faces().map(|(k, _)| k).collect();
    (
        crate::clearance::embedded(&geometric, pair, band, budgets()).verdict,
        crate::clearance::embedded(&geometric, all, band, budgets()).verdict,
    )
}

/// The pair holding the shared edge refuses of its own reading: a part
/// of `S` within the band of `P`, by name (the asks beside what the two
/// share, before the walk); or, where the asks do not decide it, across
/// the edge at the departure, or on a budget.
fn refuses_at_the_edge(verdict: &Embedding) -> bool {
    matches!(
        verdict,
        Embedding::Refused(
            EngineRefusal::Sliver { near: Some(_), .. }
                | EngineRefusal::Uncertified {
                    arm: CertificateArm::Departure,
                    ..
                }
                | EngineRefusal::Budget { .. }
        )
    )
}

/// `S` against `P` over one body, in band ([`in_band`]) and its control
/// ([`clear`]): the first never `Embedded`, by the pair's own refusal
/// across the shared edge, and the whole body never `Embedded`; the
/// second `Embedded`.
fn the_pair_answers(what: &str, build: &dyn Fn(f64) -> Built) {
    let (pair, body) = read(what, &build(in_band()));
    assert!(
        refuses_at_the_edge(&pair),
        "{what} at {SCALAR}, in band: S against P refuses across their edge: {pair:?}"
    );
    assert!(
        !matches!(body, Embedding::Embedded),
        "{what} at {SCALAR}, in band: the body is never embedded: {body:?}"
    );
    let (pair, _) = read(what, &build(clear()));
    assert!(
        matches!(pair, Embedding::Embedded),
        "{what} at {SCALAR}, the control: S against P holds: {pair:?}"
    );
}

/// **A face in the band beside a shared edge beyond its first end is
/// never certified by the pair that holds the edge**, on the L, the
/// notch and the taper, in every pose of [`POSES`]; each control holds. Red where the run is the face's far
/// side (`S` stands a metre from the edge's line and the pair
/// certifies), or the nearest part is read from above.
#[test]
fn a_face_in_the_band_beyond_its_first_end_is_never_certified_by_its_pair() {
    for pose in poses() {
        the_pair_answers(&format!("the L, {}", pose.name), &|a| the_l(a, pose));
        the_pair_answers(&format!("the notch, {}", pose.name), &|a| {
            the_notch(a, pose)
        });
        the_pair_answers(&format!("the taper, {}", pose.name), &|a| {
            the_taper(a, pose)
        });
    }
}

/// **The same on cones**: the notch revolved, its narrow end an arc of
/// two cones with radial edges that end beside the shared arc, as built
/// and a hundred units out. Red as above, and where a
/// straight edge beside a shared circle is read through the circle's
/// chords alone (the control's near run then falls a bulge short).
#[test]
fn a_cone_face_in_the_band_beyond_its_first_end_is_never_certified_by_its_pair() {
    for (pose, shift) in [
        ("as built", [0.0; 3]),
        ("a hundred units out", [100.0, -100.0, 100.0]),
    ]
    .into_iter()
    .take(poses().len().min(2))
    {
        the_pair_answers(&format!("the revolved notch, {pose}"), &|a| {
            the_revolved_notch(a, shift)
        });
    }
}

/// **A wall whose foot passes under a band beneath the edge it shares
/// with the next is never certified against it, at a right angle.**
/// The L's end wall has a vertex hanging over its own foot, and that
/// foot passes under the low end of the slanted edge the wall shares
/// with `T`: the wall's run out from that edge to where it first ends
/// is the hang. At `0.8` of the band the pair refuses naming the foot,
/// a part of the wall within the band of the edge, with a distance found
/// between the two (no less than the hang), in every pose of [`POSES`]: no point of the wall beside that
/// end is more than the hang from `T`'s edge, and a right angle reads
/// one, not more. At `1.5` bands it holds. No edge of the body is shorter than
/// the band, which no door builds. Red where the run is the wall's far
/// side, or where a pair is read off one chord's line alone.
///
/// **Not red where the two faces' sines are summed**, measured: with the
/// sum put back the wall still refuses to `0.97` of the band and holds
/// from `1.05`. The edge is a crease, so the pair is read under one
/// face's carrier, where the other face's sine is the whole angle's and
/// nothing is summed; a plane between the faces is tried only where the
/// carrier is barred. The sum is held by the unit rows
/// (`a_wide_wedge_reads_one_under_the_plane_arm_and_its_sine_under_the_carriers`);
/// a body the plane arm decides is
/// `work/embed/no-body-row-holds-the-rate-under-a-plane-between-the-faces.md`.
#[test]
fn a_wall_whose_foot_passes_under_a_band_beneath_its_shared_edge_is_never_certified() {
    let band = band();
    // The hang is the narrow arm's width times `S`'s slope.
    let width = |hang: f64| hang / slope(0.0).0;
    for pose in poses() {
        let what = format!("the L's end wall, {}, at {SCALAR}", pose.name);
        let (low, _) = read_pair(&what, &the_l(width(0.8 * band), pose), ["T", "end0"]);
        let Embedding::Refused(EngineRefusal::Sliver {
            near: Some(part), ..
        }) = low
        else {
            panic!("{what}: hanging 0.8 of the band: a part in the band: {low:?}")
        };
        assert!(
            part.length.1 >= 0.8 * band * (1.0 - 1e-9) && part.length.1 < band,
            "{what}: a distance found, no less than the hang and inside the band: {part:?}"
        );
        let (clear, _) = read_pair(&what, &the_l(width(1.5 * band), pose), ["T", "end0"]);
        assert!(
            matches!(clear, Embedding::Embedded),
            "{what}: hanging 1.5 bands: {clear:?}"
        );
    }
}

/// **A control holds whole**: the L, the notch and the revolved notch
/// (at `f64` the revolved notch is refused on main by the walk's corner
/// cut,
/// `work/embedchart/a-corner-cut-along-an-edge-to-a-convex-corner-leaves-a-half-no-depth-presents.md`:
/// that refusal, at the departure across an edge, is let stand at the
/// assertion until it lands, and no other)
/// with the narrow end five bands clear are `Embedded` over every pair,
/// as built, a hundred units out and at non-dyadic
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
///
/// At an ε under `1e-9` only the L and the notch as built are read. At
/// `1e-12` the L a hundred units out (at `Interval`) and the revolved
/// notch (at `f64`) are refused at the departure across an edge of two
/// step walls, and are on this unit's base, with the same message.
#[test]
fn the_controls_are_embedded_whole() {
    let holds = |what: &str, built: &Built| {
        let (_, body) = read(what, built);
        assert!(matches!(body, Embedding::Embedded), "{what}: {body:?}");
    };
    let tight = tol().eps() < 1e-9;
    for pose in [POSES[0], POSES[2], POSES[4]] {
        if tight && pose.name != POSES[0].name {
            continue;
        }
        holds(&format!("the L, {}", pose.name), &the_l(clear(), pose));
        holds(
            &format!("the notch, {}", pose.name),
            &the_notch(clear(), pose),
        );
    }
    if tight {
        return;
    }
    // The revolved notch at `f64` may meet the walk's corner cut
    // (`work/embedchart/a-corner-cut-along-an-edge-to-a-convex-corner-leaves-a-half-no-depth-presents.md`,
    // ported as a row by `embedchart/corner-cut-far-vertex`): that
    // refusal, and only it, is let stand here until it lands; at
    // `Interval` the body holds.
    let holds_or_the_corner_cut = |what: &str, built: &Built| {
        let (_, body) = read(what, built);
        let corner_cut = SCALAR == "f64"
            && matches!(
                body,
                Embedding::Refused(EngineRefusal::Uncertified {
                    arm: CertificateArm::Departure,
                    shared: crate::clearance::SharedCell::Edge(_),
                    ..
                })
            );
        assert!(
            matches!(body, Embedding::Embedded) || corner_cut,
            "{what}: {body:?}"
        );
    };
    holds_or_the_corner_cut("the revolved notch", &the_revolved_notch(clear(), [0.0; 3]));
    holds_or_the_corner_cut(
        "the revolved notch, a hundred units out",
        &the_revolved_notch(clear(), [100.0, -100.0, 100.0]),
    );
}

/// **The start of a near run's bracket is a structure constant**: with
/// every curved edge first cut in two, four or eight pieces
/// ([`geom_brep::with_near_run_start`]) the L and the revolved notch
/// read as [`the_pair_answers`] says, and the L's hanging wall refuses
/// in the band at 0.8 of it and holds at 1.5, as built. The revolved
/// notch's arcs are the curved edges a start changes.
#[test]
fn the_verdicts_are_the_same_from_two_four_and_eight_pieces() {
    let band = band();
    let width = |hang: f64| hang / slope(0.0).0;
    for halvings in [1, 2, 3] {
        geom_brep::with_near_run_start(halvings, || {
            let what = format!("from {} pieces", 1 << halvings);
            the_pair_answers(&format!("the L, {what}"), &|a| the_l(a, POSES[0]));
            the_pair_answers(&format!("the revolved notch, {what}"), &|a| {
                the_revolved_notch(a, [0.0; 3])
            });
            let (low, _) = read_pair(&what, &the_l(width(0.8 * band), POSES[0]), ["T", "end0"]);
            assert!(
                matches!(
                    low,
                    Embedding::Refused(EngineRefusal::Sliver { near: Some(_), .. })
                ),
                "{what}: the wall hanging 0.8 of the band: {low:?}"
            );
            let (clear, _) = read_pair(&what, &the_l(width(1.5 * band), POSES[0]), ["T", "end0"]);
            assert!(
                matches!(clear, Embedding::Embedded),
                "{what}: the wall hanging 1.5 bands: {clear:?}"
            );
        });
    }
}

/// **The tongue** (as `embed/wedge-clears`' tongue rows build it): a
/// slab `[0,4]×[−1,1]×[−1,0]` whose top `A` (`z = 0`) carries a thin
/// wedge under `B` (`z = t·y`, `t = h/y0`) over `[0,1]×[0,1] ∪
/// [1,4]×[y0,1]`. `A` and `B` share `S`, `(0,0,0)–(1,0,0)`. `B`'s edge
/// `T`, `y = y0, z = h` over `x ∈ [xt, 4]`, meets nothing `A` and `B`
/// share and stands `h` over `A`, closed beneath by the wall `F` (its
/// foot on `A` at `y = y0·(1 + w)`) and the triangle `G`.
fn the_tongue(h: f64, y0: f64, w: f64, xt: f64) -> Built {
    let t = h / y0;
    polyhedron(
        &[
            ("L0", [0.0, -1.0, -1.0]),
            ("L1", [4.0, -1.0, -1.0]),
            ("L2", [4.0, 1.0, -1.0]),
            ("L3", [0.0, 1.0, -1.0]),
            ("U0", [0.0, -1.0, 0.0]),
            ("U1", [4.0, -1.0, 0.0]),
            ("S0", [0.0, 0.0, 0.0]),
            ("S1", [1.0, 0.0, 0.0]),
            ("Ga", [1.0 + (xt - 1.0) * (1.0 + w), y0 * (1.0 + w), 0.0]),
            ("Tb", [xt, y0, h]),
            ("Fa", [4.0, y0 * (1.0 + w), 0.0]),
            ("Te", [4.0, y0, h]),
            ("K0", [0.0, 1.0, t]),
            ("K1", [4.0, 1.0, t]),
        ],
        &[
            ("bottom", &["L0", "L3", "L2", "L1"]),
            ("front", &["L0", "L1", "U1", "U0"]),
            ("back", &["L2", "L3", "K0", "K1"]),
            ("left", &["L0", "U0", "S0", "K0", "L3"]),
            ("right", &["L1", "L2", "K1", "Te", "Fa", "U1"]),
            ("A", &["U0", "U1", "Fa", "Ga", "S1", "S0"]),
            ("F", &["Ga", "Fa", "Te", "Tb"]),
            ("G", &["S1", "Ga", "Tb"]),
            ("B", &["S0", "S1", "Tb", "Te", "K1", "K0"]),
        ],
        POSES[0],
    )
}

/// **The flap with the plate cut away beneath it**: the box
/// `[0,1]×[−1,w]×[−1,0]` whose top bends at `S`, `(0,0,0)–(1,0,0)`: the
/// plate `A` (`z = 0`, `y ≤ 0`) and the flap `B` rising from `S` to its
/// far edge `P` at `y = w`, `z = h`, closed by the wall `C` under `P`.
/// `P` is a part of `B` that meets nothing the two share; `A` ends at
/// `S`, so `P` stands `√(w² + h²)` from `A`, however near `A`'s plane.
fn the_flap(w: f64, h: f64) -> Built {
    polyhedron(
        &[
            ("L0", [0.0, -1.0, -1.0]),
            ("L1", [1.0, -1.0, -1.0]),
            ("A0", [0.0, -1.0, 0.0]),
            ("A1", [1.0, -1.0, 0.0]),
            ("S0", [0.0, 0.0, 0.0]),
            ("S1", [1.0, 0.0, 0.0]),
            ("P0", [0.0, w, h]),
            ("P1", [1.0, w, h]),
            ("C0", [0.0, w, -1.0]),
            ("C1", [1.0, w, -1.0]),
        ],
        &[
            ("A", &["A0", "A1", "S1", "S0"]),
            ("B", &["S0", "S1", "P1", "P0"]),
            ("C", &["C1", "C0", "P0", "P1"]),
            ("left", &["L0", "L1", "A1", "A0"]),
            ("bottom", &["L0", "C0", "C1", "L1"]),
            ("front", &["L0", "A0", "S0", "P0", "C0"]),
            ("back", &["L1", "C1", "P1", "S1", "A1"]),
        ],
        POSES[0],
    )
}

/// **The notched tongue**: [`the_tongue`] (`y0 = 1e-2`, `w = 0.2`,
/// `xt = 1.5`) with a notch cut in `B` past `S`'s end vertex `S1`:
/// `B`'s edge leaving `S1` goes off at 60° to `S` in `B`'s plane, a
/// fifth long, to `N`, then returns to `T`'s start `Tb`; `A`'s edge
/// leaving `S1` goes off at 30°, a quarter long, to `M`, so the two
/// are thirty degrees apart there. (The walls are as flat as `B`, so a
/// dihedral's margin is its sine times its edge's length; these arms
/// keep every one ten bands or more, where arms a tenth as long put
/// `W1`'s with `B` in the band and the body is not built.) The notch is walled by `W1` (`S1`, `M`, `N`) and `W2`,
/// the plane through `M`, `N` and `Tb` down to its foot `M–Ga` on `A`;
/// `F` closes under `T` as in the tongue. `T` is unchanged, `h` over
/// `A`; `N–Tb` stands over `W2`'s foot, not over `A`, until it reaches
/// `Tb`.
fn the_notched_tongue(h: f64) -> Built {
    let (y0, w, xt) = (1e-2, 0.2, 1.5);
    let t = h / y0;
    let (sin, cos) = core::f64::consts::FRAC_PI_3.sin_cos();
    let n = [1.0 + 0.2 * cos, 0.2 * sin, t * 0.2 * sin];
    let m = [1.0 + 0.25 * sin, 0.25 * cos, 0.0];
    let tb = [xt, y0, h];
    // `W2`'s foot: the point of the plane through `M`, `N` and `Tb` on
    // `z = 0` at `F`'s foot, `y = y0 (1 + w)`.
    let a: [f64; 3] = core::array::from_fn(|k| n[k] - m[k]);
    let b: [f64; 3] = core::array::from_fn(|k| tb[k] - m[k]);
    let d: [f64; 3] = core::array::from_fn(|k| b[k] - a[k] * (b[2] / a[2]));
    let q = (y0 * (1.0 + w) - m[1]) / d[1];
    let ga = [m[0] + q * d[0], y0 * (1.0 + w), 0.0];
    polyhedron(
        &[
            ("L0", [0.0, -1.0, -1.0]),
            ("L1", [4.0, -1.0, -1.0]),
            ("L2", [4.0, 1.0, -1.0]),
            ("L3", [0.0, 1.0, -1.0]),
            ("U0", [0.0, -1.0, 0.0]),
            ("U1", [4.0, -1.0, 0.0]),
            ("S0", [0.0, 0.0, 0.0]),
            ("S1", [1.0, 0.0, 0.0]),
            ("N", n),
            ("M", m),
            ("Tb", tb),
            ("Ga", ga),
            ("Fa", [4.0, y0 * (1.0 + w), 0.0]),
            ("Te", [4.0, y0, h]),
            ("K0", [0.0, 1.0, t]),
            ("K1", [4.0, 1.0, t]),
        ],
        &[
            ("bottom", &["L0", "L3", "L2", "L1"]),
            ("front", &["L0", "L1", "U1", "U0"]),
            ("back", &["L2", "L3", "K0", "K1"]),
            ("left", &["L0", "U0", "S0", "K0", "L3"]),
            ("right", &["L1", "L2", "K1", "Te", "Fa", "U1"]),
            ("A", &["U0", "U1", "Fa", "Ga", "M", "S1", "S0"]),
            ("W1", &["S1", "M", "N"]),
            ("W2", &["M", "Ga", "Tb", "N"]),
            ("F", &["Ga", "Fa", "Te", "Tb"]),
            ("B", &["S0", "S1", "N", "Tb", "Te", "K1", "K0"]),
        ],
        POSES[0],
    )
}

/// **Two fins in a row** (millimetres): a slab `[0,20]×[0,10]×[−1,0]`
/// with two boxes on its top against its back wall, the first over
/// `x ∈ [2, 5]`, the second over `[5 + gap, 8 + gap]`, both `y ∈ [8, 10]`
/// and three high. `A` is the slab's top with the fins' footprints out;
/// `B` the first fin's front face (`y = 8`), sharing its root edge `S1`
/// with `A` at a right angle; the second fin's root edge `S2` is an edge
/// of `A` on `B`'s plane, collinear with `S1` and `gap` past its end
/// (`gap` in millimetres).
fn the_fins(gap: f64) -> Built {
    let mm = |x: f64, y: f64, z: f64| [x * 1e-3, y * 1e-3, z * 1e-3];
    let (q0, q1) = (5.0 + gap, 8.0 + gap);
    polyhedron(
        &[
            ("a0", mm(0.0, 0.0, -1.0)),
            ("b0", mm(20.0, 0.0, -1.0)),
            ("c0", mm(20.0, 10.0, -1.0)),
            ("d0", mm(0.0, 10.0, -1.0)),
            ("a1", mm(0.0, 0.0, 0.0)),
            ("b1", mm(20.0, 0.0, 0.0)),
            ("c1", mm(20.0, 10.0, 0.0)),
            ("d1", mm(0.0, 10.0, 0.0)),
            ("pf0", mm(2.0, 8.0, 0.0)),
            ("pf1", mm(5.0, 8.0, 0.0)),
            ("pb0", mm(2.0, 10.0, 0.0)),
            ("pb1", mm(5.0, 10.0, 0.0)),
            ("pF0", mm(2.0, 8.0, 3.0)),
            ("pF1", mm(5.0, 8.0, 3.0)),
            ("pB0", mm(2.0, 10.0, 3.0)),
            ("pB1", mm(5.0, 10.0, 3.0)),
            ("qf0", mm(q0, 8.0, 0.0)),
            ("qf1", mm(q1, 8.0, 0.0)),
            ("qb0", mm(q0, 10.0, 0.0)),
            ("qb1", mm(q1, 10.0, 0.0)),
            ("qF0", mm(q0, 8.0, 3.0)),
            ("qF1", mm(q1, 8.0, 3.0)),
            ("qB0", mm(q0, 10.0, 3.0)),
            ("qB1", mm(q1, 10.0, 3.0)),
        ],
        &[
            ("bottom", &["a0", "d0", "c0", "b0"]),
            ("front", &["a0", "b0", "b1", "a1"]),
            ("left", &["a0", "a1", "d1", "d0"]),
            ("right", &["b0", "c0", "c1", "b1"]),
            (
                "back",
                &[
                    "c0", "d0", "d1", "pb0", "pB0", "pB1", "pb1", "qb0", "qB0", "qB1", "qb1", "c1",
                ],
            ),
            (
                "A",
                &[
                    "a1", "b1", "c1", "qb1", "qf1", "qf0", "qb0", "pb1", "pf1", "pf0", "pb0", "d1",
                ],
            ),
            ("B", &["pf0", "pf1", "pF1", "pF0"]),
            ("pl", &["pb0", "pf0", "pF0", "pB0"]),
            ("pr", &["pf1", "pb1", "pB1", "pF1"]),
            ("pt", &["pF0", "pF1", "pB1", "pB0"]),
            ("C", &["qf0", "qf1", "qF1", "qF0"]),
            ("ql", &["qb0", "qf0", "qF0", "qB0"]),
            ("qr", &["qf1", "qb1", "qB1", "qF1"]),
            ("qt", &["qF0", "qF1", "qB1", "qB0"]),
        ],
        POSES[0],
    )
}

/// **The plane sliver**: a solid wedge a metre long and `1e-2` deep, of
/// two plane faces meeting at `S`, `(0,0,0)–(1,0,0)`: `A` (`z = 0`) and
/// `B` rising to its far edge `P` at `y = 1e-2`, `z = h`, closed by the
/// end wall `C` from `P` down to its foot `Q` on `A` at `y = 1.2e-2`
/// (slanted as the tongue's `F` is, so no edge is as short as `h`) and
/// two triangles. `P` is a part of `B` that meets nothing the two share
/// and stands `h` over `A`.
fn the_sliver(h: f64) -> Built {
    let w = 1e-2;
    polyhedron(
        &[
            ("S0", [0.0, 0.0, 0.0]),
            ("S1", [1.0, 0.0, 0.0]),
            ("Q0", [0.0, 1.2 * w, 0.0]),
            ("Q1", [1.0, 1.2 * w, 0.0]),
            ("P0", [0.0, w, h]),
            ("P1", [1.0, w, h]),
        ],
        &[
            ("A", &["S0", "Q0", "Q1", "S1"]),
            ("B", &["S0", "S1", "P1", "P0"]),
            ("C", &["Q0", "P0", "P1", "Q1"]),
            ("left", &["S0", "P0", "Q0"]),
            ("right", &["S1", "Q1", "P1"]),
        ],
        POSES[0],
    )
}

/// Measurement only: what the question reads of each fixture, whole and
/// by the pairs named
/// (`cargo nextest run -p topo --lib --run-ignored all -E 'test(/probe_the_fixtures/)' --no-capture`).
#[test]
#[ignore = "a measurement that asserts nothing"]
fn probe_the_fixtures() {
    let band_ = band();
    type Case = (&'static str, Built, Vec<(&'static str, &'static str)>);
    let cases: Vec<Case> = vec![
        (
            "tongue in band",
            the_tongue(0.5 * band_, 1e-2, 0.2, 1.5),
            vec![("A", "B"), ("B", "G"), ("A", "G")],
        ),
        (
            "tongue control",
            the_tongue(5.0 * band_, 1e-2, 0.2, 1.5),
            vec![("A", "B"), ("B", "G")],
        ),
        (
            "tongue w 2 in band",
            the_tongue(0.5 * band_, 1e-2, 2.0, 1.5),
            vec![("A", "B")],
        ),
        (
            "tongue w 2 lifted",
            the_tongue(5.0 * band_, 1e-2, 2.0, 1.5),
            vec![("A", "B")],
        ),
        (
            "flap 5um over A",
            the_tongue(0.5 * band_, 5e-6, 0.2, 1.5),
            vec![("A", "B")],
        ),
        ("flap 5um cut away", the_flap(5e-6, 5e-9), vec![("A", "B")]),
        (
            "notched tongue in band",
            the_notched_tongue(0.5 * band_),
            vec![("A", "B")],
        ),
        (
            "notched tongue lifted",
            the_notched_tongue(5.0 * band_),
            vec![("A", "B")],
        ),
        ("fins 3 mm", the_fins(3.0), vec![("A", "B")]),
        (
            "fins 1.5 bands",
            the_fins(1.5 * band_ * 1e3),
            vec![("A", "B")],
        ),
        ("sliver in band", the_sliver(0.5 * band_), vec![("A", "B")]),
        ("sliver lifted", the_sliver(5.0 * band_), vec![("A", "B")]),
        (
            "fringe 1.5 bands",
            the_flap(1.5 * band_, 1.5 * band_ * 1e-3),
            vec![("A", "B")],
        ),
    ];
    for (what, built, pairs) in cases {
        let geometric = match crate::geometric(&built.body, tol()) {
            Ok(g) => g,
            Err(e) => {
                println!("PROBE {SCALAR} {what}: tier 3 refuses: {e:?}");
                continue;
            }
        };
        let ask = |faces: Vec<FaceKey>| {
            crate::clearance::embedded(&geometric, faces, Band::linear(tol()).unwrap(), budgets())
                .verdict
        };
        println!(
            "PROBE {SCALAR} {what}: whole {:?}",
            ask(built.body.faces().map(|(k, _)| k).collect())
        );
        for (a, b) in pairs {
            println!(
                "PROBE {SCALAR} {what}: {a},{b} {:?}",
                ask(vec![built.faces[a], built.faces[b]])
            );
        }
    }
}

/// The pair `faces` of `built`, and the whole body, as the door reads
/// them.
fn read_pair_whole(what: &str, built: &Built, faces: [&str; 2]) -> (Embedding, Embedding) {
    read_pair(what, built, faces)
}

/// Whether `verdict` refuses a part within the band by name, at a
/// distance found inside the band and no less than `least`.
fn names_a_part_in_band(verdict: &Embedding, least: f64) -> bool {
    matches!(
        verdict,
        Embedding::Refused(EngineRefusal::Sliver { near: Some(part), .. })
            if part.length.1 >= least * (1.0 - 1e-9) && part.length.1 < band()
    )
}

/// **A part of one face within the band of the other refuses by name,
/// before the walk** (`docs/DESIGN.md` `[topology.tiers]`: each part of
/// either face's boundary that does not meet what they share is asked its
/// distance to the other face as trimmed). The tongue whose edge `T`
/// hangs half a band over `A` past the shared edge's end, and the same
/// with the wall under `T` set back twice as far (`w = 2`): the pair
/// `A`, `B` refuses as a part in the band (`T`, or `F`'s foot under `B`,
/// whichever the reading meets first), at a distance found between the
/// part and the face no less than `T`'s height; so does the whole body
/// (the set-back tongue's whole body reads the crossing main reads between
/// `A` and `F`, which outranks it).
/// Lifted to five bands, the pair is `Embedded`. A flap five micrometres
/// wide leaving `A` at a sine of `1e-3` over `A` refuses the same way;
/// with `A` cut away beneath it (it ends at the shared edge) the body is
/// `Embedded`, its far edge five micrometres from `A`.
///
/// Red where the reading takes a distance to the other face's surface
/// run on past its trim (the cut-away flap stands half a band off `A`'s
/// plane), where the other face's boundary is not read from above (the
/// tongue's `T` stands nearest `A` over `A`'s own edge, which no cell
/// decided inside reaches), or where the asks are not asked (the pairs
/// run to their budget, naming nothing).
#[test]
fn a_part_within_the_band_of_the_other_face_refuses_by_name() {
    let h = 0.5 * band();
    // The five-micrometre flap is built only where it stands ten bands
    // or more (ε up to `5e-8`); at a wider band its edge is in the band
    // and the body is not built.
    let micro = 5e-6 >= 10.0 * band();
    let mut bodies = vec![
        ("the tongue", the_tongue(h, 1e-2, 0.2, 1.5)),
        ("the tongue set back", the_tongue(h, 1e-2, 2.0, 1.5)),
    ];
    if micro {
        bodies.push(("the flap over A", the_tongue(h, 5e-6, 0.2, 1.5)));
    }
    for (what, built) in bodies {
        let (pair, body) = read_pair_whole(what, &built, ["A", "B"]);
        assert!(
            names_a_part_in_band(&pair, h),
            "{what} at {SCALAR}: A, B: {pair:?}"
        );
        // The set-back tongue's whole body: the walk proves a crossing
        // between `A` and `F` at 8e-10, as on main (`embed/wedge-clears`'
        // defect class, PR 8359), and a proved crossing outranks a part in
        // the band.
        // The verdict is wrong, and the wrong part is main's: its P0 row,
        // `work/embed/a-station-off-a-faces-trim-by-less-than-the-band-convicts-a-valid-plane-body-of-crossing.md`.
        let main_crosses = what == "the tongue set back" && matches!(body, Embedding::Crosses(_));
        assert!(
            names_a_part_in_band(&body, h) || main_crosses,
            "{what} at {SCALAR}: whole: {body:?}"
        );
    }
    for (what, built) in [
        (
            "the tongue lifted",
            the_tongue(5.0 * band(), 1e-2, 0.2, 1.5),
        ),
        (
            "the set-back tongue lifted",
            the_tongue(5.0 * band(), 1e-2, 2.0, 1.5),
        ),
    ] {
        let (pair, _) = read_pair_whole(what, &built, ["A", "B"]);
        assert!(
            matches!(pair, Embedding::Embedded),
            "{what} at {SCALAR}: A, B: {pair:?}"
        );
    }
    if micro {
        let (_, body) = read_pair_whole("the flap cut away", &the_flap(5e-6, 5e-9), ["A", "B"]);
        assert!(
            matches!(body, Embedding::Embedded),
            "the flap cut away at {SCALAR}: {body:?}"
        );
    }
}

/// **The fringe: a part a band and a half past the other face's edge**,
/// the flap a band and a half wide leaving `A` at its edge at a sine of
/// `1e-3`. Its far edge stands 1.5 bands from `A`, over no point of `A`.
/// `A` is a plane trimmed by straight edges, so the cells beside its edge
/// that its region does not decide shrink to the rounding and the low end
/// reaches the edge's own distance: the body is `Embedded`. The stated
/// limit (surface kept up to a band from a trim it cannot decide) is not
/// met on such a face; a curved trim is the open case, filed.
#[test]
fn a_part_a_band_and_a_half_past_the_other_faces_edge_reads_clear() {
    let w = 1.5 * band();
    let (_, body) = read_pair_whole("the fringe", &the_flap(w, w * 1e-3), ["A", "B"]);
    assert!(
        matches!(body, Embedding::Embedded),
        "the fringe at {SCALAR}: {body:?}"
    );
}

/// **A notched tongue refuses a part in the band by name, and lifted its
/// pair holds** ([`the_notched_tongue`]): with `B`'s edge leaving `S`'s
/// end thirty degrees from `A`'s, `T` half a band over `A` refuses the
/// pair `A`, `B` as a part in the band (the first read is `A`'s edge
/// under `F`, as near `B` as `T` is to `A`), at a distance found no less
/// than `T`'s height; so does the whole body. Lifted to five bands the
/// pair is `Embedded`. Not asserted: the lifted body whole is refused by
/// the walk at the departure across an edge of another pair, at both
/// scalars.
#[test]
fn a_notched_tongue_refuses_a_part_by_name_and_lifted_its_pair_holds() {
    let h = 0.5 * band();
    let (pair, body) = read_pair_whole("the notched tongue", &the_notched_tongue(h), ["A", "B"]);
    assert!(
        names_a_part_in_band(&pair, h),
        "the notched tongue at {SCALAR}: A, B: {pair:?}"
    );
    assert!(
        names_a_part_in_band(&body, h),
        "the notched tongue at {SCALAR}: whole: {body:?}"
    );
    let (pair, _) = read_pair_whole(
        "the notched tongue lifted",
        &the_notched_tongue(5.0 * band()),
        ["A", "B"],
    );
    assert!(
        matches!(pair, Embedding::Embedded),
        "the notched tongue lifted at {SCALAR}: A, B: {pair:?}"
    );
}

/// **A root edge on a fin's plane past its end clears by its distance to
/// the fin as trimmed** ([`the_fins`]): the second fin's root `S2`, a part
/// of `A` beside the first fin's face `B`, lies on `B`'s plane three
/// millimetres past `B`'s end; read against `B` as trimmed it clears, and
/// the body is `Embedded`. At a gap of a band and a half it still clears
/// (`B`'s trim is a straight edge, so the cells beside it that its region
/// does not decide shrink to the rounding). Red where the distance is
/// read to `B`'s surface without its trim (zero).
#[test]
fn a_root_edge_on_a_fins_plane_past_its_end_clears_by_its_distance_to_the_fin() {
    for (what, gap) in [("3 mm", 3.0), ("1.5 bands", 1.5 * band() * 1e3)] {
        let (pair, body) = read_pair_whole(what, &the_fins(gap), ["A", "B"]);
        assert!(
            matches!(pair, Embedding::Embedded),
            "the fins {what} apart at {SCALAR}: A, B: {pair:?}"
        );
        assert!(
            matches!(body, Embedding::Embedded),
            "the fins {what} apart at {SCALAR}: whole: {body:?}"
        );
    }
}

/// **A plane sliver is refused by its far part, by name**
/// ([`the_sliver`]): between two plane faces the far edge is a part, so
/// a wedge opening so little that `P` stands half a band over `A` is
/// refused by the part reading (never by wholeness), naming a part, the
/// face and a distance found in the band no less than `P`'s height. At
/// five bands the wedge is `Embedded`.
#[test]
fn a_plane_sliver_is_refused_by_its_far_part_by_name() {
    let h = 0.5 * band();
    let (pair, body) = read_pair_whole("the sliver", &the_sliver(h), ["A", "B"]);
    // At an ε under `1e-9` the walk proves a crossing between `A` and `B`
    // (6.9e-13 at `1e-12`), a valid body convicted: main's P0 defect
    // (`work/embed/a-station-off-a-faces-trim-by-less-than-the-band-convicts-a-valid-plane-body-of-crossing.md`),
    // which a proved crossing ranks above the part in the band. The
    // verdict is wrong, and the wrong part is main's walk; it is let stand
    // there only.
    let main_crosses = |v: &Embedding| tol().eps() < 1e-9 && matches!(v, Embedding::Crosses(_));
    assert!(
        names_a_part_in_band(&pair, h) || main_crosses(&pair),
        "the sliver at {SCALAR}: A, B: {pair:?}"
    );
    assert!(
        names_a_part_in_band(&body, h) || main_crosses(&body),
        "the sliver at {SCALAR}: whole: {body:?}"
    );
    let (pair, body) = read_pair_whole("the sliver lifted", &the_sliver(5.0 * band()), ["A", "B"]);
    assert!(
        matches!(pair, Embedding::Embedded) && matches!(body, Embedding::Embedded),
        "the sliver lifted at {SCALAR}: {pair:?} / {body:?}"
    );
}

/// **A box whose top is split in one plane**: `A`, the top `[0,1]²` less
/// the triangle `B`, `(0,0)`, `(1,0)`, `(½, h)`, which `A` holds by both
/// of its inner edges. `A` and `B` share those two edges and all three of
/// `B`'s vertices, so `B` has no boundary part beside `A`, and only the
/// wholeness ask reads it.
fn the_split_top(h: f64) -> Built {
    polyhedron(
        &[
            ("L0", [0.0, 0.0, -1.0]),
            ("L1", [1.0, 0.0, -1.0]),
            ("L2", [1.0, 1.0, -1.0]),
            ("L3", [0.0, 1.0, -1.0]),
            ("P0", [0.0, 0.0, 0.0]),
            ("P1", [1.0, 0.0, 0.0]),
            ("P2", [1.0, 1.0, 0.0]),
            ("P3", [0.0, 1.0, 0.0]),
            ("X", [0.5, h, 0.0]),
        ],
        &[
            ("bottom", &["L0", "L3", "L2", "L1"]),
            ("front", &["L0", "L1", "P1", "P0"]),
            ("right", &["L1", "L2", "P2", "P1"]),
            ("back", &["L2", "L3", "P3", "P2"]),
            ("left", &["L3", "L0", "P0", "P3"]),
            ("B", &["P0", "P1", "X"]),
            ("A", &["P0", "X", "P1", "P2", "P3"]),
        ],
        POSES[0],
    )
}

/// **A face wholly within the band of the other is refused by the
/// wholeness ask, and one with a point past the band is not**
/// (`docs/DESIGN.md` `[topology.tiers]`: where a face has no part beside
/// what two faces share, one point of it certified more than the band
/// from the other). The split top ([`the_split_top`]), read by the two
/// asks alone ([`crate::clearance::AsksOf`], no walk: the two faces lie
/// in one plane, which tier 3 and the walk read as faces to merge): at
/// `h` half a band no point of `B` stands more than the band from `A`,
/// and the asks refuse on the run-cut budget (the wholeness refusal's
/// type today); at `h = 0.3` a point of `B` clears and the asks pass. Red
/// where wholeness is skipped or asked only of a face that has a part.
#[test]
fn a_face_wholly_within_the_band_of_its_neighbour_is_refused_by_wholeness() {
    let band_ = Band::linear(tol()).unwrap();
    let ask = |h: f64| {
        let built = the_split_top(h);
        crate::clearance::AsksOf::asks_of(&built.body, [built.faces["A"], built.faces["B"]], band_)
            .unwrap_or_else(|e| panic!("the split top {h}: no window: {e:?}"))
    };
    let thin = ask(0.5 * band());
    assert!(
        matches!(
            thin,
            Some(EngineRefusal::Budget {
                stop: crate::clearance::CellBudget::RunCuts { .. },
                ..
            })
        ),
        "the split top half a band thin at {SCALAR}: {thin:?}"
    );
    let open = ask(0.3);
    assert!(
        open.is_none(),
        "the split top 0.3 open at {SCALAR}: {open:?}"
    );
}
