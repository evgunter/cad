//! Reviewer probes: plane bodies across the band's edge against a
//! closed-form oracle written here (nothing of the engine's is read by it).
use super::*;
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
#[test]
fn probe_tetra() {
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
#[test]
fn probe_prisms() {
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
#[test]
fn probe_tongues() {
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
#[test]
fn probe_arms() {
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
#[test]
fn probe_stars() {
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
