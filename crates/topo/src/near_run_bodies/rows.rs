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

/// The pair holding the shared edge refuses of its own reading: across
/// the edge at the departure, or on the walk's budget where the cells
/// beside the edge are never signed (an ε of `1e-6`, where the in-band
/// stretch is wide).
fn refuses_at_the_edge(verdict: &Embedding) -> bool {
    matches!(
        verdict,
        Embedding::Refused(
            EngineRefusal::Uncertified {
                arm: CertificateArm::Departure,
                ..
            } | EngineRefusal::Budget { .. }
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
/// is the hang. At `0.8` of the band the pair is not certified, in
/// every pose of [`POSES`]: no point of the wall beside that end is
/// more than the hang from `T`'s edge, and a right angle reads one, not
/// more. At `1.5` bands it holds. No edge of the body is shorter than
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
        assert!(
            !matches!(low, Embedding::Embedded),
            "{what}: hanging 0.8 of the band: {low:?}"
        );
        let (clear, _) = read_pair(&what, &the_l(width(1.5 * band), pose), ["T", "end0"]);
        assert!(
            matches!(clear, Embedding::Embedded),
            "{what}: hanging 1.5 bands: {clear:?}"
        );
    }
}

/// **A control holds whole**: the L, the notch and the revolved notch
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
    holds("the revolved notch", &the_revolved_notch(clear(), [0.0; 3]));
    holds(
        "the revolved notch, a hundred units out",
        &the_revolved_notch(clear(), [100.0, -100.0, 100.0]),
    );
}

/// **Measurement only (the near-locus probe, M2): the tongue.** A slab
/// `[0,4]×[−1,1]×[−1,0]` whose top `A` (`z = 0`) carries a thin wedge
/// under `B` (`z = t·y`, `t = h/y0`) over `[0,1]×[0,1] ∪ [1,4]×[y0,1]`.
/// `A` and `B` share `S`, `(0,0,0)–(1,0,0)`; past `S`'s end the line
/// `y = z = 0` runs on inside `A`. `B`'s edge `T`, `y = y0, z = h` over
/// `x ∈ [1,4]`, meets nothing `A` and `B` share and stands `h` over `A`,
/// `y0` from the carrier and about `y0` from `S`'s span, closed beneath
/// by the wall `F` (`h` high, its foot on `A` at `y = y0·(1 + w)`:
/// vertical at `w = 0`, an undercut sloping back under `B` past it) and
/// the vertical triangle `G` (`S`'s end, `T`'s start and `F`'s foot
/// there, on the line through the first two). `T` starts at `x = xt`:
/// at `1` it meets the end of `S`'s span.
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

/// The tongue at `h` and `y0`: tier 3's verdict (its first finding where
/// it refuses), the verdict door's over every face and over `A, B`, and
/// the near-locus census row of `S` (`crate::near_locus_probe`).
fn tongue_report(what: &str, h: f64, y0: f64, w: f64, xt: f64) {
    let built = the_tongue(h, y0, w, xt);
    let (a, b) = (built.faces["A"], built.faces["B"]);
    let reach = crate::WedgeReach::for_runs(&built.body);
    for row in reach.near_locus_census() {
        if row.faces.contains(&a) && row.faces.contains(&b) {
            println!("{what} {SCALAR}: {}", row.json("tongue"));
        }
    }
    println!(
        "{what} {SCALAR}: faces {:?}",
        built.faces.iter().collect::<Vec<_>>()
    );
    match crate::geometric(&built.body, tol()) {
        Err(findings) => println!("{what} {SCALAR}: tier 3 refuses: {findings:?}"),
        Ok(geometric) => {
            let band = Band::linear(tol()).unwrap();
            let all: Vec<FaceKey> = built.body.faces().map(|(k, _)| k).collect();
            let whole = crate::clearance::embedded(&geometric, all, band, budgets());
            let pair = crate::clearance::embedded(&geometric, vec![a, b], band, budgets());
            println!("{what} {SCALAR}: body {:?}", whole.verdict);
            println!("{what} {SCALAR}: A,B {:?}", pair.verdict);
            if let Embedding::Crosses(c) = &whole.verdict {
                tongue_crossing(what, &built, c);
            }
        }
    }
}

/// Where a crossing's two stations stand: each in 3-D, off each of the
/// two faces' planes, inside or outside each face's polygon, and how far
/// from each edge of the two faces.
fn tongue_crossing(what: &str, built: &Built, c: &crate::clearance::Crossing) {
    use geom_core::Bounds as _;
    let name = |f: FaceKey| *built.faces.iter().find(|(_, k)| **k == f).unwrap().0;
    let m = |x: T| 0.5 * (x.lo() + x.hi());
    let f3 = |q: Point3<T>| [m(q.x), m(q.y), m(q.z)];
    let faces = [c.faces.0, c.faces.1];
    let pts: Vec<[f64; 3]> = faces
        .iter()
        .zip(c.stations)
        .map(|(&f, (u, v))| {
            let s = built.body.face_surface(f).unwrap();
            f3(s.eval(T::from_f64(u), T::from_f64(v)))
        })
        .collect();
    let d = |a: [f64; 3], b: [f64; 3]| {
        ((a[0] - b[0]).powi(2) + (a[1] - b[1]).powi(2) + (a[2] - b[2]).powi(2)).sqrt()
    };
    println!(
        "{what} {SCALAR}: crossing {} x {}: p0 {:?} p1 {:?} |p0-p1| {:e} (reported {:e})",
        name(faces[0]),
        name(faces[1]),
        pts[0],
        pts[1],
        d(pts[0], pts[1]),
        c.distance
    );
    for &f in &faces {
        let s = built.body.face_surface(f).unwrap();
        for (i, p) in pts.iter().enumerate() {
            let q = Point3::new(T::from_f64(p[0]), T::from_f64(p[1]), T::from_f64(p[2]));
            let r = geom_brep::implicit::implicit_residual(s, q);
            println!("  p{i} off {}'s plane: {:e}", name(f), m(r));
        }
    }
    // Each edge of the two faces: its 3-D ends and each station's
    // distance from the segment.
    for (ek, e) in built.body.edges() {
        let fs = crate::edge_faces(&built.body, ek);
        if !fs.iter().any(|f| faces.contains(f)) {
            continue;
        }
        let _ = e;
        let (v0, v1) = built.body.edge_vertices(ek).unwrap();
        let at = |v| f3(*built.body.get_point(built.body.get_vertex(v).unwrap().point).unwrap());
        let (a, b) = (at(v0), at(v1));
        let seg = |p: [f64; 3]| {
            let ab = [b[0] - a[0], b[1] - a[1], b[2] - a[2]];
            let ap = [p[0] - a[0], p[1] - a[1], p[2] - a[2]];
            let l = ab[0] * ab[0] + ab[1] * ab[1] + ab[2] * ab[2];
            let t = ((ap[0] * ab[0] + ap[1] * ab[1] + ap[2] * ab[2]) / l).clamp(0.0, 1.0);
            d(p, [a[0] + t * ab[0], a[1] + t * ab[1], a[2] + t * ab[2]])
        };
        println!(
            "  edge {ek:?} {}|{} {a:?}->{b:?}: p0 {:e} p1 {:e}",
            name(fs[0]),
            name(fs[1]),
            seg(pts[0]),
            seg(pts[1])
        );
    }
}

/// Prints, asserts nothing: run with
/// `cargo test -p topo --lib near_run_bodies -- --ignored --nocapture the_tongue`.
#[test]
#[ignore = "measurement: the near-locus probe's M2"]
fn the_tongue_is_measured() {
    let w = std::env::var("TONGUE_W").map_or(0.2, |w| w.parse().unwrap());
    let y0 = std::env::var("TONGUE_Y0").map_or(1e-2, |w| w.parse().unwrap());
    let xt = std::env::var("TONGUE_XT").map_or(1.5, |w| w.parse().unwrap());
    // In band: `h` half a band over `A`.
    tongue_report(&format!("tongue h=0.5band y0={y0} w={w} xt={xt}"), 0.5 * band(), y0, w, xt);
    // Its control: `h` five bands.
    tongue_report(&format!("tongue h=5band y0={y0} w={w} xt={xt}"), 5.0 * band(), y0, w, xt);
}

/// The control tongue (`T` five bands over `A`, `xt = 1.5`, `y0 = 1e-2`,
/// `w = 0.2`) through the verdict door over every face. Prints.
/// `cargo test -p topo --lib the_control_tongue_is_read -- --ignored --nocapture`
#[test]
#[ignore = "measurement: the control tongue's Crosses(B, G)"]
fn the_control_tongue_is_read() {
    let built = the_tongue(5.0 * band(), 1e-2, 0.2, 1.5);
    let geometric = crate::geometric(&built.body, tol()).expect("tier 3 passes");
    let all: Vec<FaceKey> = built.body.faces().map(|(k, _)| k).collect();
    let band = Band::linear(tol()).unwrap();
    let whole = crate::clearance::embedded(&geometric, all, band, budgets());
    println!("control tongue {SCALAR}: {:?}", whole.verdict);
    if let Embedding::Crosses(c) = &whole.verdict {
        tongue_crossing("control tongue", &built, c);
    }
}


/// The pair `A, B` alone through the verdict door, the tongue clear (`T`
/// five bands over `A`) at `xt = 1` (`T` starting at `S`'s end) and
/// `xt = 1.5`, and at `y0` of `1e-3` and `1e-4`. Prints. Run with
/// `cargo test -p topo --lib the_clear_tongues_pair_is_read -- --ignored --nocapture`.
#[test]
#[ignore = "measurement: the clear tongue's pair A, B"]
fn the_clear_tongues_pair_is_read() {
    for (y0, w, xt) in [(1e-2, 0.2, 1.5), (1e-3, 0.2, 1.05), (1e-3, 0.2, 1.2), (1e-4, 0.2, 1.01), (1e-3, 0.2, 1.0)] {
        let built = the_tongue(5.0 * band(), y0, w, xt);
        let geometric = crate::geometric(&built.body, tol()).expect("tier 3 passes");
        let pair = vec![built.faces["A"], built.faces["B"]];
        let band = Band::linear(tol()).unwrap();
        let got = crate::clearance::embedded(&geometric, pair, band, budgets());
        println!("clear tongue y0={y0} w={w} xt={xt} {SCALAR}: A,B {:?} {:?}", got.verdict, got.receipt);
    }
}

/// The tongue's pair `A, B` at the shared edge `S`, on this branch's own
/// path: each face's kept run from `S` (near from the span, far), and
/// every lever the departure tests (`PROBE_PARTS=1` prints them from
/// `injective::parts`). Run with
/// `PROBE_PARTS=1 cargo test -p topo --lib the_tongues_departure_is_read -- --ignored --nocapture`.
#[test]
#[ignore = "measurement: the departure's levers on the tongue's pair A, B"]
fn the_tongues_departure_is_read() {
    let h = std::env::var("TONGUE_H_BANDS").map_or(0.5, |w| w.parse().unwrap());
    let built = the_tongue(h * band(), 1e-2, 0.2, 1.5);
    let (a, b) = (built.faces["A"], built.faces["B"]);
    let reach = crate::WedgeReach::for_runs(&built.body);
    for (ek, _) in built.body.edges() {
        let fs = crate::edge_faces(&built.body, ek);
        if fs.contains(&a) && fs.contains(&b) {
            for (name, f) in [("A", a), ("B", b)] {
                let run = reach.run_from_edge(f, ek).unwrap();
                println!(
                    "tongue {SCALAR}: S = {ek:?}: {name} near {:?} far {:?} lever {:?}",
                    run.near().map(|l| l.length()),
                    run.far().length(),
                    run.lever().length()
                );
            }
        }
    }
    for (name, f) in [("A", a), ("B", b)] {
        let s = built.body.face_surface(f).unwrap();
        let e = |u: f64, v: f64| s.eval(T::from_f64(u), T::from_f64(v));
        println!(
            "tongue {SCALAR}: chart {name}: (0,0) {:?} (1,0) {:?} (0,1) {:?}",
            e(0.0, 0.0),
            e(1.0, 0.0),
            e(0.0, 1.0)
        );
    }
    let geometric = crate::geometric(&built.body, tol()).expect("tier 3 passes");
    let band = Band::linear(tol()).unwrap();
    let got = crate::clearance::embedded(&geometric, vec![a, b], band, budgets());
    println!("tongue {SCALAR}: A,B {:?}", got.verdict);
}

/// The parts of `of`'s boundary that do not meet what `of` and `with`
/// share (an edge with no vertex on a shared cell, a vertex off them).
fn strangers_of(body: &Body<T>, of: FaceKey, with: FaceKey) -> Vec<(String, crate::clearance::part_distance_probe::Part)> {
    use crate::clearance::part_distance_probe::Part;
    use crate::live::BoundaryMember;
    let members = |f: FaceKey| -> (BTreeSet<EdgeKey>, BTreeSet<VertexKey>) {
        let (mut es, mut vs) = (BTreeSet::new(), BTreeSet::new());
        for m in body.face(f).unwrap().boundary() {
            match m {
                BoundaryMember::Edge { edge, .. } => {
                    es.insert(edge.key());
                    let (a, b) = body.edge_vertices(edge.key()).unwrap();
                    vs.insert(a);
                    vs.insert(b);
                }
                BoundaryMember::Isolated { vertex, .. } => {
                    vs.insert(vertex);
                }
            }
        }
        (es, vs)
    };
    let (ea, va) = members(of);
    let (eb, vb) = members(with);
    let shared: BTreeSet<EdgeKey> = ea.intersection(&eb).copied().collect();
    let mut met: BTreeSet<VertexKey> = va.intersection(&vb).copied().collect();
    for &e in &shared {
        let (a, b) = body.edge_vertices(e).unwrap();
        met.insert(a);
        met.insert(b);
    }
    let mut out = Vec::new();
    for &e in ea.difference(&shared) {
        let (a, b) = body.edge_vertices(e).unwrap();
        if !met.contains(&a) && !met.contains(&b) {
            out.push((format!("{e:?}"), Part::Edge(e)));
        }
    }
    for &v in va.difference(&met) {
        out.push((format!("{v:?}"), Part::Vertex(v)));
    }
    out
}

/// Every part of `x` against `y` and of `y` against `x`, through the
/// prototype reader, printed.
fn read_parts(what: &str, built: &Built, x: &str, y: &str) {
    let band = Band::linear(tol()).unwrap();
    for (of, with) in [(x, y), (y, x)] {
        let (fo, fw) = (built.faces[of], built.faces[with]);
        for (name, part) in strangers_of(&built.body, fo, fw) {
            report_part(&format!("{what} part {name} of {of} vs face {with}"), &built.body, part, fw, band);
        }
    }
}

fn report_part(what: &str, body: &Body<T>, part: crate::clearance::part_distance_probe::Part, face: FaceKey, band: Band) {
    if std::env::var("M6_READER").is_ok_and(|r| r == "b") {
        let cap = std::env::var("M5_CAP").map_or(5_000_000, |w| w.parse().unwrap());
        match crate::clearance::part_distance_probe::boundary_then_point(body, part, face, band, cap) {
            Ok(r) => println!(
                "M6B {SCALAR} {what}: {} boundary lower {:e} upper {:e} pairs {} foot {:?} placed {} surface {:?} {:.4}s",
                r.verdict, r.boundary_lower, r.boundary_upper, r.pairs, r.foot, r.placed, r.surface, r.seconds
            ),
            Err(e) => println!("M6B {SCALAR} {what}: no reading: {e}"),
        }
        return;
    }
    let floor = std::env::var("M5_FLOOR").map_or(60, |w| w.parse().unwrap());
    let cap = std::env::var("M5_CAP").map_or(400_000, |w| w.parse().unwrap());
    match crate::clearance::part_distance_probe::part_to_face(body, part, face, band, floor, cap) {
        Ok(r) => println!(
            "M5 {SCALAR} {what}: {} lower {:e} upper {:e} exhibit {:?} depth part {} face {} pairs {} cells in/out/undecided {}/{}/{} {:.3}s",
            r.verdict, r.lower, r.upper, r.exhibit, r.depth_part, r.depth_face, r.pairs, r.inside, r.outside, r.undecided, r.seconds
        ),
        Err(e) => println!("M5 {SCALAR} {what}: no reading: {e}"),
    }
}


/// A prism over the CCW polygon `poly` in `xy`, `z` from `z0` to `z1`;
/// its top named `top`.
fn the_prism(poly: &[(f64, f64)], z0: f64, z1: f64) -> Built {
    let leak = |s: String| -> &'static str { Box::leak(s.into_boxed_str()) };
    let n = poly.len();
    let lo: Vec<&'static str> = (0..n).map(|i| leak(format!("l{i}"))).collect();
    let up: Vec<&'static str> = (0..n).map(|i| leak(format!("u{i}"))).collect();
    let mut corners = Vec::new();
    for (i, &(x, y)) in poly.iter().enumerate() {
        corners.push((lo[i], [x, y, z0]));
        corners.push((up[i], [x, y, z1]));
    }
    let mut faces: Vec<(&'static str, &'static [&'static str])> = Vec::new();
    let top: Vec<&'static str> = up.clone();
    let bottom: Vec<&'static str> = lo.iter().rev().copied().collect();
    faces.push(("top", Box::leak(top.into_boxed_slice())));
    faces.push(("bottom", Box::leak(bottom.into_boxed_slice())));
    for i in 0..n {
        let j = (i + 1) % n;
        let side = vec![lo[i], lo[j], up[j], up[i]];
        faces.push((leak(format!("side{i}")), Box::leak(side.into_boxed_slice())));
    }
    polyhedron(&corners, &faces, POSES[0])
}

/// A box `[x0,x1]×[y0,y1]×[z0,z1]` with its faces named.
fn the_box(lo: P, hi: P) -> Built {
    let [x0, y0, z0] = lo;
    let [x1, y1, z1] = hi;
    polyhedron(
        &[
            ("a", [x0, y0, z0]),
            ("b", [x1, y0, z0]),
            ("c", [x1, y1, z0]),
            ("d", [x0, y1, z0]),
            ("e", [x0, y0, z1]),
            ("f", [x1, y0, z1]),
            ("g", [x1, y1, z1]),
            ("h", [x0, y1, z1]),
        ],
        &[
            ("bottom", &["a", "d", "c", "b"]),
            ("top", &["e", "f", "g", "h"]),
            ("front", &["a", "b", "f", "e"]),
            ("back", &["c", "d", "h", "g"]),
            ("left", &["a", "e", "h", "d"]),
            ("right", &["b", "c", "g", "f"]),
        ],
        POSES[0],
    )
}

/// **M5b**: the prototype reader of a part's distance to the other face
/// as trimmed, on the tongue (in band, its control, the clear tongue),
/// the designers' undercut case and the fringe. Prints. Run with
/// `cargo test -p topo --lib m5b_the_part_reader_is_read -- --ignored --nocapture`
/// (`M5_FLOOR`, `M5_CAP`: the halvings and the pairs at most).
#[test]
#[ignore = "measurement: the near-locus probe's M5b"]
fn m5b_the_part_reader_is_read() {
    let only = std::env::var("M5_ONLY").unwrap_or_default();
    let on = |k: &str| only.is_empty() || only.split(',').any(|o| o == k);
    let band = Band::linear(tol()).unwrap();
    if on("1") {
        read_parts("(1) tongue h=0.5band", &the_tongue(0.5 * self::band(), 1e-2, 0.2, 1.5), "A", "B");
    }
    if on("2") {
        let built = the_tongue(5.0 * self::band(), 1e-2, 0.2, 1.5);
        read_parts("(2) control tongue", &built, "A", "B");
        read_parts("(2) control tongue", &built, "B", "F");
    }
    if on("3") {
        read_parts("(3) clear tongue y0=1e-3 xt=1", &the_tongue(5.0 * self::band(), 1e-3, 0.2, 1.0), "A", "B");
    }
    if on("4") {
        // The top `z = 0` of an L-shaped prism: over `x` in `[0, 1]` it
        // ends at `y = 1.5 µm`, past `x = 1` it runs on to `y = 1`, so
        // the part is inside the face's window and outside its trim. The
        // part hangs over `x` in `[0.1, 0.9]` at `y = 5 µm`, `5e-9` up:
        // 5 µm from the line `y = z = 0` at a sine of 1e-3, its true gap
        // to the face 3.5 µm.
        let built = the_prism(&[(0.0, -1.0), (2.0, -1.0), (2.0, 1.0), (1.0, 1.0), (1.0, 1.5e-6), (0.0, 1.5e-6)], -1.0, 0.0);
        report_part(
            "(4) undercut part y=5um z=5e-9 vs top (its edge y=1.5um)",
            &built.body,
            crate::clearance::part_distance_probe::Part::Segment([0.1, 5e-6, 5e-9], [0.9, 5e-6, 5e-9]),
            built.faces["top"],
            band,
        );
    }
    if on("f3") {
        // M5e: the fringe at 3 bands, a part 1 cm long, the notch's
        // edge along the chart's axis.
        let built = the_prism(&[(0.0, 0.0), (2.0, 0.0), (2.0, 1.0), (1.0, 1.0), (1.0, 2.0), (0.0, 2.0)], -1.0, 0.0);
        let d = 3.0 * self::band();
        report_part(
            "(M5e) fringe 3 bands, 1 cm, the edge on the chart's axis",
            &built.body,
            crate::clearance::part_distance_probe::Part::Segment([1.0 + d, 1.495, 0.0], [1.0 + d, 1.505, 0.0]),
            built.faces["top"],
            band,
        );
    }
    if on("fs") {
        // M5e: the same, the notch's edge at 30° to the chart's axes
        // (from (1, 1) along (sin 30°, cos 30°)); the part beside it.
        let (s30, c30) = (0.5_f64, 0.75_f64.sqrt());
        let built = the_prism(&[(0.0, 0.0), (2.0, 0.0), (2.0, 1.0), (1.0, 1.0), (1.0 + s30, 1.0 + c30), (0.0, 1.0 + c30)], -1.0, 0.0);
        let d = 3.0 * self::band();
        let m = [1.0 + 0.5 * s30 + d * c30, 1.0 + 0.5 * c30 - d * s30];
        report_part(
            "(M5e) fringe 3 bands, 1 cm, the edge at 30°",
            &built.body,
            crate::clearance::part_distance_probe::Part::Segment(
                [m[0] - 0.005 * s30, m[1] - 0.005 * c30, 0.0],
                [m[0] + 0.005 * s30, m[1] + 0.005 * c30, 0.0],
            ),
            built.faces["top"],
            band,
        );
    }
    if on("us") {
        // M5e: the undercut with the face's edge at 30°: from (0, 1.5 µm)
        // along (cos 30°, sin 30°) for 0.8; the part 3.5 µm past it on
        // the outer side, 5e-9 up, 0.7 long.
        let (s30, c30) = (0.5_f64, 0.75_f64.sqrt());
        let e0 = [0.0, 1.5e-6];
        let e1 = [0.8 * c30, 1.5e-6 + 0.8 * s30];
        let built = the_prism(&[(0.0, -1.0), (2.0, -1.0), (2.0, 1.0), (e1[0], 1.0), (e1[0], e1[1]), (e0[0], e0[1])], -1.0, 0.0);
        let n = [-s30 * 3.5e-6, c30 * 3.5e-6];
        let at = |t: f64| [e0[0] + t * c30 + n[0], e0[1] + t * s30 + n[1], 5e-9];
        report_part(
            "(M5e) undercut, the edge at 30°",
            &built.body,
            crate::clearance::part_distance_probe::Part::Segment(at(0.05), at(0.75)),
            built.faces["top"],
            band,
        );
    }
    if on("d") {
        // M5d, synthetically: the rest of an edge of `B` past where it
        // first clears the band, read as a straight piece from 2 bands
        // over `A` down to half a band over `A`'s interior.
        let built = the_box([0.0, 0.0, -1.0], [1.0, 1.0, 0.0]);
        report_part(
            "(M5d) the rest of the edge, 2e-8 down to 5e-9 over the top",
            &built.body,
            crate::clearance::part_distance_probe::Part::Segment([0.3, 0.5, 2e-8], [0.6, 0.5, 5e-9]),
            built.faces["top"],
            band,
        );
    }
    if on("5") {
        // The fringe: the top of an L-shaped prism, its notch
        // `[1, 2] × [1, 2]`; the part on the face's plane over the notch,
        // `k` bands past the inner edge `x = 1`, inside the window.
        let built = the_prism(&[(0.0, 0.0), (2.0, 0.0), (2.0, 1.0), (1.0, 1.0), (1.0, 2.0), (0.0, 2.0)], -1.0, 0.0);
        let len: f64 = std::env::var("M5_FRINGE_LEN").map_or(0.8, |w| w.parse().unwrap());
        for k in [0.5, 1.0, 1.5, 2.0, 3.0, 5.0] {
            let d = k * self::band();
            report_part(
                &format!("(5) fringe {k} bands past the edge, part {len} long"),
                &built.body,
                crate::clearance::part_distance_probe::Part::Segment([1.0 + d, 1.5 - 0.5 * len, 0.0], [1.0 + d, 1.5 + 0.5 * len, 0.0]),
                built.faces["top"],
                band,
            );
        }
    }
}

/// **The flap with the plate cut away beneath it** (`embed/near-run`'s
/// `the_flap`, its length a parameter): the box `[0,len]×[−1,w]×[−1,0]`
/// whose top bends at `S` (`y = z = 0`): the plate `A` (`z = 0`, `y ≤ 0`)
/// and the flap `B` rising from `S` to its far edge `P` at `y = w`,
/// `z = h`, closed by the wall `C` under `P`.
fn the_flap(w: f64, h: f64, len: f64) -> Built {
    polyhedron(
        &[
            ("L0", [0.0, -1.0, -1.0]),
            ("L1", [len, -1.0, -1.0]),
            ("A0", [0.0, -1.0, 0.0]),
            ("A1", [len, -1.0, 0.0]),
            ("S0", [0.0, 0.0, 0.0]),
            ("S1", [len, 0.0, 0.0]),
            ("P0", [0.0, w, h]),
            ("P1", [len, w, h]),
            ("C0", [0.0, w, -1.0]),
            ("C1", [len, w, -1.0]),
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

/// **M6**: the prototype reader under the placement chosen by
/// `M6_PLACE` (unset: the kernel's; `a1`, `a2`: the probe's copy at the
/// trim's error), on the fringe, the flap, the cost rows and the tongues.
/// `M6_ONLY` picks rows; `M6_LEN` the fringe's and the flap's length.
/// Run with `M6_PLACE=a2 cargo test -p topo --lib m6_the_rows_are_read -- --ignored --nocapture`.
#[test]
#[ignore = "measurement: the near-locus probe's M6"]
fn m6_the_rows_are_read() {
    use crate::clearance::part_distance_probe::Part;
    let only = std::env::var("M6_ONLY").unwrap_or_default();
    let on = |k: &str| only.is_empty() || only.split(',').any(|o| o == k);
    let len: f64 = std::env::var("M6_LEN").map_or(1e-2, |w| w.parse().unwrap());
    let place = std::env::var("M6_PLACE").unwrap_or_else(|_| "kernel".into());
    let band = Band::linear(tol()).unwrap();
    let b = self::band();
    if on("fringe") {
        let built = the_prism(&[(0.0, 0.0), (2.0, 0.0), (2.0, 1.0), (1.0, 1.0), (1.0, 2.0), (0.0, 2.0)], -1.0, 0.0);
        for k in [0.5, 1.0, 1.05, 1.1, 1.2, 1.5, 2.0, 3.0, 5.0] {
            let d = k * b;
            report_part(
                &format!("[{place}] fringe {k} bands, part {len}"),
                &built.body,
                Part::Segment([1.0 + d, 1.5 - 0.5 * len, 0.0], [1.0 + d, 1.5 + 0.5 * len, 0.0]),
                built.faces["top"],
                band,
            );
        }
    }
    if on("flap") {
        let built = the_flap(1.5 * b, 1.5 * b * 1e-3, len);
        for (name, part) in strangers_of(&built.body, built.faces["B"], built.faces["A"]) {
            report_part(&format!("[{place}] flap 15 nm, {len} long, part {name} of B vs A"), &built.body, part, built.faces["A"], band);
        }
    }
    if on("raised") {
        // A part 0.9 band over the face's plane and 0.5 band outside its
        // edge: 1.03 bands from the face, its foot within the band of the
        // edge.
        let built = the_prism(&[(0.0, 0.0), (2.0, 0.0), (2.0, 1.0), (1.0, 1.0), (1.0, 2.0), (0.0, 2.0)], -1.0, 0.0);
        for (hk, dk) in [(0.9, 0.5), (0.87, 0.5), (0.95, 0.3), (2.0, 0.5), (1.0, 0.5), (1.0, 1.0)] {
            report_part(
                &format!("[{place}] raised {hk} bands up, {dk} out, part {len}"),
                &built.body,
                Part::Segment([1.0 + dk * b, 1.5 - 0.5 * len, hk * b], [1.0 + dk * b, 1.5 + 0.5 * len, hk * b]),
                built.faces["top"],
                band,
            );
        }
    }
    if on("undercut") {
        let built = the_prism(&[(0.0, -1.0), (2.0, -1.0), (2.0, 1.0), (1.0, 1.0), (1.0, 1.5e-6), (0.0, 1.5e-6)], -1.0, 0.0);
        report_part(&format!("[{place}] undercut 0.8 m at 3.5 um"), &built.body, Part::Segment([0.1, 5e-6, 5e-9], [0.9, 5e-6, 5e-9]), built.faces["top"], band);
    }
    if on("tongues") {
        for (what, built) in [
            ("tongue", the_tongue(0.5 * b, 1e-2, 0.2, 1.5)),
            ("control tongue", the_tongue(5.0 * b, 1e-2, 0.2, 1.5)),
            ("clear tongue", the_tongue(5.0 * b, 1e-3, 0.2, 1.0)),
        ] {
            read_parts(&format!("[{place}] {what}"), &built, "A", "B");
        }
    }
}

/// **The flap beside an L-shaped plate** (measurement only): the flap
/// of `the_flap` (`B` rising from `S`, `y = z = 0` over `x ∈ [0, len]`,
/// to its far edge `P` at `y = w`, `z = h`, closed by `C` under it),
/// its plate `A` (`z = 0`) an L in plan: the slab `[0, L2] × [−1, 0]`
/// and an arm `[len + 0.5, L2] × [0, 1]` (`L2 = len + 1`), so `A`'s
/// window holds `P` while `A`'s trim stops at `S`.
fn the_l_flap(w: f64, h: f64, len: f64) -> Built {
    let (g, l2, yy) = (len + 0.5, len + 1.0, 1.0);
    polyhedron(
        &[
            ("L0", [0.0, -1.0, -1.0]),
            ("R0", [l2, -1.0, -1.0]),
            ("A0", [0.0, -1.0, 0.0]),
            ("A2", [l2, -1.0, 0.0]),
            ("S0", [0.0, 0.0, 0.0]),
            ("S1", [len, 0.0, 0.0]),
            ("P0", [0.0, w, h]),
            ("P1", [len, w, h]),
            ("C0", [0.0, w, -1.0]),
            ("C1", [len, w, -1.0]),
            ("D1", [len, 0.0, -1.0]),
            ("G0", [g, 0.0, 0.0]),
            ("G1", [g, 0.0, -1.0]),
            ("H0", [g, yy, 0.0]),
            ("H1", [g, yy, -1.0]),
            ("K0", [l2, yy, 0.0]),
            ("K1", [l2, yy, -1.0]),
        ],
        &[
            ("A", &["A0", "A2", "K0", "H0", "G0", "S1", "S0"]),
            ("B", &["S0", "S1", "P1", "P0"]),
            ("C", &["C1", "C0", "P0", "P1"]),
            ("front", &["L0", "A0", "S0", "P0", "C0"]),
            ("fend", &["D1", "C1", "P1", "S1"]),
            ("gapwall", &["D1", "S1", "G0", "G1"]),
            ("armin", &["G1", "G0", "H0", "H1"]),
            ("armback", &["H1", "H0", "K0", "K1"]),
            ("right", &["R0", "K1", "K0", "A2"]),
            ("left", &["L0", "R0", "A2", "A0"]),
            ("bottom", &["L0", "C0", "C1", "D1", "G1", "H1", "K1", "R0"]),
        ],
        L_FLAP_POSE,
    )
}

/// The L-plate flap at 1.5 bands (`w = 1.5·band`, sine 1e-3), at the
/// lengths `1e-4` and `1e-2`, through the verdict door over every face
/// and over `A, B`. Prints.
#[test]
#[ignore = "measurement: the L-plate flap"]
fn the_l_flap_is_read() {
    let b = Band::linear(tol()).unwrap().escalate();
    let cases = [
        ("rectangular flap, len 1".to_string(), the_flap(1.5 * b, 1.5 * b * 1e-3, 1.0)),
        ("L-flap 1.5 bands, len 0.0001".to_string(), the_l_flap(1.5 * b, 1.5 * b * 1e-3, 1e-4)),
        ("L-flap 1.5 bands, len 0.01".to_string(), the_l_flap(1.5 * b, 1.5 * b * 1e-3, 1e-2)),
    ];
    for (what, built) in cases {
        println!("LFLAP {SCALAR} {what}: faces {:?}", built.faces.iter().collect::<Vec<_>>());
        match crate::geometric(&built.body, tol()) {
            Err(e) => println!("LFLAP {SCALAR} {what}: tier 3 refuses: {e:?}"),
            Ok(geometric) => {
                let band = Band::linear(tol()).unwrap();
                let budgets = crate::clearance::Budgets {
                    max_cell_depth: crate::clearance::DEFAULT_MAX_CELL_DEPTH,
                    max_cell_pairs: 65_536,
                };
                let started = std::time::Instant::now();
                let all: Vec<FaceKey> = built.body.faces().map(|(k, _)| k).collect();
                let whole = crate::clearance::embedded(&geometric, all, band, budgets);
                let t_whole = started.elapsed().as_secs_f64();
                let pair = crate::clearance::embedded(&geometric, vec![built.faces["A"], built.faces["B"]], band, budgets);
                println!("LFLAP {SCALAR} {what}: body {:?} ({t_whole:.2}s) | A,B {:?}", whole.verdict, pair.verdict);
            }
        }
    }
}
const L_FLAP_POSE: Pose = POSES[0];
