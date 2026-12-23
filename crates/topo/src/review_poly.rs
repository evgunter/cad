#![allow(clippy::all, clippy::pedantic, clippy::unwrap_used, clippy::expect_used, clippy::panic, missing_docs, missing_debug_implementations, dead_code, unused, unreachable_pub)]
//! Reviewer scaffolding: the module's bodies, reachable from an integration target.
pub mod builder {

use crate::Body;
use crate::construction::{FaceSurface, MefSite, MevSite};
use crate::{EdgeKey, FaceKey, HalfEdgeKey, VertexKey};
use geom_core::{Decide, Point3, Real, Tol};
use std::collections::{BTreeMap, BTreeSet};

/// A corner's coordinates.
pub type P = [f64; 3];

/// A polyhedron's topology with its faces by name.
pub struct Built<T: Real> {
    pub body: Body<T>,
    pub faces: BTreeMap<&'static str, FaceKey>,
    /// Its corners by name.
    pub vertices: BTreeMap<&'static str, VertexKey>,
}

/// Faces by name, each a CCW cycle of corner names about its outward
/// normal.
pub type Faces = [(&'static str, &'static [&'static str])];

/// Each edge's curve, from its two corner names.
pub type Spec<'a, T> = dyn Fn(&str, &str) -> geom_brep::EdgeCurveSpec<T> + 'a;

/// A polyhedron by Euler ops from named corners and faces (each a CCW
/// cycle of corner names about its outward normal), every edge
/// `spec(from, to)` and every face on the seed's placeholder; with each
/// edge and its two corner names in the direction its spec was stated.
/// Greedy: struts along face cycles, a face closed by `mef` once one
/// edge of it is missing and its run is contiguous in the seed face's
/// loop.
pub fn topology<T: Decide + crate::AtRestPolicy>(
    corners: &[(&'static str, P)],
    faces: &Faces,
    spec: &Spec<'_, T>,
) -> (Built<T>, Vec<(EdgeKey, &'static str, &'static str)>) {
    let pos: BTreeMap<&str, P> = corners.iter().copied().collect();
    let t = Tol::witness();
    let pt = |p: P| Point3::new(T::from_f64(p[0]), T::from_f64(p[1]), T::from_f64(p[2]));
    let nxt = |body: &Body<T>, he: HalfEdgeKey| body.get_half_edge(he).unwrap().next;
    let start = |body: &Body<T>, he: HalfEdgeKey| body.get_half_edge(he).unwrap().start;
    let mut made: Vec<(EdgeKey, &'static str, &'static str)> = Vec::new();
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
            vertices: verts,
        },
        made,
    )
}
}
pub mod at_f64 {
pub const SCALAR: &str = "f64";
type Scalar=f64;
use crate::clearance::{Budgets, Embedding};
use crate::test_support_fixtures::{describe_as_intersections, line, plane_every_face};
use crate::FaceKey;
use geom_core::{Band, Point3, Real as _, Tol};
use std::collections::BTreeMap;
use super::builder::{Faces, P, topology};
type T = Scalar;
fn tol() -> Tol {
    Tol::witness()
}

fn pt(p: P) -> Point3<T> {
    Point3::new(T::from_f64(p[0]), T::from_f64(p[1]), T::from_f64(p[2]))
}

/// A polyhedron's topology with its faces by name.
type Built = super::builder::Built<T>;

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
    polyhedron_restated(corners, faces, pose, &|_| {})
}

/// [`polyhedron`], with `restate` run on the body once its faces are
/// planed and before its edges are described.
fn polyhedron_restated(
    corners: &[(&'static str, P)],
    faces: &Faces,
    pose: Pose,
    restate: &dyn Fn(&mut Built),
) -> Built {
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
    restate(&mut built);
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
fn wedge_sine() -> f64 {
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
    5.0 * band() / wedge_sine()
}

/// `S`'s slope, its width `a` laid flat, and the height of the wall
/// that closes the body above the narrow arm.
fn slope(a_width: f64) -> (f64, f64, f64) {
    let sine = wedge_sine();
    let t = sine / (1.0 - sine * sine).sqrt();
    let a = a_width * (1.0 - sine * sine).sqrt();
    (t, a, a * t + (1.0 - a))
}

const L_CORNERS: fn(f64) -> [(&'static str, P); 10] = |a_width| {
    let (t, a, h) = slope(a_width);
    [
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
    ]
};

const L_FACES: &Faces = &[
    ("S", &["P0", "P1", "S2", "S3", "S4", "S5"]),
    ("P", &["P0", "P3", "P2", "P1"]),
    ("T", &["S5", "S4", "T1", "T0"]),
    ("step", &["S4", "S3", "T1"]),
    ("end0", &["P0", "S5", "T0", "P3"]),
    ("end2", &["P1", "P2", "S2"]),
    ("back", &["P3", "T0", "T1", "S3", "S2", "P2"]),
];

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

use crate::clearance::Crossing;
use std::sync::atomic::{AtomicUsize, Ordering};

fn sub(a: P, b: P) -> P { [a[0] - b[0], a[1] - b[1], a[2] - b[2]] }
fn dot(a: P, b: P) -> f64 { a[0] * b[0] + a[1] * b[1] + a[2] * b[2] }
fn cross(a: P, b: P) -> P {
    [a[1] * b[2] - a[2] * b[1], a[2] * b[0] - a[0] * b[2], a[0] * b[1] - a[1] * b[0]]
}
fn along(a: P, b: P, t: f64) -> P { core::array::from_fn(|i| a[i] + (b[i] - a[i]) * t) }
fn norm(a: P) -> f64 { dot(a, a).sqrt() }

fn normal(poly: &[P]) -> P {
    // Fan about corner 0: exact enough for thin faces far from the origin.
    let mut n = [0.0; 3];
    for i in 1..poly.len() - 1 {
        let c = cross(sub(poly[i], poly[0]), sub(poly[i + 1], poly[0]));
        for k in 0..3 { n[k] += c[k]; }
    }
    let l = norm(n);
    n.map(|x| x / l)
}

fn pt_seg(p: P, a: P, b: P) -> f64 {
    let d = sub(b, a);
    let t = (dot(sub(p, a), d) / dot(d, d)).clamp(0.0, 1.0);
    norm(sub(p, along(a, b, t)))
}

fn pt_poly(p: P, poly: &[P]) -> f64 {
    let n = normal(poly);
    let h = dot(sub(p, poly[0]), n);
    let q: P = core::array::from_fn(|i| p[i] - n[i] * h);
    let drop = (0..3).max_by(|&i, &j| n[i].abs().total_cmp(&n[j].abs())).unwrap();
    let (i, j) = ((drop + 1) % 3, (drop + 2) % 3);
    let m = poly.len();
    let mut inside = false;
    for k in 0..m {
        let (a, b) = (poly[k], poly[(k + 1) % m]);
        if (a[j] > q[j]) != (b[j] > q[j]) && q[i] < a[i] + (q[j] - a[j]) / (b[j] - a[j]) * (b[i] - a[i]) {
            inside = !inside;
        }
    }
    let side = (0..m).map(|k| pt_seg(p, poly[k], poly[(k + 1) % m])).fold(f64::INFINITY, f64::min);
    if inside { h.abs().min(side) } else { side }
}

fn seg_seg(a: P, b: P, c: P, d: P) -> f64 {
    let (u, v, w) = (sub(b, a), sub(d, c), sub(a, c));
    let n = cross(u, v);
    let ends = pt_seg(a, c, d).min(pt_seg(b, c, d)).min(pt_seg(c, a, b)).min(pt_seg(d, a, b));
    let nn = dot(n, n);
    if nn > 1e-24 * dot(u, u) * dot(v, v) {
        let s = dot(cross(v, w), n) / nn;
        let t = dot(cross(u, w), n) / nn;
        if (0.0..=1.0).contains(&s) && (0.0..=1.0).contains(&t) {
            return ends.min((dot(w, n) / nn.sqrt()).abs());
        }
    }
    ends
}

fn seg_poly(a: P, b: P, poly: &[P]) -> f64 {
    let m = poly.len();
    let mut d = pt_poly(a, poly).min(pt_poly(b, poly));
    for k in 0..m { d = d.min(seg_seg(a, b, poly[k], poly[(k + 1) % m])); }
    let n = normal(poly);
    let (ha, hb) = (dot(sub(a, poly[0]), n), dot(sub(b, poly[0]), n));
    if ha * hb < 0.0 { d = d.min(pt_poly(along(a, b, ha / (ha - hb)), poly)); }
    d
}

pub(super) struct Case {
    corners: Vec<(&'static str, P)>,
    faces: Vec<(&'static str, &'static [&'static str])>,
}

/// The least distance of a part off what two faces share (or of two faces
/// that share nothing), with its names; and the least distance an edge that
/// meets the shared cells comes back to past where it first left the band.
struct Truth { part: (f64, String), rest: (f64, String) }

fn truth(c: &Case, k: f64) -> Truth {
    let pos: BTreeMap<&str, P> = c.corners.iter().copied().collect();
    let mut part = (f64::INFINITY, String::new());
    let mut rest = (f64::INFINITY, String::new());
    for &(fa, ca) in &c.faces {
        for &(fb, cb) in &c.faces {
            if fa == fb { continue; }
            let poly: Vec<P> = cb.iter().map(|v| pos[v]).collect();
            let shared: Vec<&str> = ca.iter().filter(|v| cb.contains(v)).copied().collect();
            let nb = cb.len();
            let edge_of_b = |x: &str, y: &str| {
                (0..nb).any(|i| (cb[i] == x && cb[(i + 1) % nb] == y) || (cb[i] == y && cb[(i + 1) % nb] == x))
            };
            for i in 0..ca.len() {
                let (x, y) = (ca[i], ca[(i + 1) % ca.len()]);
                if !shared.contains(&x) {
                    let d = pt_poly(pos[x], &poly);
                    if d < part.0 { part = (d, format!("{x} of {fa} to {fb}")); }
                }
                if edge_of_b(x, y) { continue; }
                let (sx, sy) = (shared.contains(&x), shared.contains(&y));
                if !sx && !sy {
                    let d = seg_poly(pos[x], pos[y], &poly);
                    if d < part.0 { part = (d, format!("{x}{y} of {fa} to {fb}")); }
                } else {
                    // Sampled: from each shared end out to the first leave,
                    // then the least past it.
                    let ts: Vec<f64> = {
                        let mut t: Vec<f64> = (0..=800).map(|i| f64::from(i) / 800.0).collect();
                        for i in 1..60 { let h = 0.6f64.powi(i); t.push(h); t.push(1.0 - h); }
                        t.sort_by(f64::total_cmp);
                        t
                    };
                    let ds: Vec<f64> = ts.iter().map(|&t| pt_poly(along(pos[x], pos[y], t), &poly)).collect();
                    let lo = if sx { ds.iter().position(|&d| d > k) } else { Some(0) };
                    let hi = if sy { ds.iter().rposition(|&d| d > k) } else { Some(ds.len() - 1) };
                    match (lo, hi) {
                        (Some(lo), Some(hi)) if lo <= hi => {
                            let d = ds[lo..=hi].iter().copied().fold(f64::INFINITY, f64::min);
                            if d < rest.0 && d < k { rest = (d, format!("{x}{y} of {fa} to {fb}")); }
                        }
                        _ => rest = (0.0, format!("{x}{y} of {fa} to {fb} never leaves")),
                    }
                }
            }
        }
    }
    Truth { part, rest }
}

fn leak(s: String) -> &'static str { Box::leak(s.into_boxed_str()) }

/// A right prism over a simple CCW polygon, `d` deep.
pub(super) fn prism(poly: &[(f64, f64)], d: f64) -> Case {
    let n = poly.len();
    let b: Vec<&'static str> = (0..n).map(|i| leak(format!("b{i}"))).collect();
    let t: Vec<&'static str> = (0..n).map(|i| leak(format!("t{i}"))).collect();
    let mut corners = Vec::new();
    for i in 0..n { corners.push((b[i], [poly[i].0, poly[i].1, 0.0])); }
    for i in 0..n { corners.push((t[i], [poly[i].0, poly[i].1, d])); }
    let mut faces: Vec<(&'static str, &'static [&'static str])> = Vec::new();
    faces.push(("bot", b.iter().rev().copied().collect::<Vec<_>>().leak()));
    for i in 0..n {
        let j = (i + 1) % n;
        faces.push((leak(format!("w{i}")), vec![b[i], b[j], t[j], t[i]].leak()));
    }
    faces.push(("top", t.clone().leak()));
    Case { corners, faces }
}

fn tetra(p: [P; 4]) -> Case {
    let v = ["a", "b", "c", "d"];
    let vol = dot(cross(sub(p[1], p[0]), sub(p[2], p[0])), sub(p[3], p[0]));
    let mut f: Vec<(&'static str, Vec<&'static str>)> = vec![
        ("abc", vec!["a", "c", "b"]), ("abd", vec!["a", "b", "d"]),
        ("bcd", vec!["b", "c", "d"]), ("cad", vec!["c", "a", "d"]),
    ];
    if vol < 0.0 { for (_, c) in &mut f { c.reverse(); } }
    Case {
        corners: (0..4).map(|i| (v[i], p[i])).collect(),
        faces: f.into_iter().map(|(n, c)| (n, &*c.leak())).collect(),
    }
}

pub(super) fn tongue(h: f64, y0: f64, w: f64, xt: f64) -> Case {
    let t = h / y0;
    Case {
        corners: vec![
            ("L0", [0.0, -1.0, -1.0]), ("L1", [4.0, -1.0, -1.0]), ("L2", [4.0, 1.0, -1.0]),
            ("L3", [0.0, 1.0, -1.0]), ("U0", [0.0, -1.0, 0.0]), ("U1", [4.0, -1.0, 0.0]),
            ("S0", [0.0, 0.0, 0.0]), ("S1", [1.0, 0.0, 0.0]),
            ("Ga", [1.0 + (xt - 1.0) * (1.0 + w), y0 * (1.0 + w), 0.0]),
            ("Tb", [xt, y0, h]), ("Fa", [4.0, y0 * (1.0 + w), 0.0]), ("Te", [4.0, y0, h]),
            ("K0", [0.0, 1.0, t]), ("K1", [4.0, 1.0, t]),
        ],
        faces: vec![
            ("bottom", &["L0", "L3", "L2", "L1"]), ("front", &["L0", "L1", "U1", "U0"]),
            ("back", &["L2", "L3", "K0", "K1"]), ("left", &["L0", "U0", "S0", "K0", "L3"]),
            ("right", &["L1", "L2", "K1", "Te", "Fa", "U1"]),
            ("A", &["U0", "U1", "Fa", "Ga", "S1", "S0"]), ("F", &["Ga", "Fa", "Te", "Tb"]),
            ("G", &["S1", "Ga", "Tb"]), ("B", &["S0", "S1", "Tb", "Te", "K1", "K0"]),
        ],
    }
}

fn posed(c: &Case, pose: Pose) -> Case {
    Case {
        corners: c.corners.iter().map(|&(n, p)| (n, (pose.map)(p))).collect(),
        faces: c.faces.clone(),
    }
}

static BAD: AtomicUsize = AtomicUsize::new(0);

/// One body: built, tier 3, the question, the oracle. Prints a line where
/// the verdict and the oracle disagree, or always under `REVIEW_ALL`.
fn ask(family: &str, what: &str, c: &Case, pose: Pose, tally: &mut BTreeMap<String, usize>) {
    let k = band();
    let tr = truth(&posed(c, pose), k);
    // The build panics where a Newell plane or an edge refuses: no body.
    let built = std::panic::catch_unwind(std::panic::AssertUnwindSafe(|| polyhedron(&c.corners, &c.faces, pose)));
    let mut count = |s: &str| *tally.entry(s.to_owned()).or_default() += 1;
    let truth_kind = if tr.part.0 < 0.99 * k { "IN" } else if tr.part.0 <= 1.01 * k { "EDGE" }
        else if tr.rest.0 < 0.99 * k { "REST" } else if tr.rest.0 < k { "EDGE" } else { "VALID" };
    let Ok(built) = built else { count(&format!("{truth_kind}: unbuilt")); return };
    let Ok(geometric) = crate::geometric(&built.body, tol()) else {
        count(&format!("{truth_kind}: tier3 refuses"));
        return;
    };
    let pairs = if truth_kind == "VALID" { 65_536 } else { 4096 };
    let all: Vec<FaceKey> = built.body.faces().map(|(k, _)| k).collect();
    let start = std::time::Instant::now();
    let r = crate::clearance::embedded(&geometric, all, Band::linear(tol()).unwrap(),
        Budgets { max_cell_depth: crate::clearance::DEFAULT_MAX_CELL_DEPTH, max_cell_pairs: pairs });
    let secs = start.elapsed().as_secs_f64();
    let kind = match &r.verdict {
        Embedding::Embedded => "Embedded".to_owned(),
        Embedding::Crosses(Crossing::Coincidence { .. }) => "Crosses(coincidence)".to_owned(),
        Embedding::Crosses(_) => "Crosses".to_owned(),
        Embedding::Refused(e) => format!("Refused({})", format!("{e:?}").split([' ', '{', '(']).next().unwrap()),
        #[allow(unreachable_patterns)]
        other => format!("{other:?}"),
    };
    count(&format!("{truth_kind}: {kind}"));
    let bad = match truth_kind {
        "IN" => kind == "Embedded",
        "REST" => kind == "Embedded",
        "VALID" => kind != "Embedded",
        _ => false,
    };
    if bad { BAD.fetch_add(1, Ordering::Relaxed); }
    if bad || std::env::var("REVIEW_ALL").is_ok() || secs > 10.0 {
        println!("{} {SCALAR} {family} {what} [{}]: truth {truth_kind} part {:.3e} ({}) rest {:.3e} ({}) -> {kind} {secs:.2}s {}",
            if bad { "DISAGREE" } else { "ok" }, pose.name, tr.part.0 / k, tr.part.1, tr.rest.0 / k, tr.rest.1,
            if bad { format!("{:?} splits {}", r.verdict, r.receipt.splits) } else { String::new() });
    }
}

struct Rng(u64);
impl Rng {
    fn f(&mut self) -> f64 {
        self.0 ^= self.0 << 13; self.0 ^= self.0 >> 7; self.0 ^= self.0 << 17;
        (self.0 >> 11) as f64 / (1u64 << 53) as f64
    }
    fn r(&mut self, a: f64, b: f64) -> f64 { a + (b - a) * self.f() }
}

fn report(name: &str, tally: &BTreeMap<String, usize>) {
    for (k, n) in tally { println!("TALLY {SCALAR} {name}: {k}: {n}"); }
}

const KS: [f64; 7] = [0.02, 0.5, 0.95, 1.05, 1.5, 5.0, 40.0];

/// Tetrahedra whose apex stands `k` bands off the base, at four scales.
pub fn probe_tetra() {
    let mut rng = Rng(0x9e37_79b9_7f4a_7c15);
    let mut tally = BTreeMap::new();
    for scale in [1e-3, 1e-2, 1.0, 100.0] {
        for &k in &KS {
            for n in 0..6 {
                let pose = POSES[n % 5];
                let mut q = || [scale * rng.r(-1.0, 1.0), scale * rng.r(-1.0, 1.0)];
                let (a, b, c, f) = (q(), q(), q(), q());
                let z = k * band();
                let area = (b[0] - a[0]) * (c[1] - a[1]) - (b[1] - a[1]) * (c[0] - a[0]);
                if area.abs() < 0.05 * scale * scale { continue; }
                let t = tetra([[a[0], a[1], 0.0], [b[0], b[1], 0.0], [c[0], c[1], 0.0], [f[0], f[1], z]]);
                ask("tetra", &format!("scale {scale} k {k} #{n}"), &t, pose, &mut tally);
            }
        }
    }
    report("tetra", &tally);
}

/// Wedge prisms and their complements (a V groove), narrow arms off a wide
/// face, at every opening whose far edge stands `k` bands off.
pub fn probe_prisms() {
    let mut tally = BTreeMap::new();
    for depth in [1e-3, 1.0, 30.0] {
        for reach in [1e-6, 1e-4, 1e-2, 1.0] {
            for &k in &KS {
                let h = k * band();
                for (i, pose) in poses().into_iter().enumerate().filter(|(i, _)| i % 2 == 0) {
                    let _ = i;
                    // A thin wedge.
                    ask("wedge", &format!("d {depth} r {reach} k {k}"), &prism(&[(0.0, 0.0), (reach, 0.0), (reach, h)], depth), pose, &mut tally);
                    // Its complement: a groove in a block.
                    let g = [(-2.0 * reach, -reach), (2.0 * reach, -reach), (2.0 * reach, reach), (0.5 * h, reach), (0.0, 0.0), (-0.5 * h, reach), (-2.0 * reach, reach)];
                    ask("groove", &format!("d {depth} r {reach} k {k}"), &prism(&g, depth), pose, &mut tally);
                    // A strip k bands wide standing at a right angle, and at an obtuse one, on a wide plate.
                    let s = [(0.0, 0.0), (reach, 0.0), (reach, h), (2.0 * reach, h), (2.0 * reach, 2.0 * reach), (0.0, 2.0 * reach)];
                    ask("step", &format!("d {depth} r {reach} k {k}"), &prism(&s, depth), pose, &mut tally);
                    let o = [(0.0, 0.0), (reach, 0.0), (reach + 0.8 * h, 0.6 * h), (2.0 * reach, 0.6 * h), (2.0 * reach, 2.0 * reach), (0.0, 2.0 * reach)];
                    ask("obtuse", &format!("d {depth} r {reach} k {k}"), &prism(&o, depth), pose, &mut tally);
                    // A slot: a wall passing k bands from a corner it does not meet.
                    let c = [(0.0, 0.0), (reach, 0.0), (reach, reach), (h, h), (h, 2.0 * reach), (0.0, 2.0 * reach)];
                    ask("near corner", &format!("d {depth} r {reach} k {k}"), &prism(&c, depth), pose, &mut tally);
                }
            }
        }
    }
    report("prisms", &tally);
}

/// The control tongue's family: what `OpensWithinBand` refused.
pub fn probe_tongues() {
    let mut tally = BTreeMap::new();
    for h in [0.5, 0.95, 1.05, 2.0, 5.0, 30.0] {
        for y0 in [1e-4, 1e-3, 1e-2, 0.2] {
            for w in [0.0, 0.2, 1.0] {
                for xt in [1.0, 1.001, 1.5] {
                    let p = POSES[(((h * 7.0) as usize) + ((w * 10.0) as usize)) % 5];
                    for pose in [POSES[0], p] {
                        ask("tongue", &format!("h {h} y0 {y0} w {w} xt {xt}"), &tongue(h * band(), y0, w, xt), pose, &mut tally);
                    }
                }
            }
        }
    }
    report("tongues", &tally);
}

/// The L, the notch and the taper of this module across the band.
pub fn probe_arms() {
    let mut tally = BTreeMap::new();
    for &k in &KS {
        for pose in poses() {
            let a = k * band() / wedge_sine();
            let case = |c: &[(&'static str, P)], f: &Faces| Case { corners: c.to_vec(), faces: f.to_vec() };
            ask("L", &format!("k {k}"), &case(&L_CORNERS(a), L_FACES), pose, &mut tally);
            ask("notch", &format!("k {k}"), &case(&NOTCH_CORNERS(a), NOTCH_FACES), pose, &mut tally);
        }
    }
    report("arms", &tally);
}

/// Pyramids over a random star-shaped base with one base corner pulled to
/// `k` bands of a wall or edge it does not meet, and prisms of the same.
pub fn probe_stars() {
    let mut rng = Rng(0xdead_beef_1234_5678);
    let mut tally = BTreeMap::new();
    for n in 0..160 {
        let m = 5 + n % 4;
        let scale = [1e-2, 1.0, 20.0][n % 3];
        let k = KS[n % 7];
        let mut poly: Vec<(f64, f64)> = (0..m).map(|i| {
            let a = core::f64::consts::TAU * (i as f64 + rng.r(-0.3, 0.3)) / m as f64;
            let r = scale * rng.r(0.4, 1.0);
            (r * a.cos(), r * a.sin())
        }).collect();
        // Corner 0 pulled across to k bands short of edge 2–3.
        let (a, b) = (poly[2], poly[3]);
        let t = rng.r(0.25, 0.75);
        let l = ((b.0 - a.0).powi(2) + (b.1 - a.1).powi(2)).sqrt();
        let nrm = (-(b.1 - a.1) / l, (b.0 - a.0) / l);
        poly[0] = (a.0 + (b.0 - a.0) * t + nrm.0 * k * band(), a.1 + (b.1 - a.1) * t + nrm.1 * k * band());
        let simple = (0..m).all(|i| (0..m).all(|j| {
            let d = (j + m - i) % m;
            if d < 2 || d == m - 1 { return true; }
            let p = |q: (f64, f64)| [q.0, q.1, 0.0];
            let (a, b, c, d) = (p(poly[i]), p(poly[(i + 1) % m]), p(poly[j]), p(poly[(j + 1) % m]));
            let s = |x: P, y: P, z: P| cross(sub(y, x), sub(z, x))[2];
            !(s(a, b, c) * s(a, b, d) < 0.0 && s(c, d, a) * s(c, d, b) < 0.0)
        }));
        if !simple { continue; }
        let pose = POSES[n % 5];
        ask("star prism", &format!("#{n} k {k} scale {scale}"), &prism(&poly, scale * rng.r(0.01, 1.0)), pose, &mut tally);
    }
    report("stars", &tally);
}

/// Whether the crate's asks are switched off (`REVIEW_MUT`), read for the label.
/// A rim of one face laid within a few roundings of another's plane, the two
/// sharing a vertex alone: every corner as posed is printed exactly, with the
/// pair's verdict, for an exact reader outside.
pub fn probe_rounding() {
    let mut rng = Rng(0x1357_9bdf_2468_ace1);
    for n in 0..240 {
        let t = [0.0, 1.1, 2.3][n % 3];
        let r = [1.0, 0.01, 30.0][(n / 3) % 3];
        let nudge = [0.0, 1e-16, -1e-16, 1e-15, -1e-15, 1e-13, -1e-13, 1e-11, -1e-11, 3e-9, -3e-9][n % 11] * r;
        let a = rng.r(75.0, 105.0).to_radians();
        let turn = |p: P| -> P {
            let (s, c) = f64::sin_cos(t);
            let q = [p[0] * c - p[1] * s, p[0] * s + p[1] * c, p[2]];
            let (s, c) = f64::sin_cos(0.37 * t);
            [q[0], q[1] * c - q[2] * s, q[1] * s + q[2] * c]
        };
        let fl = |d: f64, l: f64| -> P { [r * l * d.to_radians().cos(), r * l * d.to_radians().sin(), 0.0] };
        let wa = |g: f64, l: f64| -> P { [0.0, r * l * g.sin(), r * l * g.cos()] };
        let _ = a;
        let corners: Vec<(&'static str, P)> = vec![
            ("O", [0.0; 3]), ("Q1", fl(35.0, 4.0)), ("Q2", [nudge, 3.0 * r, 0.0]),
            ("Z", [0.9 * r, 2.7 * r, 0.9 * r]), ("W1", wa(a - 0.55, 4.0)), ("W2", wa(a + 0.52, 4.0)), ("Pk", [r, 6.0 * r, 0.3 * r]),
        ];
        let corners: Vec<(&'static str, P)> = corners.into_iter().map(|(n, p)| (n, turn(p))).collect();
        let faces: Vec<(&'static str, &'static [&'static str])> = vec![
            ("B", &["O", "Q1", "Q2"]), ("X1", &["O", "Q2", "Z"]), ("X2", &["O", "Z", "W1"]), ("A", &["O", "W1", "W2"]),
            ("Y", &["O", "W2", "Q1"]), ("PB", &["Pk", "Q2", "Q1"]), ("PX1", &["Pk", "Z", "Q2"]), ("PX2", &["Pk", "W1", "Z"]),
            ("PA", &["Pk", "W2", "W1"]), ("PY", &["Pk", "Q1", "W2"]),
        ];
        let Ok(built) = std::panic::catch_unwind(std::panic::AssertUnwindSafe(|| polyhedron(&corners, &faces, POSES[0]))) else { println!("ROUND unbuilt"); continue };
        let Ok(g) = crate::geometric(&built.body, tol()) else { println!("ROUND tier3"); continue };
        let v = crate::clearance::embedded(&g, vec![built.faces["A"], built.faces["B"]], Band::linear(tol()).unwrap(), Budgets { max_cell_depth: crate::clearance::DEFAULT_MAX_CELL_DEPTH, max_cell_pairs: 2048 }).verdict;
        let bits: Vec<String> = ["O", "Q1", "Q2", "W1", "W2"].iter().map(|c| corners.iter().find(|x| x.0 == *c).unwrap().1.map(|x| format!("{:016x}", x.to_bits())).join(",")).collect();
        println!("ROUND {SCALAR} nudge {nudge:e} r {r} {} {}", bits.join(" "), format!("{v:?}").split([' ', '{', '(']).next().unwrap());
    }
}
}
pub mod at_interval {
pub const SCALAR: &str = "Interval";
type Scalar=geom_core::Interval;
use crate::clearance::{Budgets, Embedding};
use crate::test_support_fixtures::{describe_as_intersections, line, plane_every_face};
use crate::FaceKey;
use geom_core::{Band, Point3, Real as _, Tol};
use std::collections::BTreeMap;
use super::builder::{Faces, P, topology};
type T = Scalar;
fn tol() -> Tol {
    Tol::witness()
}

fn pt(p: P) -> Point3<T> {
    Point3::new(T::from_f64(p[0]), T::from_f64(p[1]), T::from_f64(p[2]))
}

/// A polyhedron's topology with its faces by name.
type Built = super::builder::Built<T>;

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
    polyhedron_restated(corners, faces, pose, &|_| {})
}

/// [`polyhedron`], with `restate` run on the body once its faces are
/// planed and before its edges are described.
fn polyhedron_restated(
    corners: &[(&'static str, P)],
    faces: &Faces,
    pose: Pose,
    restate: &dyn Fn(&mut Built),
) -> Built {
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
    restate(&mut built);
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
fn wedge_sine() -> f64 {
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
    5.0 * band() / wedge_sine()
}

/// `S`'s slope, its width `a` laid flat, and the height of the wall
/// that closes the body above the narrow arm.
fn slope(a_width: f64) -> (f64, f64, f64) {
    let sine = wedge_sine();
    let t = sine / (1.0 - sine * sine).sqrt();
    let a = a_width * (1.0 - sine * sine).sqrt();
    (t, a, a * t + (1.0 - a))
}

const L_CORNERS: fn(f64) -> [(&'static str, P); 10] = |a_width| {
    let (t, a, h) = slope(a_width);
    [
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
    ]
};

const L_FACES: &Faces = &[
    ("S", &["P0", "P1", "S2", "S3", "S4", "S5"]),
    ("P", &["P0", "P3", "P2", "P1"]),
    ("T", &["S5", "S4", "T1", "T0"]),
    ("step", &["S4", "S3", "T1"]),
    ("end0", &["P0", "S5", "T0", "P3"]),
    ("end2", &["P1", "P2", "S2"]),
    ("back", &["P3", "T0", "T1", "S3", "S2", "P2"]),
];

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

use crate::clearance::Crossing;
use std::sync::atomic::{AtomicUsize, Ordering};

fn sub(a: P, b: P) -> P { [a[0] - b[0], a[1] - b[1], a[2] - b[2]] }
fn dot(a: P, b: P) -> f64 { a[0] * b[0] + a[1] * b[1] + a[2] * b[2] }
fn cross(a: P, b: P) -> P {
    [a[1] * b[2] - a[2] * b[1], a[2] * b[0] - a[0] * b[2], a[0] * b[1] - a[1] * b[0]]
}
fn along(a: P, b: P, t: f64) -> P { core::array::from_fn(|i| a[i] + (b[i] - a[i]) * t) }
fn norm(a: P) -> f64 { dot(a, a).sqrt() }

fn normal(poly: &[P]) -> P {
    // Fan about corner 0: exact enough for thin faces far from the origin.
    let mut n = [0.0; 3];
    for i in 1..poly.len() - 1 {
        let c = cross(sub(poly[i], poly[0]), sub(poly[i + 1], poly[0]));
        for k in 0..3 { n[k] += c[k]; }
    }
    let l = norm(n);
    n.map(|x| x / l)
}

fn pt_seg(p: P, a: P, b: P) -> f64 {
    let d = sub(b, a);
    let t = (dot(sub(p, a), d) / dot(d, d)).clamp(0.0, 1.0);
    norm(sub(p, along(a, b, t)))
}

fn pt_poly(p: P, poly: &[P]) -> f64 {
    let n = normal(poly);
    let h = dot(sub(p, poly[0]), n);
    let q: P = core::array::from_fn(|i| p[i] - n[i] * h);
    let drop = (0..3).max_by(|&i, &j| n[i].abs().total_cmp(&n[j].abs())).unwrap();
    let (i, j) = ((drop + 1) % 3, (drop + 2) % 3);
    let m = poly.len();
    let mut inside = false;
    for k in 0..m {
        let (a, b) = (poly[k], poly[(k + 1) % m]);
        if (a[j] > q[j]) != (b[j] > q[j]) && q[i] < a[i] + (q[j] - a[j]) / (b[j] - a[j]) * (b[i] - a[i]) {
            inside = !inside;
        }
    }
    let side = (0..m).map(|k| pt_seg(p, poly[k], poly[(k + 1) % m])).fold(f64::INFINITY, f64::min);
    if inside { h.abs().min(side) } else { side }
}

fn seg_seg(a: P, b: P, c: P, d: P) -> f64 {
    let (u, v, w) = (sub(b, a), sub(d, c), sub(a, c));
    let n = cross(u, v);
    let ends = pt_seg(a, c, d).min(pt_seg(b, c, d)).min(pt_seg(c, a, b)).min(pt_seg(d, a, b));
    let nn = dot(n, n);
    if nn > 1e-24 * dot(u, u) * dot(v, v) {
        let s = dot(cross(v, w), n) / nn;
        let t = dot(cross(u, w), n) / nn;
        if (0.0..=1.0).contains(&s) && (0.0..=1.0).contains(&t) {
            return ends.min((dot(w, n) / nn.sqrt()).abs());
        }
    }
    ends
}

fn seg_poly(a: P, b: P, poly: &[P]) -> f64 {
    let m = poly.len();
    let mut d = pt_poly(a, poly).min(pt_poly(b, poly));
    for k in 0..m { d = d.min(seg_seg(a, b, poly[k], poly[(k + 1) % m])); }
    let n = normal(poly);
    let (ha, hb) = (dot(sub(a, poly[0]), n), dot(sub(b, poly[0]), n));
    if ha * hb < 0.0 { d = d.min(pt_poly(along(a, b, ha / (ha - hb)), poly)); }
    d
}

pub(super) struct Case {
    corners: Vec<(&'static str, P)>,
    faces: Vec<(&'static str, &'static [&'static str])>,
}

/// The least distance of a part off what two faces share (or of two faces
/// that share nothing), with its names; and the least distance an edge that
/// meets the shared cells comes back to past where it first left the band.
struct Truth { part: (f64, String), rest: (f64, String) }

fn truth(c: &Case, k: f64) -> Truth {
    let pos: BTreeMap<&str, P> = c.corners.iter().copied().collect();
    let mut part = (f64::INFINITY, String::new());
    let mut rest = (f64::INFINITY, String::new());
    for &(fa, ca) in &c.faces {
        for &(fb, cb) in &c.faces {
            if fa == fb { continue; }
            let poly: Vec<P> = cb.iter().map(|v| pos[v]).collect();
            let shared: Vec<&str> = ca.iter().filter(|v| cb.contains(v)).copied().collect();
            let nb = cb.len();
            let edge_of_b = |x: &str, y: &str| {
                (0..nb).any(|i| (cb[i] == x && cb[(i + 1) % nb] == y) || (cb[i] == y && cb[(i + 1) % nb] == x))
            };
            for i in 0..ca.len() {
                let (x, y) = (ca[i], ca[(i + 1) % ca.len()]);
                if !shared.contains(&x) {
                    let d = pt_poly(pos[x], &poly);
                    if d < part.0 { part = (d, format!("{x} of {fa} to {fb}")); }
                }
                if edge_of_b(x, y) { continue; }
                let (sx, sy) = (shared.contains(&x), shared.contains(&y));
                if !sx && !sy {
                    let d = seg_poly(pos[x], pos[y], &poly);
                    if d < part.0 { part = (d, format!("{x}{y} of {fa} to {fb}")); }
                } else {
                    // Sampled: from each shared end out to the first leave,
                    // then the least past it.
                    let ts: Vec<f64> = {
                        let mut t: Vec<f64> = (0..=800).map(|i| f64::from(i) / 800.0).collect();
                        for i in 1..60 { let h = 0.6f64.powi(i); t.push(h); t.push(1.0 - h); }
                        t.sort_by(f64::total_cmp);
                        t
                    };
                    let ds: Vec<f64> = ts.iter().map(|&t| pt_poly(along(pos[x], pos[y], t), &poly)).collect();
                    let lo = if sx { ds.iter().position(|&d| d > k) } else { Some(0) };
                    let hi = if sy { ds.iter().rposition(|&d| d > k) } else { Some(ds.len() - 1) };
                    match (lo, hi) {
                        (Some(lo), Some(hi)) if lo <= hi => {
                            let d = ds[lo..=hi].iter().copied().fold(f64::INFINITY, f64::min);
                            if d < rest.0 && d < k { rest = (d, format!("{x}{y} of {fa} to {fb}")); }
                        }
                        _ => rest = (0.0, format!("{x}{y} of {fa} to {fb} never leaves")),
                    }
                }
            }
        }
    }
    Truth { part, rest }
}

fn leak(s: String) -> &'static str { Box::leak(s.into_boxed_str()) }

/// A right prism over a simple CCW polygon, `d` deep.
pub(super) fn prism(poly: &[(f64, f64)], d: f64) -> Case {
    let n = poly.len();
    let b: Vec<&'static str> = (0..n).map(|i| leak(format!("b{i}"))).collect();
    let t: Vec<&'static str> = (0..n).map(|i| leak(format!("t{i}"))).collect();
    let mut corners = Vec::new();
    for i in 0..n { corners.push((b[i], [poly[i].0, poly[i].1, 0.0])); }
    for i in 0..n { corners.push((t[i], [poly[i].0, poly[i].1, d])); }
    let mut faces: Vec<(&'static str, &'static [&'static str])> = Vec::new();
    faces.push(("bot", b.iter().rev().copied().collect::<Vec<_>>().leak()));
    for i in 0..n {
        let j = (i + 1) % n;
        faces.push((leak(format!("w{i}")), vec![b[i], b[j], t[j], t[i]].leak()));
    }
    faces.push(("top", t.clone().leak()));
    Case { corners, faces }
}

fn tetra(p: [P; 4]) -> Case {
    let v = ["a", "b", "c", "d"];
    let vol = dot(cross(sub(p[1], p[0]), sub(p[2], p[0])), sub(p[3], p[0]));
    let mut f: Vec<(&'static str, Vec<&'static str>)> = vec![
        ("abc", vec!["a", "c", "b"]), ("abd", vec!["a", "b", "d"]),
        ("bcd", vec!["b", "c", "d"]), ("cad", vec!["c", "a", "d"]),
    ];
    if vol < 0.0 { for (_, c) in &mut f { c.reverse(); } }
    Case {
        corners: (0..4).map(|i| (v[i], p[i])).collect(),
        faces: f.into_iter().map(|(n, c)| (n, &*c.leak())).collect(),
    }
}

pub(super) fn tongue(h: f64, y0: f64, w: f64, xt: f64) -> Case {
    let t = h / y0;
    Case {
        corners: vec![
            ("L0", [0.0, -1.0, -1.0]), ("L1", [4.0, -1.0, -1.0]), ("L2", [4.0, 1.0, -1.0]),
            ("L3", [0.0, 1.0, -1.0]), ("U0", [0.0, -1.0, 0.0]), ("U1", [4.0, -1.0, 0.0]),
            ("S0", [0.0, 0.0, 0.0]), ("S1", [1.0, 0.0, 0.0]),
            ("Ga", [1.0 + (xt - 1.0) * (1.0 + w), y0 * (1.0 + w), 0.0]),
            ("Tb", [xt, y0, h]), ("Fa", [4.0, y0 * (1.0 + w), 0.0]), ("Te", [4.0, y0, h]),
            ("K0", [0.0, 1.0, t]), ("K1", [4.0, 1.0, t]),
        ],
        faces: vec![
            ("bottom", &["L0", "L3", "L2", "L1"]), ("front", &["L0", "L1", "U1", "U0"]),
            ("back", &["L2", "L3", "K0", "K1"]), ("left", &["L0", "U0", "S0", "K0", "L3"]),
            ("right", &["L1", "L2", "K1", "Te", "Fa", "U1"]),
            ("A", &["U0", "U1", "Fa", "Ga", "S1", "S0"]), ("F", &["Ga", "Fa", "Te", "Tb"]),
            ("G", &["S1", "Ga", "Tb"]), ("B", &["S0", "S1", "Tb", "Te", "K1", "K0"]),
        ],
    }
}

fn posed(c: &Case, pose: Pose) -> Case {
    Case {
        corners: c.corners.iter().map(|&(n, p)| (n, (pose.map)(p))).collect(),
        faces: c.faces.clone(),
    }
}

static BAD: AtomicUsize = AtomicUsize::new(0);

/// One body: built, tier 3, the question, the oracle. Prints a line where
/// the verdict and the oracle disagree, or always under `REVIEW_ALL`.
fn ask(family: &str, what: &str, c: &Case, pose: Pose, tally: &mut BTreeMap<String, usize>) {
    let k = band();
    let tr = truth(&posed(c, pose), k);
    // The build panics where a Newell plane or an edge refuses: no body.
    let built = std::panic::catch_unwind(std::panic::AssertUnwindSafe(|| polyhedron(&c.corners, &c.faces, pose)));
    let mut count = |s: &str| *tally.entry(s.to_owned()).or_default() += 1;
    let truth_kind = if tr.part.0 < 0.99 * k { "IN" } else if tr.part.0 <= 1.01 * k { "EDGE" }
        else if tr.rest.0 < 0.99 * k { "REST" } else if tr.rest.0 < k { "EDGE" } else { "VALID" };
    let Ok(built) = built else { count(&format!("{truth_kind}: unbuilt")); return };
    let Ok(geometric) = crate::geometric(&built.body, tol()) else {
        count(&format!("{truth_kind}: tier3 refuses"));
        return;
    };
    let pairs = if truth_kind == "VALID" { 65_536 } else { 4096 };
    let all: Vec<FaceKey> = built.body.faces().map(|(k, _)| k).collect();
    let start = std::time::Instant::now();
    let r = crate::clearance::embedded(&geometric, all, Band::linear(tol()).unwrap(),
        Budgets { max_cell_depth: crate::clearance::DEFAULT_MAX_CELL_DEPTH, max_cell_pairs: pairs });
    let secs = start.elapsed().as_secs_f64();
    let kind = match &r.verdict {
        Embedding::Embedded => "Embedded".to_owned(),
        Embedding::Crosses(Crossing::Coincidence { .. }) => "Crosses(coincidence)".to_owned(),
        Embedding::Crosses(_) => "Crosses".to_owned(),
        Embedding::Refused(e) => format!("Refused({})", format!("{e:?}").split([' ', '{', '(']).next().unwrap()),
        #[allow(unreachable_patterns)]
        other => format!("{other:?}"),
    };
    count(&format!("{truth_kind}: {kind}"));
    let bad = match truth_kind {
        "IN" => kind == "Embedded",
        "REST" => kind == "Embedded",
        "VALID" => kind != "Embedded",
        _ => false,
    };
    if bad { BAD.fetch_add(1, Ordering::Relaxed); }
    if bad || std::env::var("REVIEW_ALL").is_ok() || secs > 10.0 {
        println!("{} {SCALAR} {family} {what} [{}]: truth {truth_kind} part {:.3e} ({}) rest {:.3e} ({}) -> {kind} {secs:.2}s {}",
            if bad { "DISAGREE" } else { "ok" }, pose.name, tr.part.0 / k, tr.part.1, tr.rest.0 / k, tr.rest.1,
            if bad { format!("{:?} splits {}", r.verdict, r.receipt.splits) } else { String::new() });
    }
}

struct Rng(u64);
impl Rng {
    fn f(&mut self) -> f64 {
        self.0 ^= self.0 << 13; self.0 ^= self.0 >> 7; self.0 ^= self.0 << 17;
        (self.0 >> 11) as f64 / (1u64 << 53) as f64
    }
    fn r(&mut self, a: f64, b: f64) -> f64 { a + (b - a) * self.f() }
}

fn report(name: &str, tally: &BTreeMap<String, usize>) {
    for (k, n) in tally { println!("TALLY {SCALAR} {name}: {k}: {n}"); }
}

const KS: [f64; 7] = [0.02, 0.5, 0.95, 1.05, 1.5, 5.0, 40.0];

/// Tetrahedra whose apex stands `k` bands off the base, at four scales.
pub fn probe_tetra() {
    let mut rng = Rng(0x9e37_79b9_7f4a_7c15);
    let mut tally = BTreeMap::new();
    for scale in [1e-3, 1e-2, 1.0, 100.0] {
        for &k in &KS {
            for n in 0..6 {
                let pose = POSES[n % 5];
                let mut q = || [scale * rng.r(-1.0, 1.0), scale * rng.r(-1.0, 1.0)];
                let (a, b, c, f) = (q(), q(), q(), q());
                let z = k * band();
                let area = (b[0] - a[0]) * (c[1] - a[1]) - (b[1] - a[1]) * (c[0] - a[0]);
                if area.abs() < 0.05 * scale * scale { continue; }
                let t = tetra([[a[0], a[1], 0.0], [b[0], b[1], 0.0], [c[0], c[1], 0.0], [f[0], f[1], z]]);
                ask("tetra", &format!("scale {scale} k {k} #{n}"), &t, pose, &mut tally);
            }
        }
    }
    report("tetra", &tally);
}

/// Wedge prisms and their complements (a V groove), narrow arms off a wide
/// face, at every opening whose far edge stands `k` bands off.
pub fn probe_prisms() {
    let mut tally = BTreeMap::new();
    for depth in [1e-3, 1.0, 30.0] {
        for reach in [1e-6, 1e-4, 1e-2, 1.0] {
            for &k in &KS {
                let h = k * band();
                for (i, pose) in poses().into_iter().enumerate().filter(|(i, _)| i % 2 == 0) {
                    let _ = i;
                    // A thin wedge.
                    ask("wedge", &format!("d {depth} r {reach} k {k}"), &prism(&[(0.0, 0.0), (reach, 0.0), (reach, h)], depth), pose, &mut tally);
                    // Its complement: a groove in a block.
                    let g = [(-2.0 * reach, -reach), (2.0 * reach, -reach), (2.0 * reach, reach), (0.5 * h, reach), (0.0, 0.0), (-0.5 * h, reach), (-2.0 * reach, reach)];
                    ask("groove", &format!("d {depth} r {reach} k {k}"), &prism(&g, depth), pose, &mut tally);
                    // A strip k bands wide standing at a right angle, and at an obtuse one, on a wide plate.
                    let s = [(0.0, 0.0), (reach, 0.0), (reach, h), (2.0 * reach, h), (2.0 * reach, 2.0 * reach), (0.0, 2.0 * reach)];
                    ask("step", &format!("d {depth} r {reach} k {k}"), &prism(&s, depth), pose, &mut tally);
                    let o = [(0.0, 0.0), (reach, 0.0), (reach + 0.8 * h, 0.6 * h), (2.0 * reach, 0.6 * h), (2.0 * reach, 2.0 * reach), (0.0, 2.0 * reach)];
                    ask("obtuse", &format!("d {depth} r {reach} k {k}"), &prism(&o, depth), pose, &mut tally);
                    // A slot: a wall passing k bands from a corner it does not meet.
                    let c = [(0.0, 0.0), (reach, 0.0), (reach, reach), (h, h), (h, 2.0 * reach), (0.0, 2.0 * reach)];
                    ask("near corner", &format!("d {depth} r {reach} k {k}"), &prism(&c, depth), pose, &mut tally);
                }
            }
        }
    }
    report("prisms", &tally);
}

/// The control tongue's family: what `OpensWithinBand` refused.
pub fn probe_tongues() {
    let mut tally = BTreeMap::new();
    for h in [0.5, 0.95, 1.05, 2.0, 5.0, 30.0] {
        for y0 in [1e-4, 1e-3, 1e-2, 0.2] {
            for w in [0.0, 0.2, 1.0] {
                for xt in [1.0, 1.001, 1.5] {
                    let p = POSES[(((h * 7.0) as usize) + ((w * 10.0) as usize)) % 5];
                    for pose in [POSES[0], p] {
                        ask("tongue", &format!("h {h} y0 {y0} w {w} xt {xt}"), &tongue(h * band(), y0, w, xt), pose, &mut tally);
                    }
                }
            }
        }
    }
    report("tongues", &tally);
}

/// The L, the notch and the taper of this module across the band.
pub fn probe_arms() {
    let mut tally = BTreeMap::new();
    for &k in &KS {
        for pose in poses() {
            let a = k * band() / wedge_sine();
            let case = |c: &[(&'static str, P)], f: &Faces| Case { corners: c.to_vec(), faces: f.to_vec() };
            ask("L", &format!("k {k}"), &case(&L_CORNERS(a), L_FACES), pose, &mut tally);
            ask("notch", &format!("k {k}"), &case(&NOTCH_CORNERS(a), NOTCH_FACES), pose, &mut tally);
        }
    }
    report("arms", &tally);
}

/// Pyramids over a random star-shaped base with one base corner pulled to
/// `k` bands of a wall or edge it does not meet, and prisms of the same.
pub fn probe_stars() {
    let mut rng = Rng(0xdead_beef_1234_5678);
    let mut tally = BTreeMap::new();
    for n in 0..160 {
        let m = 5 + n % 4;
        let scale = [1e-2, 1.0, 20.0][n % 3];
        let k = KS[n % 7];
        let mut poly: Vec<(f64, f64)> = (0..m).map(|i| {
            let a = core::f64::consts::TAU * (i as f64 + rng.r(-0.3, 0.3)) / m as f64;
            let r = scale * rng.r(0.4, 1.0);
            (r * a.cos(), r * a.sin())
        }).collect();
        // Corner 0 pulled across to k bands short of edge 2–3.
        let (a, b) = (poly[2], poly[3]);
        let t = rng.r(0.25, 0.75);
        let l = ((b.0 - a.0).powi(2) + (b.1 - a.1).powi(2)).sqrt();
        let nrm = (-(b.1 - a.1) / l, (b.0 - a.0) / l);
        poly[0] = (a.0 + (b.0 - a.0) * t + nrm.0 * k * band(), a.1 + (b.1 - a.1) * t + nrm.1 * k * band());
        let simple = (0..m).all(|i| (0..m).all(|j| {
            let d = (j + m - i) % m;
            if d < 2 || d == m - 1 { return true; }
            let p = |q: (f64, f64)| [q.0, q.1, 0.0];
            let (a, b, c, d) = (p(poly[i]), p(poly[(i + 1) % m]), p(poly[j]), p(poly[(j + 1) % m]));
            let s = |x: P, y: P, z: P| cross(sub(y, x), sub(z, x))[2];
            !(s(a, b, c) * s(a, b, d) < 0.0 && s(c, d, a) * s(c, d, b) < 0.0)
        }));
        if !simple { continue; }
        let pose = POSES[n % 5];
        ask("star prism", &format!("#{n} k {k} scale {scale}"), &prism(&poly, scale * rng.r(0.01, 1.0)), pose, &mut tally);
    }
    report("stars", &tally);
}

/// Whether the crate's asks are switched off (`REVIEW_MUT`), read for the label.
/// A rim of one face laid within a few roundings of another's plane, the two
/// sharing a vertex alone: every corner as posed is printed exactly, with the
/// pair's verdict, for an exact reader outside.
pub fn probe_rounding() {
    let mut rng = Rng(0x1357_9bdf_2468_ace1);
    for n in 0..240 {
        let t = [0.0, 1.1, 2.3][n % 3];
        let r = [1.0, 0.01, 30.0][(n / 3) % 3];
        let nudge = [0.0, 1e-16, -1e-16, 1e-15, -1e-15, 1e-13, -1e-13, 1e-11, -1e-11, 3e-9, -3e-9][n % 11] * r;
        let a = rng.r(75.0, 105.0).to_radians();
        let turn = |p: P| -> P {
            let (s, c) = f64::sin_cos(t);
            let q = [p[0] * c - p[1] * s, p[0] * s + p[1] * c, p[2]];
            let (s, c) = f64::sin_cos(0.37 * t);
            [q[0], q[1] * c - q[2] * s, q[1] * s + q[2] * c]
        };
        let fl = |d: f64, l: f64| -> P { [r * l * d.to_radians().cos(), r * l * d.to_radians().sin(), 0.0] };
        let wa = |g: f64, l: f64| -> P { [0.0, r * l * g.sin(), r * l * g.cos()] };
        let _ = a;
        let corners: Vec<(&'static str, P)> = vec![
            ("O", [0.0; 3]), ("Q1", fl(35.0, 4.0)), ("Q2", [nudge, 3.0 * r, 0.0]),
            ("Z", [0.9 * r, 2.7 * r, 0.9 * r]), ("W1", wa(a - 0.55, 4.0)), ("W2", wa(a + 0.52, 4.0)), ("Pk", [r, 6.0 * r, 0.3 * r]),
        ];
        let corners: Vec<(&'static str, P)> = corners.into_iter().map(|(n, p)| (n, turn(p))).collect();
        let faces: Vec<(&'static str, &'static [&'static str])> = vec![
            ("B", &["O", "Q1", "Q2"]), ("X1", &["O", "Q2", "Z"]), ("X2", &["O", "Z", "W1"]), ("A", &["O", "W1", "W2"]),
            ("Y", &["O", "W2", "Q1"]), ("PB", &["Pk", "Q2", "Q1"]), ("PX1", &["Pk", "Z", "Q2"]), ("PX2", &["Pk", "W1", "Z"]),
            ("PA", &["Pk", "W2", "W1"]), ("PY", &["Pk", "Q1", "W2"]),
        ];
        let Ok(built) = std::panic::catch_unwind(std::panic::AssertUnwindSafe(|| polyhedron(&corners, &faces, POSES[0]))) else { println!("ROUND unbuilt"); continue };
        let Ok(g) = crate::geometric(&built.body, tol()) else { println!("ROUND tier3"); continue };
        let v = crate::clearance::embedded(&g, vec![built.faces["A"], built.faces["B"]], Band::linear(tol()).unwrap(), Budgets { max_cell_depth: crate::clearance::DEFAULT_MAX_CELL_DEPTH, max_cell_pairs: 2048 }).verdict;
        let bits: Vec<String> = ["O", "Q1", "Q2", "W1", "W2"].iter().map(|c| corners.iter().find(|x| x.0 == *c).unwrap().1.map(|x| format!("{:016x}", x.to_bits())).join(",")).collect();
        println!("ROUND {SCALAR} nudge {nudge:e} r {r} {} {}", bits.join(" "), format!("{v:?}").split([' ', '{', '(']).next().unwrap());
    }
}
}
pub mod neck {

use std::collections::BTreeMap;

use geom::{Curve3, Surface};
use geom_brep::{EdgeCurveSpec, EdgeDescriptionSpec, SurfacePair};
use geom_core::{Point3, Tol, Vec3};

use crate::EdgeKey;
use crate::construction::FaceSurface;
pub use super::builder::Built;
use super::builder::{Faces, P, topology};

fn tol() -> Tol {
    Tol::witness()
}

fn pt<T: geom_core::Decide>(p: P) -> Point3<T> {
    Point3::new(T::from_f64(p[0]), T::from_f64(p[1]), T::from_f64(p[2]))
}

/// **The neck prism at `d`**, its faces by name: `X` the top cap, `Xb`
/// the bottom one, `Y` the wall over `PA`, `Z` the cylinder over the
/// arc, `W` over `BC`, `V` over `CP`.
pub fn neck<T: geom_core::Decide + crate::props::AtRestPolicy>(d: f64) -> Built<T> {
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
    let (
        Built {
            mut body,
            faces: names,
            vertices,
        },
        _,
    ) = topology::<T>(&corners, faces, &spec);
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
}
pub mod necks {
    use geom_core::{Band, Tol};
    use crate::clearance::*;
    fn run<T: geom_core::Decide + geom_core::Certifies + geom_core::CertifiedBounds + crate::props::AtRestPolicy + geom_brep::ScalarLanes>(s: &str) {
        let band = Band::linear(Tol::witness()).unwrap();
        for m in [0.0, 0.05, 0.5, 0.95, 1.05, 2.0, 100.0] {
            let built = super::neck::neck::<T>(m * band.escalate());
            let Ok(g) = crate::geometric(&built.body, Tol::witness()) else { println!("NECK {s} m {m}: tier3 refuses"); continue };
            let all = built.body.faces().map(|(k, _)| k).collect();
            let t = std::time::Instant::now();
            let r = embedded(&g, all, band, Budgets { max_cell_depth: DEFAULT_MAX_CELL_DEPTH, max_cell_pairs: 16_384 });
            println!("NECK {s} m {m}: {:?} splits {} {:.2}s", r.verdict, r.receipt.splits, t.elapsed().as_secs_f64());
        }
    }
    pub fn probe_neck() { run::<f64>("f64"); run::<geom_core::Interval>("Interval"); }
}
