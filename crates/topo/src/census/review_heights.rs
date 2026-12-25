//! Review probes of the census's undecided heights: random poses of two
//! solids whose cells stand in the gap, against a distance oracle, at `f64`
//! and over a box. Never merged.

#![allow(clippy::all, clippy::unwrap_used, clippy::expect_used, clippy::panic)]

use super::*;
use crate::test_support_fixtures::{
    FaceGeometry, describe_as_intersections, identity_map, prism_ops, prism_z,
};
use geom_core::k_stats::Recorded;
use geom_core::{Interval, ParamSymbol, Sym, SymBudget};

const EPS: f64 = 1e-9;
fn band() -> Band {
    Band::new(EPS, 10.0 * EPS).unwrap()
}
fn session<R>(read: impl FnOnce() -> R) -> R {
    let budget = SymBudget { max_terms: 4096, max_degree: 128 };
    geom_core::sym::with_session(budget, read).0
}

struct Rng(u64);
impl Rng {
    fn next(&mut self) -> u64 {
        self.0 = self.0.wrapping_add(0x9E37_79B9_7F4A_7C15);
        let mut z = self.0;
        z = (z ^ (z >> 30)).wrapping_mul(0xBF58_476D_1CE4_E5B9);
        z = (z ^ (z >> 27)).wrapping_mul(0x94D0_49BB_1331_11EB);
        z ^ (z >> 31)
    }
    fn unit(&mut self) -> f64 {
        (self.next() >> 11) as f64 / (1u64 << 53) as f64
    }
    fn of(&mut self, lo: f64, hi: f64) -> f64 {
        lo + (hi - lo) * self.unit()
    }
    fn pick(&mut self, n: usize) -> usize {
        (self.next() % n as u64) as usize
    }
    /// A height in ε, mostly in the gap, on either side.
    fn height(&mut self) -> f64 {
        let up = match self.pick(6) {
            0 => self.of(0.0, 1.0),
            1 => self.of(10.0, 40.0),
            _ => self.of(1.0, 10.0),
        };
        if self.pick(3) == 0 { -up } else { up }
    }
}

/// The lower solid: outline (counterclockwise, its reflex corner first
/// where it has one), z from 0 to 1.
fn outlines(k: usize) -> Vec<(f64, f64)> {
    match k {
        0 => vec![(0.0, 0.0), (1.0, 0.0), (1.0, 1.0), (0.0, 1.0)],
        1 => vec![(0.0, 0.0), (1.0, 0.0), (0.0, 1.0)],
        _ => vec![(0.5, 0.5), (0.5, 1.0), (0.0, 1.0), (0.0, 0.0), (1.0, 0.0), (1.0, 0.5)],
    }
}

/// The upper solid: base corners in the plane, and its affine map.
#[derive(Clone, Debug)]
struct Pose {
    under: usize,
    base: Vec<(f64, f64)>,
    /// Corner heights fixed at corners 0 and 1, in ε; corner 0's is the
    /// parameter's.
    h: [f64; 2],
    /// Slope off the line of corners 0 and 1.
    steep: f64,
    lean: (f64, f64),
}

fn draw(r: &mut Rng) -> Pose {
    let under = r.pick(3);
    let n = 3 + r.pick(2);
    // Corner 0 and 1 somewhere about the top; the rest to their left.
    let a = (r.of(-0.6, 1.6), r.of(-0.6, 1.6));
    let turn = r.of(0.0, core::f64::consts::TAU);
    let turn = if r.pick(3) == 0 { (r.pick(4) as f64) * core::f64::consts::FRAC_PI_2 } else { turn };
    let len = r.of(0.2, 2.0);
    let (d, l) = ((turn.cos(), turn.sin()), (-turn.sin(), turn.cos()));
    let at = |u: f64, v: f64| (a.0 + d.0 * u + l.0 * v, a.1 + d.1 * u + l.1 * v);
    let w = r.of(0.1, 1.0);
    let mut base = vec![a, at(len, 0.0)];
    if n == 3 {
        base.push(at(len * r.unit(), w));
    } else {
        base.push(at(len, w));
        base.push(at(0.0, w));
    }
    let steep = match r.pick(3) {
        0 => 0.0,
        1 => r.of(-6.0, 6.0) * EPS,
        _ => r.of(0.1, 1.0),
    };
    let lean = (r.of(-0.3, 0.3), r.of(-0.3, 0.3));
    // A corner standing low alone: the line of corners 0 and 1 is steep.
    let mut h = [r.height(), r.height()];
    if r.pick(4) == 0 {
        h[1] = r.of(0.1, 0.6) / EPS;
    }
    Pose { under, base, h, steep, lean }
}

fn corners<T: Real>(p: &Pose, h0: T) -> impl Fn(f64, f64, f64) -> Point3<T> + '_ {
    let (a, b) = (p.base[0], p.base[1]);
    let (dx, dy) = (b.0 - a.0, b.1 - a.1);
    let len2 = dx * dx + dy * dy;
    move |x, y, z| {
        let f = T::from_f64;
        let (u, v) = (
            ((x - a.0) * dx + (y - a.1) * dy) / len2,
            ((y - a.1) * dx - (x - a.0) * dy) / len2.sqrt(),
        );
        let up = h0 * f(EPS) * f(1.0 - u) + f(p.h[1] * EPS * u + p.steep * v) + f(z);
        Point3::new(f(x + p.lean.0 * z), f(y + p.lean.1 * z), f(1.0) + up)
    }
}

fn body<T: crate::props::AtRestPolicy>(p: &Pose, h0: T) -> Body<T> {
    let tol = Tol::witness();
    let mut body = Body::<T>::new();
    let faces = FaceGeometry::Certified;
    let _ = prism_ops(&mut body, &outlines(p.under), (0.0, 1.0), identity_map, faces, tol);
    let _ = prism_ops(&mut body, &p.base, (0.0, 1.0), corners(p, h0), faces, tol);
    describe_as_intersections(&mut body, tol);
    body
}

fn census<T: crate::props::AtRestPolicy + Bounds>(b: &Body<T>, lane: Option<T::RegionLane>) -> (Vec<ValidationError>, Recorded) {
    let (e, log) = k_stats::detached(|| {
        census_and_certify(b, &Default::default(), band(), Tol::witness(), lane)
    });
    (e, log.recorded().clone())
}

type P = [f64; 3];
fn sub(a: P, b: P) -> P { [a[0] - b[0], a[1] - b[1], a[2] - b[2]] }
fn add(a: P, b: P, s: f64) -> P { [a[0] + s * b[0], a[1] + s * b[1], a[2] + s * b[2]] }
fn dot(a: P, b: P) -> f64 { a[0] * b[0] + a[1] * b[1] + a[2] * b[2] }
fn cross(a: P, b: P) -> P {
    [a[1] * b[2] - a[2] * b[1], a[2] * b[0] - a[0] * b[2], a[0] * b[1] - a[1] * b[0]]
}
fn norm(a: P) -> f64 { dot(a, a).sqrt() }
fn seg_seg(p: P, q: P, a: P, b: P) -> f64 {
    let (d, e, r) = (sub(q, p), sub(b, a), sub(p, a));
    let (dd, ee, de, dr, er) = (dot(d, d), dot(e, e), dot(d, e), dot(d, r), dot(e, r));
    let den = dd * ee - de * de;
    let mut s = if den > 1e-14 * dd * ee { ((de * er - dr * ee) / den).clamp(0.0, 1.0) } else { 0.0 };
    let t = ((de * s + er) / ee).clamp(0.0, 1.0);
    s = ((de * t - dr) / dd).clamp(0.0, 1.0);
    let mut best = norm(sub(add(p, d, s), add(a, e, t)));
    for (x, u, v) in [(p, a, b), (q, a, b), (a, p, q), (b, p, q)] {
        let w = sub(v, u);
        let t = (dot(sub(x, u), w) / dot(w, w)).clamp(0.0, 1.0);
        best = best.min(norm(sub(x, add(u, w, t))));
    }
    best
}
fn seg_tri(p: P, q: P, t: [P; 3]) -> f64 {
    let n = cross(sub(t[1], t[0]), sub(t[2], t[0]));
    let nn = norm(n);
    let n = [n[0] / nn, n[1] / nn, n[2] / nn];
    let inside = |x: P| (0..3).all(|i| dot(cross(sub(t[(i + 1) % 3], t[i]), sub(x, t[i])), n) >= 0.0);
    let (hp, hq) = (dot(sub(p, t[0]), n), dot(sub(q, t[0]), n));
    let mut best = f64::INFINITY;
    if hp * hq < 0.0 && inside(add(p, sub(q, p), hp / (hp - hq))) {
        return 0.0;
    }
    for (x, h) in [(p, hp), (q, hq)] {
        if inside(x) { best = best.min(h.abs()); }
    }
    for i in 0..3 { best = best.min(seg_seg(p, q, t[i], t[(i + 1) % 3])); }
    best
}
struct Hull { segs: Vec<(P, P)>, tris: Vec<[P; 3]> }
fn hull(base: &[(f64, f64)], map: impl Fn(f64, f64, f64) -> P) -> Hull {
    let n = base.len();
    let at = |i: usize, z: f64| map(base[i % n].0, base[i % n].1, z);
    let mut h = Hull { segs: vec![], tris: vec![] };
    for i in 0..n {
        h.segs.extend([(at(i, 0.0), at(i + 1, 0.0)), (at(i, 1.0), at(i + 1, 1.0)), (at(i, 0.0), at(i, 1.0))]);
        h.tris.push([at(i, 0.0), at(i + 1, 0.0), at(i + 1, 1.0)]);
        h.tris.push([at(i, 0.0), at(i + 1, 1.0), at(i, 1.0)]);
        if i > 0 && i + 1 < n {
            h.tris.push([at(0, 0.0), at(i, 0.0), at(i + 1, 0.0)]);
            h.tris.push([at(0, 1.0), at(i, 1.0), at(i + 1, 1.0)]);
        }
    }
    h
}
/// The distance of the two boundaries, in ε.
fn distance(p: &Pose, h0: f64) -> f64 {
    let a = hull(&outlines(p.under), |x, y, z| [x, y, z]);
    let c = corners::<f64>(p, h0);
    let b = hull(&p.base, |x, y, z| { let q = c(x, y, z); [q.x, q.y, q.z] });
    let one = |s: &Hull, t: &Hull| {
        s.segs.iter().flat_map(|&(u, v)| t.tris.iter().map(move |&t| seg_tri(u, v, t))).fold(f64::INFINITY, f64::min)
    };
    one(&a, &b).min(one(&b, &a)) / EPS
}

fn names(e: &[ValidationError]) -> Vec<String> {
    e.iter()
        .map(|e| match e {
            ValidationError::CensusEscalated { cause } => format!("E{:?}{}", cause.predicate, cause.terminal_sliver),
            other => format!("{other:?}"),
        })
        .collect()
}
fn hash(e: &[ValidationError]) -> u64 {
    format!("{e:?}").bytes().fold(0xcbf2_9ce4_8422_2325, |h, b| (h ^ u64::from(b)).wrapping_mul(0x100_0000_01b3))
}

fn over(p: &Pose, lo: f64, hi: f64) -> (Vec<ValidationError>, Recorded) {
    session(|| {
        let h = Sym::<Interval>::param_over(ParamSymbol::new(1), Interval::from_bounds(lo, hi), lo, hi);
        census(&body(p, h), region().then(crate::RegionLane::certified))
    })
}

/// Whether the face pairs are read too (`RL=1`).
fn region() -> bool {
    std::env::var("RL").is_ok_and(|v| v == "1")
}

/// Whether draws that stand far apart are passed by (`RNEAR=1`).
fn near() -> bool {
    std::env::var("RNEAR").is_ok_and(|v| v == "1")
}

/// One line a seed, to be compared between two heads; `BAD` where a silent
/// census holds a touch.
#[test]
fn draws() {
    let var = |k: &str, d: u64| std::env::var(k).ok().and_then(|v| v.parse().ok()).unwrap_or(d);
    let (from, n, boxed) = (var("RS", 0), var("RN", 2000), var("RB", 1) == 1);
    std::panic::set_hook(Box::new(|_| {}));
    let lines: Vec<Vec<String>> = std::thread::scope(|s| {
        let jobs: Vec<_> = (0..4u64)
            .map(|t| {
                std::thread::Builder::new().stack_size(64 << 20).spawn_scoped(s, move || {
                    (from..from + n).filter(|i| i % 4 == t).map(|i| line(i, boxed)).collect::<Vec<_>>()
                }).unwrap()
            })
            .collect();
        jobs.into_iter().map(|j| j.join().unwrap()).collect()
    });
    let mut all: Vec<String> = lines.into_iter().flatten().collect();
    all.sort();
    std::fs::write(std::env::var("ROUT").unwrap(), all.join("\n")).unwrap();
}

fn line(i: u64, boxed: bool) -> String {
    let mut r = Rng(i.wrapping_mul(0x1234_5678_9ABC_DEF1));
    let p = draw(&mut r);
    let half = [0.2, 1.0, 4.0, 15.0][r.pick(4)];
    let (lo, hi) = (p.h[0] - half * r.unit(), p.h[0] + half * r.unit());
    if near() && distance(&p, p.h[0]).min(distance(&p, lo)).min(distance(&p, hi)) > 200.0 {
        return format!("{i:08} far");
    }
    let run = std::panic::catch_unwind(std::panic::AssertUnwindSafe(|| {
        let (e, log) = census(&body(&p, p.h[0]), region().then(crate::RegionLane::certified));
        let d = distance(&p, p.h[0]);
        let bad = e.is_empty() && d <= 1.0 - 1e-6;
        let gap = e.is_empty() && d > 1.0 - 1e-6 && d < 10.0 - 1e-6;
        let mut s = format!("{i:08} f64 e={:x} n={} esc={} d={d:.4}{}{}", hash(&e), e.len(), log.escalations.len(),
            if bad { " BAD" } else { "" }, if gap { " INGAP" } else { "" });
        if boxed {
            let (be, bl) = over(&p, lo, hi);
            let sure = be.is_empty() && bl.escalations.is_empty();
            let dmin = (0..=40).map(|k| distance(&p, lo + (hi - lo) * k as f64 / 40.0)).fold(f64::INFINITY, f64::min);
            let first = bl.escalations.first().map(|e| (e.source.predicate, e.source.terminal_sliver));
            s += &format!(" | box e={:x} n={} esc={} first={first:?} dmin={dmin:.4}{}{}{}", hash(&be), be.len(), bl.escalations.len(),
                if sure { " CERT" } else { "" },
                if sure && dmin <= 1.0 - 1e-6 { " BADBOX" } else { "" },
                if sure && !(e.is_empty() && log.escalations.is_empty()) { " LANES" } else { "" });
            if sure {
                // A certified box: no member's own census says anything.
                for k in 0..=8 {
                    let h = lo + (hi - lo) * k as f64 / 8.0;
                    let lane = region().then(crate::RegionLane::certified);
                    let (me, ml) = census(&body(&p, h), lane);
                    if !(me.is_empty() && ml.escalations.is_empty()) {
                        s += &format!(" MEMBER[{h}]={:?}", names(&me));
                        break;
                    }
                }
            }
            if first.is_some_and(|f| !f.1) {
                // Called open: do the members sampled all refuse for good?
                let last = (0..=20).all(|k| {
                    let h = lo + (hi - lo) * k as f64 / 20.0;
                    over(&p, h, h).1.escalations.first().is_some_and(|e| e.source.terminal_sliver)
                });
                if last {
                    // Bisected as a drive does, to depth 6.
                    let (mut boxes, mut read, mut floor) = (vec![(lo, hi, 0)], 0, 0);
                    while let Some((a, b, depth)) = boxes.pop() {
                        read += 1;
                        let (_, l) = over(&p, a, b);
                        if l.escalations.first().is_some_and(|e| e.source.terminal_sliver) {
                            continue;
                        }
                        if depth == 6 {
                            floor += 1;
                            continue;
                        }
                        let m = 0.5 * (a + b);
                        boxes.extend([(a, m, depth + 1), (m, b, depth + 1)]);
                    }
                    s += &format!(" FALSEOPEN read={read} floor={floor} {p:?} box=({lo},{hi})");
                }
            }
            if first.is_some_and(|f| f.1) {
                // Refused for good: no smaller box may certify.
                for k in 0..4 {
                    let w = (hi - lo) / 4.0;
                    let (a, b) = (lo + w * k as f64, lo + w * (k + 1) as f64);
                    let (qe, ql) = over(&p, a, b);
                    if qe.is_empty() && ql.escalations.is_empty() {
                        s += &format!(" FALSEFINAL[{k}] {p:?} box=({lo},{hi}) all={:?}", names(&be));
                        break;
                    }
                }
            }
        }
        s
    }));
    run.unwrap_or_else(|_| format!("{i:08} unbuilt"))
}

/// The edge from `x.0` to `x.1` along `y = 0.5` against the cube's top.
fn pair(x: (f64, f64), h: [(f64, f64); 2]) -> (CandidateRead, usize, Vec<(String, bool)>) {
    let b = h.map(|(lo, hi)| Interval::from_bounds(lo * EPS, hi * EPS));
    let prism = prism_z::<Interval>(&[(0.0, 0.0), (1.0, 0.0), (1.0, 1.0), (0.0, 1.0)], 0.0, 1.0, Tol::witness());
    let geo = snapshot(&prism.body);
    let top = geo.faces.iter().find(|f| f.key == prism.top_face).unwrap();
    let f = Interval::from_f64;
    let e = segment((
        Point3::new(f(x.0), f(0.5), f(1.0) + b[0]),
        Point3::new(f(x.1), f(0.5), f(1.0) + b[1]),
    ));
    let declared = Declared::index(&geo, &Default::default());
    let mut errors = Vec::new();
    let (read, log) = k_stats::detached(|| pair_edge_face(&prism.body, &geo, &declared, band(), &e, top, &mut errors));
    let left = log.recorded().escalations.iter().map(|e| (format!("{:?}", e.source.margin), e.source.terminal_sliver)).collect();
    (read, errors.len(), left)
}

/// **A pair refused as final of which a smaller box is clear**: an edge
/// beside the top, one end in the gap over its plane at every member, the
/// other from under it to on it. The lever under opposite signs is in the
/// gap over the whole box, and no member at the box's far end has those signs.
#[test]
fn a_final_refusal_has_no_clear_part() {
    let gap = (5.5, 5.5);
    let mut wrong = Vec::new();
    for (what, whole, part) in [
        ("under", (-4.0, -0.5), (-0.9, -0.5)),
        ("across", (-4.0, 0.5), (-0.9, 0.5)),
    ] {
        for first in [true, false] {
            let at = |h| if first { [gap, h] } else { [h, gap] };
            let (w, p) = (pair((2.0, 3.0), at(whole)), pair((2.0, 3.0), at(part)));
            println!("{what} {first}: whole {w:?}, part {p:?}");
            if w.2.first().is_some_and(|l| l.1) && p.0 == CandidateRead::Clear && p.2.is_empty() {
                wrong.push(what);
            }
        }
    }
    assert!(wrong.is_empty(), "final over the box, clear on a part: {wrong:?}");
}

/// An end in the gap for good and the other anywhere under: undecided at
/// every member, and the box is said to be open.
#[test]
fn a_pierce_under_a_gap_end_is_undecided_at_every_member() {
    let gap = (5.0, 5.0);
    println!("whole {:?}", pair((0.2, 0.8), [gap, (-60.0, 5.0)]));
    for k in 0..66 {
        let h = -60.0 + f64::from(k);
        let got = pair((0.2, 0.8), [gap, (h, h)]);
        assert_eq!(got.0, CandidateRead::Unread, "{h}: {got:?}");
    }
}

/// **A body with an edge in the gap's length**: a cube with a chamfer `c` ε
/// long, and a block over it. What the kernel says of it at `f64`, and
/// whether the census reads the short chord.
#[test]
fn a_short_boundary_edge() {
    std::panic::set_hook(Box::new(|i| println!("  panics: {}", i.to_string().chars().take(300).collect::<String>())));
    for c in [0.5, 2.0, 5.0, 9.0, 20.0] {
        for described in [false, true] {
            let got = std::panic::catch_unwind(|| {
                let tol = Tol::witness();
                let mut b = Body::<f64>::new();
                let k = c * EPS / 2f64.sqrt();
                let outline = [(0.0, 0.0), (1.0, 0.0), (1.0, 1.0 - k), (1.0 - k, 1.0), (0.0, 1.0)];
                let _ = prism_ops(&mut b, &outline, (0.0, 1.0), identity_map, FaceGeometry::Certified, tol);
                let _ = prism_ops(&mut b, &[(-0.5, 0.3), (0.5, 0.3), (0.5, 0.6), (-0.5, 0.6)], (1.0, 2.0), identity_map, FaceGeometry::Certified, tol);
                if described {
                    describe_as_intersections(&mut b, tol);
                }
                let (e, log) = census(&b, Some(crate::RegionLane::certified()));
                let chord = log.escalations.iter().filter(|e| e.source.predicate == Some(CensusRead::CrossChord.erased())).count();
                let valid = crate::validate_pseudomanifold(&b, &Default::default(), tol);
                let short = valid.err().map(|v| v.iter().map(|e| format!("{e:?}").chars().take(160).collect::<String>()).collect::<Vec<_>>());
                (e.len(), chord, short.map(|s| (s.len(), s.into_iter().take(3).collect::<Vec<_>>())))
            });
            println!("chamfer {c} eps, described {described}: {got:?}");
        }
    }
}

/// **A corner on record is not a clear pair where its height is in the
/// gap**: a vertex over the inside of the cube's top, its contact with the
/// top recorded. Red where a recorded corner reads clear.
#[test]
fn a_recorded_corner_in_the_gap_is_still_undecided() {
    let prism = prism_z::<f64>(&[(0.0, 0.0), (1.0, 0.0), (1.0, 1.0), (0.0, 1.0)], 0.0, 1.0, Tol::witness());
    let geo = snapshot(&prism.body);
    let top = geo.faces.iter().find(|f| f.key == prism.top_face).unwrap();
    let mut declared = Declared::index(&geo, &Default::default());
    let v = VertexKey::default();
    declared.vf.insert((v, top.key));
    let at = Point3::new(0.5, 0.5, 1.0 + 5.0 * EPS);
    let mut errors = Vec::new();
    let (read, log) = k_stats::detached(|| {
        pair_vertex_face(&prism.body, &geo, &declared, band(), (v, at), top, &mut errors)
    });
    assert!(errors.is_empty(), "the premise, on record: {errors:?}");
    assert_eq!(read, CandidateRead::Unread);
    assert_eq!(log.recorded().escalations.len(), 1);
}

/// One edge from `a` to `b` in plan against the unit cube's top, its ends'
/// heights in ε: the answer, and whether its first escalation is final.
fn at_top<'a>(
    prism: &'a Body<Interval>,
    geo: &'a Geo<Interval>,
    top: FaceKey,
) -> impl Fn([(f64, f64); 2], [(f64, f64); 2]) -> (CandidateRead, Option<bool>) + 'a {
    let declared = Declared::index(geo, &Default::default());
    let f = Interval::from_f64;
    move |ends, h| {
        let face = geo.faces.iter().find(|x| x.key == top).unwrap();
        let at = |i: usize| {
            let up = Interval::from_bounds(h[i].0 * EPS, h[i].1 * EPS);
            Point3::new(f(ends[i].0), f(ends[i].1), f(1.0) + up)
        };
        let e = segment((at(0), at(1)));
        let (read, log) = k_stats::detached(|| {
            pair_edge_face(prism, geo, &declared, band(), &e, face, &mut Vec::new())
        });
        (read, log.recorded().escalations.first().map(|e| e.source.terminal_sliver))
    }
}

/// **The rule of a pair's refusal, against its members**: final only where
/// no member is decided, and open where some is. Each member is a point of
/// the two heights' ranges, the band's edges among them. Counts the pairs
/// that are final with a decided member, and those open with none.
#[test]
fn a_pair_is_final_just_where_no_member_is_decided() {
    let n = std::env::var("RN").ok().and_then(|v| v.parse().ok()).unwrap_or(4000u64);
    let prism = prism_z::<Interval>(&outlines(0), 0.0, 1.0, Tol::witness());
    let geo = snapshot(&prism.body);
    let read = at_top(&prism.body, &geo, prism.top_face);
    let (mut undecided, mut fin, mut wrong_final) = (0, 0, 0);
    let mut open = [0; 3];
    let mut shown = [0; 4];
    for i in 0..n {
        let mut r = Rng(i.wrapping_mul(0xA076_1D64_78BD_642F));
        let ends = [0, 1].map(|_| (r.of(-0.5, 1.5), r.of(-0.5, 1.5)));
        let h = [0, 1].map(|_| {
            let a = r.height();
            let b = match r.pick(4) { 0 => a, 1 => a + r.of(-3.0, 3.0), _ => r.height() * r.of(1.0, 3.0) };
            (a.min(b), a.max(b))
        });
        let (came, last) = read(ends, h);
        if came != CandidateRead::Unread { continue; }
        undecided += 1;
        let places = h.map(|(lo, hi)| {
            let mut at = vec![lo, hi];
            at.extend([-10.001, -0.999, 0.0, 0.999, 10.001].into_iter().filter(|x| (lo..=hi).contains(x)));
            at.extend((0..6).map(|_| r.of(lo, hi)));
            at
        });
        let decided = places[0].iter().find_map(|&a| {
            places[1].iter().find(|&&b| read(ends, [(a, a), (b, b)]).0 != CandidateRead::Unread).map(|&b| (a, b))
        });
        let held = |(lo, hi): (f64, f64)| (lo > 1.0 && hi < 10.0) || (lo > -10.0 && hi < -1.0);
        let kind = match (last, decided) {
            (Some(true), Some(_)) => { fin += 1; wrong_final += 1; 0 }
            (Some(true), None) => { fin += 1; continue; }
            (_, Some(_)) => { open[0] += 1; continue; }
            (_, None) if h.iter().any(|&h| held(h)) => { open[1] += 1; 1 }
            (_, None) => { open[2] += 1; 2 }
        };
        shown[kind] += 1;
        if shown[kind] <= 4 {
            println!("{} {i}: ends {ends:?} heights {h:?} decided at {decided:?}",
                ["FINAL, YET DECIDED", "OPEN, one end held, no member decided", "OPEN, no end held, no member decided"][kind]);
        }
    }
    println!("{undecided} undecided: {fin} final, {wrong_final} of them with a decided member; open with one {}, open with none {} (an end held) and {} (none held)", open[0], open[1], open[2]);
    assert_eq!(wrong_final, 0);
}

/// What one draw's box pushes, in order (`RS` its seed).
#[test]
fn pushed() {
    let i: u64 = std::env::var("RS").ok().and_then(|v| v.parse().ok()).unwrap_or(35);
    let mut r = Rng(i.wrapping_mul(0x1234_5678_9ABC_DEF1));
    let p = draw(&mut r);
    let half = [0.2, 1.0, 4.0, 15.0][r.pick(4)];
    let (lo, hi) = (p.h[0] - half * r.unit(), p.h[0] + half * r.unit());
    for e in over(&p, lo, hi).0 { println!("{e:?}"); }
}
