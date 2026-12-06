//! **Probe**: the revolved notch (a copy of
//! `crate::revolved_notch_bodies`' builder) and the clear tongue (a copy
//! of `the_tongue` from `near_run_bodies/rows.rs` on `embed/near-run`),
//! each pair read alone, with the verdict, the receipt and the wall time.
//! Nothing asserted: run with
//! `CAD_TOLERANCE_EPS=1e-9 cargo test -p topo --lib notch_trace_probe -- --ignored --nocapture --test-threads=1`.
#![allow(clippy::unwrap_used, clippy::expect_used, clippy::panic, dead_code)]

use crate::Body;
use crate::clearance::Budgets;
use crate::construction::{FaceSurface, MefSite, MevSite};
use crate::test_support_fixtures::{describe_as_intersections, line, plane_every_face};
use crate::{EdgeKey, FaceKey, FinishedBody as _, HalfEdgeKey, VertexKey};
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

/// 0.7 rad about `(1, 2, 3)` through `(0.3, −0.2, 0.1)`.
fn turned(p: P) -> P {
    let c = [0.3, -0.2, 0.1];
    let w = turn([p[0] - c[0], p[1] - c[1], p[2] - c[2]]);
    core::array::from_fn(|i| c[i] + w[i])
}

/// [`turned`]'s linear part: 0.7 rad about `(1, 2, 3)`.
fn turn(w: P) -> P {
    let n = 14.0_f64.sqrt();
    let k = [1.0 / n, 2.0 / n, 3.0 / n];
    let (sin, cos) = 0.7_f64.sin_cos();
    let dot = k[0] * w[0] + k[1] * w[1] + k[2] * w[2];
    let cross = [
        k[1] * w[2] - k[2] * w[1],
        k[2] * w[0] - k[0] * w[2],
        k[0] * w[1] - k[1] * w[0],
    ];
    core::array::from_fn(|i| w[i] * cos + cross[i] * sin + k[i] * dot * (1.0 - cos))
}

/// **Where the body is built**: each point stated at `place`, each
/// direction turned by `turn`, so a pose is a body stated at its own
/// coordinates.
#[derive(Clone, Copy)]
struct Pose {
    name: &'static str,
    place: fn(P) -> P,
    turn: fn(P) -> P,
}

/// The poses the body is built in; its mirror image is the as-built
/// body's, finished ([`crate::FinishedBody::mirrored`]).
const POSES: [Pose; 4] = [
    Pose {
        name: "as built",
        place: |p| p,
        turn: |v| v,
    },
    Pose {
        name: "turned about a generic axis",
        place: turned,
        turn,
    },
    Pose {
        name: "a hundred units out",
        place: |p| [p[0] + 100.0, p[1] - 100.0, p[2] + 100.0],
        turn: |v| v,
    },
    Pose {
        name: "at non-dyadic coordinates",
        place: |p| [p[0] + 1.0 / 3.0, p[1] + 0.13, p[2] - 0.7],
        turn: |v| v,
    },
];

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

/// The narrow arm's width: its end five bands over `P`.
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

/// **The notch revolved**: the notch's `(x, y, z)` is the cylindrical
/// `(θ = −0.6·x, r = 1 + y, z)`, placed by `pose`. `P` is a plane
/// annular sector; `S` the flat cone leaving it about its inner arc at
/// the same sine, narrow over the middle of the sector; `T` the 45°
/// cone from `S`'s narrow far ARC up to the outer cylinder; the walls
/// in planes through the axis. The first end of `S` is an arc of two
/// cones, with two radial edges that end beside the shared arc.
fn the_revolved_notch(a_width: f64, pose: Pose) -> Built {
    use geom::{Curve3, Surface};
    use geom_core::Vec3;
    const K: f64 = 0.6;
    let (t, a, _) = slope(a_width);
    let local = NOTCH_CORNERS(a_width);
    let moved = pose.place;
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
    let vec = |v: P| {
        let v = (pose.turn)(v);
        Vec3::new(T::from_f64(v[0]), T::from_f64(v[1]), T::from_f64(v[2]))
    };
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

/// The tongue as `near_run_bodies::rows::the_tongue` builds it, as built.
fn the_tongue(h: f64, y0: f64, w: f64, xt: f64) -> Built {
    let t = h / y0;
    let corners: [(&'static str, P); 14] = [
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
    ];
    let faces: &Faces = &[
        ("bottom", &["L0", "L3", "L2", "L1"]),
        ("front", &["L0", "L1", "U1", "U0"]),
        ("back", &["L2", "L3", "K0", "K1"]),
        ("left", &["L0", "U0", "S0", "K0", "L3"]),
        ("right", &["L1", "L2", "K1", "Te", "Fa", "U1"]),
        ("A", &["U0", "U1", "Fa", "Ga", "S1", "S0"]),
        ("F", &["Ga", "Fa", "Te", "Tb"]),
        ("G", &["S1", "Ga", "Tb"]),
        ("B", &["S0", "S1", "Tb", "Te", "K1", "K0"]),
    ];
    let pos: BTreeMap<&str, P> = corners.iter().copied().collect();
    let spec = |a: &str, b: &str| line(pt(pos[a]), pt(pos[b]));
    let (mut built, _) = topology(&corners, faces, &spec);
    plane_every_face(&mut built.body, tol());
    describe_as_intersections(&mut built.body, tol());
    built
}

/// One reading: the verdict, the receipt's splits and cell pairs, and
/// the wall time, printed as a table row.
fn row(
    what: &str,
    geometric: &crate::Geometric<'_, T>,
    faces: &BTreeMap<&'static str, FaceKey>,
    of: &[&str],
) {
    let band = Band::linear(tol()).unwrap();
    let scope: Vec<FaceKey> = if of.is_empty() {
        geometric.body().faces().map(|(k, _)| k).collect()
    } else {
        of.iter().map(|name| faces[name]).collect()
    };
    let names: BTreeMap<FaceKey, &str> = faces.iter().map(|(n, k)| (*k, *n)).collect();
    let start = std::time::Instant::now();
    let report = crate::clearance::embedded(geometric, scope, band, budgets());
    let secs = start.elapsed().as_secs_f64();
    let r = report.receipt;
    let pairs = r.discharged + r.violated + r.within + r.refused + r.splits;
    let mut verdict = format!("{:?}", report.verdict);
    for (k, n) in &names {
        verdict = verdict.replace(&format!("{k:?}"), n);
    }
    let pair = if of.is_empty() {
        "whole".to_owned()
    } else {
        of.join(",")
    };
    println!(
        "PROBE | {} | {SCALAR} | {what} | {pair} | {verdict} | splits {} | pairs {pairs} | {secs:.2} s",
        tol().eps(),
        r.splits,
    );
}

/// **The table**: the revolved notch turned and mirrored, the clear
/// tongue at its row's five settings, each pair alone and each whole body.
#[test]
#[ignore = "a measurement probe; prints, asserts nothing"]
fn notch_trace_probe_table() {
    let which = std::env::var("PROBE_ROWS").unwrap_or_else(|_| "notch,tongue".to_owned());
    if which.contains("notch") {
        let built = the_revolved_notch(clear(), POSES[0]);
        let as_built = crate::test_support::finished("as built", built.body, tol());
        let reflection = crate::Reflection::across(
            pt([0.1, -0.2, 0.3]),
            geom_core::Vec3::new(T::from_f64(1.0), T::from_f64(2.0), T::from_f64(3.0)),
            tol(),
        )
        .expect("a mirror");
        let mirrored = as_built
            .mirrored(&reflection, tol())
            .expect("a mirror keeps it finished");
        let turned_built = the_revolved_notch(clear(), POSES[1]);
        let turned = crate::test_support::finished("turned", turned_built.body, tol());
        let faces = built.faces;
        let only = std::env::var("PROBE_PAIR").ok();
        let wants = |p: &str| only.as_deref().is_none_or(|o| o == p);
        for (what, body, pairs) in [
            (
                "notch mirrored",
                &mirrored,
                vec![vec!["S", "P"], vec!["P", "T"], vec![]],
            ),
            ("notch turned", &turned, vec![vec!["P", "T"], vec![]]),
            (
                "notch as built",
                &as_built,
                vec![vec!["S", "P"], vec!["P", "T"]],
            ),
        ] {
            for of in pairs {
                let tag = if of.is_empty() {
                    "whole".to_owned()
                } else {
                    of.join(",")
                };
                if wants(&format!("{what}:{tag}")) {
                    row(what, &body.geometric(), &faces, &of);
                }
            }
        }
    }
    if which.contains("tongue") {
        let band = band();
        for (y0, xt) in [
            (1e-2, 1.5),
            (1e-3, 1.0),
            (1e-3, 1.05),
            (1e-3, 1.2),
            (1e-4, 1.01),
        ] {
            let built = the_tongue(5.0 * band, y0, 0.2, xt);
            let geometric = crate::geometric(&built.body, tol()).expect("tier 3 passes");
            let what = format!("tongue y0 {y0:e} xt {xt}");
            row(&what, &geometric, &built.faces, &["A", "B"]);
            if std::env::var("PROBE_TONGUE_WHOLE").is_ok() {
                row(&what, &geometric, &built.faces, &[]);
            }
        }
    }
}

/// **The stored geometry** of `S`, `P` and `T` and of their edges, as
/// built, turned and mirrored, each record's `Debug` cut at 700 bytes.
/// Run with `cargo test -p topo --lib notch_trace_probe_geometry -- --ignored --nocapture`.
#[test]
#[ignore = "a measurement probe; prints, asserts nothing"]
fn notch_trace_probe_geometry() {
    let cut = |s: String| s.chars().take(700).collect::<String>();
    let built = the_revolved_notch(clear(), POSES[0]);
    let as_built = crate::test_support::finished("as built", built.body, tol());
    let reflection = crate::Reflection::across(
        pt([0.1, -0.2, 0.3]),
        geom_core::Vec3::new(T::from_f64(1.0), T::from_f64(2.0), T::from_f64(3.0)),
        tol(),
    )
    .expect("a mirror");
    let mirrored = as_built
        .mirrored(&reflection, tol())
        .expect("a mirror keeps it finished");
    let turned =
        crate::test_support::finished("turned", the_revolved_notch(clear(), POSES[1]).body, tol());
    let faces = built.faces;
    let names: BTreeMap<FaceKey, &str> = faces.iter().map(|(n, k)| (*k, *n)).collect();
    for (what, body) in [
        ("as built", &as_built),
        ("turned", &turned),
        ("mirrored", &mirrored),
    ] {
        let g = body.geometric();
        let b = g.body();
        for name in ["S", "P", "T"] {
            let f = faces[name];
            println!(
                "GEOM {what} face {name} sense={} {}",
                b.get_face(f).unwrap().sense,
                cut(format!("{:?}", b.face_surface(f).unwrap()))
            );
        }
        for (e, edge) in b.edges() {
            let (fa, fb) = crate::readback::edge_sides(b, e).unwrap().faces();
            let (na, nb) = (names[&fa], names[&fb]);
            println!("GEOM {what} key {e:?} {na}|{nb}");
            let pair = [na, nb];
            if !(pair.contains(&"S") && pair.contains(&"P")
                || pair.contains(&"P") && pair.contains(&"T")
                || pair.contains(&"S") && pair.contains(&"T"))
            {
                continue;
            }
            println!(
                "GEOM {what} edge {na}|{nb} curve {}",
                cut(format!("{:?}", b.get_curve_geom(edge.curve).unwrap()))
            );
            for he in [edge.he_plus, edge.he_minus] {
                println!(
                    "GEOM {what} edge {na}|{nb} pcurve {}",
                    cut(format!("{:?}", b.pcurve(he)))
                );
            }
        }
    }
}
