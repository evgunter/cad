//! Probes of a head's end beside the search by halving that it replaced.
#![allow(warnings, clippy::all, clippy::pedantic)]
use geom::Curve3;
use geom_core::{Band, Interval, Point3, Tol, Vec3, spline::KnotVector};

use super::rows::{cube_top, on_body};
use super::{Feet, HeadStop, Read, RunStop, Way, Window, Within, head_level, head_to, piece_within, read_to_face, within_band_from};
use crate::injective::near_run::PartAt;

pub(crate) fn band() -> Band { Band::linear(Tol::witness()).unwrap() }

pub(crate) struct Both {
    pub new: Within, pub np: u64, pub ns: f64, pub nrest: Option<Read>, pub noff: [f64; 2],
    pub old: f64, pub oend: &'static str, pub op: u64, pub os: f64, pub orest: Option<Read>, pub ooff: [f64; 2],
}

/// The parent's search: halved from the whole edge.
fn halved(feet: &mut Feet<'_>, way: Way, w: &super::super::FaceRead<'_>, b: &crate::injective::near_run::Keyed<Interval>, r: &mut super::super::Regions<'_>) -> (f64, &'static str, u64) {
    let (mut stack, mut reached, mut cuts, mut n) = (vec![way], way.from, 0, 0);
    while let Some(p) = stack.pop() {
        n += 1;
        if piece_within(feet, p, w, b, r) { reached = p.to; continue; }
        let Some([a, c]) = p.halves() else { return (reached, "floor", n) };
        if cuts >= super::RUN_CUTS { return (reached, "cuts", n); }
        cuts += 1;
        stack.push(c); stack.push(a);
    }
    (way.to, "whole", n)
}

pub(crate) fn both<T: geom_core::Certifies + geom_core::CertifiedBounds + geom_brep::ScalarLanes>(
    body: &crate::Body<T>, face: crate::FaceKey, edges: &[(Curve3<Interval>, (f64, f64), bool)], old_first: bool,
) -> Vec<Both> {
    let band = band();
    edges.iter().map(|(c, span, from_end)| {
        on_body(body, face, None, band, |w, b, r| {
            let way = Way::along(*span, *from_end);
            let rest = |x: f64, r: &mut super::super::Regions<'_>| {
                let (lo, hi) = (x.min(way.to), x.max(way.to));
                let at = |x: f64| Interval::from_bounds(x, x);
                (lo < hi && std::env::var_os("HBG_NOREST").is_none()).then(|| read_to_face(&PartAt::Edge(c, (at(lo), at(hi))), w, b, r, band, super::STALL_CUTS))
            };
            // Warm the region memo before either is timed.
            let _ = Feet::on(c, w.surface, head_level(band)).off_face((w, b), r, way.from);
            let mut go_old = |r: &mut super::super::Regions<'_>| {
                let t = std::time::Instant::now();
                let mut feet = Feet::on(c, w.surface, head_level(band));
                let o = halved(&mut feet, way, w, b, r);
                (o, t.elapsed().as_secs_f64())
            };
            let mut o = None;
            if old_first { o = Some(go_old(r)); }
            let t = std::time::Instant::now();
            let (new, np) = crate::clearance::head_pieces_of(|| within_band_from(c, *span, *from_end, w, b, r, band));
            let ns = t.elapsed().as_secs_f64();
            let ((old, oend, op), os) = o.unwrap_or_else(|| go_old(r));
            let mut feet = Feet::on(c, w.surface, head_level(band));
            let noff = feet.off_face((w, b), r, new.reached);
            let mut feet = Feet::on(c, w.surface, head_level(band));
            let ooff = feet.off_face((w, b), r, old);
            let nrest = rest(new.reached, r);
            let orest = rest(old, r);
            if std::env::var_os("HBG_SAY").is_some() { println!("ONE new {:?} {np}p {ns:.2e}s at {:.4?} | {oend} {op}p {os:.2e}s at {:.4?}", new.stop, noff.map(|x| x / band.zero()), ooff.map(|x| x / band.zero())); }
            Both { new, np, ns, nrest, noff, old, oend, op, os, orest, ooff }
        })
    }).collect()
}

pub(crate) fn plain(c: &Curve3<Interval>, t: f64) -> Point3<f64> {
    c.eval(Interval::from_bounds(t, t)).map(super::place_mid)
}

/// Judges each read; `off` is the distance to the face where a closed form has it.
pub(crate) fn judge(tag: &str, names: &[String], edges: &[(Curve3<Interval>, (f64, f64), bool)], got: &[Both], off: Option<&dyn Fn(Point3<f64>) -> f64>) -> usize {
    let (level, eps) = (head_level(band()), band().zero());
    let least = level - 0.125 * eps;
    let mut bad = 0;
    let (mut n, mut o, mut ns, mut os) = (0, 0, 0.0, 0.0);
    let mut dear: Vec<(f64, String)> = Vec::new();
    let mut stops = std::collections::BTreeMap::new();
    let mut lost = 0;
    for ((name, (c, span, from_end)), g) in names.iter().zip(edges).zip(got) {
        let way = Way::along(*span, *from_end);
        let mut why = String::new();
        let (mut at, mut high) = (g.noff[1], 0.0_f64);
        if let Some(off) = off {
            at = off(plain(c, g.new.reached));
            for i in 0..=2000 { high = high.max(off(plain(c, way.from + (g.new.reached - way.from) * f64::from(i) / 2000.0))); }
            if high > level * 1.00001 + 2e-15 { why += "PAST-LEVEL "; }
        }
        if g.new.stop == Some(HeadStop::Leave) && at < least * 0.99999 - 2e-15 { why += "LEAVE-SHORT "; }
        let clear = |r: &Option<Read>| matches!(r, None | Some(Read::Clear));
        if clear(&g.orest) && !clear(&g.nrest) { why += "REST-LOST "; }
        if !clear(&g.orest) && clear(&g.nrest) { lost += 1; }
        if (g.new.reached - way.from).abs() < (g.old - way.from).abs() * (1.0 - 1e-9) && !matches!(g.new.stop, Some(HeadStop::Leave) | None) { why += "SHORTER-NO-LEAVE "; }
        let line = format!("{name}: new {:e} {:?} at {:.4}ε (kernel {:.3?}) high {:.4}ε {}p {:.2e}s rest {:?} | old {:e} {} at {:.4?}ε {}p {:.2e}s rest {:?}",
            g.new.reached, g.new.stop, at / eps, g.noff.map(|x| x / eps), high / eps, g.np, g.ns, g.nrest, g.old, g.oend, g.ooff.map(|x| x / eps), g.op, g.os, g.orest);
        if !why.is_empty() { bad += 1; if bad <= 25 { println!("BAD {tag} {why}{line}"); } }
        n += g.np; o += g.op; ns += g.ns; os += g.os;
        *stops.entry(format!("{:?}/{}", g.new.stop, g.oend)).or_insert(0) += 1;
        dear.push((g.ns / g.os, line));
    }
    dear.sort_by(|a, b| b.0.total_cmp(&a.0));
    let over = dear.iter().filter(|d| d.0 > 1.2).count();
    println!("SUM {tag}: {} heads, {bad} bad, gained-rest {lost}; pieces {n} vs {o}; secs {ns:.3} vs {os:.3}; dearer by a fifth: {over}; stops {stops:?}", got.len());
    for (r, l) in dear.iter().take(3) { println!("DEAR {tag} x{r:.1} {l}"); }
    let mut by: Vec<_> = got.iter().zip(names).filter(|(g, _)| g.np > g.op).collect();
    by.sort_by_key(|(g, _)| core::cmp::Reverse(g.np - g.op));
    println!("MORE-PIECES {tag}: {}", by.len());
    for (g, n) in by.iter().take(3) { println!("MORE {tag} {}p vs {}p {:.2e}s vs {:.2e}s {n} {:?}", g.np, g.op, g.ns, g.os, g.new.stop); }
    bad
}

pub(crate) fn net(degree: usize, knots: &[f64], pts: &[Point3<f64>], w: Vec<f64>) -> Curve3<Interval> {
    let ends = |t: f64| std::iter::repeat_n(t, degree + 1);
    let k = ends(0.0).chain(knots.iter().copied()).chain(ends(1.0)).collect();
    let n = geom::NurbsCurve3::new(KnotVector::clamped(k, degree).unwrap(), pts.to_vec(), w).unwrap();
    Curve3::Nurbs(std::sync::Arc::new(n)).fixture_at(geom_core::lift::Certified)
}

/// A random edge from `p`, leaving along `d` at the sine `s` of the unit normal `n`.
pub(crate) fn random_edge(rng: &mut test_utils::fuzz::Rng, p: Point3<f64>, flat: Vec3<f64>, n: Vec3<f64>, s: f64, len: f64) -> (String, (Curve3<Interval>, (f64, f64), bool)) {
    let t = flat * (1.0 - s * s).sqrt() + n * s;
    let side = n.cross(flat);
    let q = p + t * len;
    let from_end = rng.below(2) == 1;
    let kind = rng.below(5);
    let (what, mut pts, mut w, deg) = match kind {
        0 => ("line", vec![p, q], vec![1.0; 2], 1),
        1 => { let m = rng.range(0.02, 0.98); ("uneven", vec![p, p + t * (m * len), q], vec![1.0; 3], 2) }
        2 => { let (a, b, c) = (rng.range(0.02, 0.98), rng.range(-0.3, 0.3), rng.range(-0.3, 1.0));
               ("cubic", vec![p, p + t * (a * len), p + t * (0.6 * len) + (side * b + n * (c * 0.2)) * len, q + n * (0.3 * c.abs() * len)], vec![1.0; 4], 3) }
        3 => { let m = rng.range(0.05, 0.95); let w = rng.log_uniform(0.05, 20.0); ("rational", vec![p, p + t * (m * len), q], vec![1.0, w, 1.0], 2) }
        _ => {
            let r = rng.log_uniform(len.max(1e-6), 1e3 * len.max(1e-6));
            let up = n * (1.0 - s * s).sqrt() - flat * s;
            // Bends up, away from the face.
            let ax = t.cross(up);
            let c = p + up * r;
            let (cc, a, t0, t1) = (c, ax, 0.0, (len / r).min(3.0));
            let circ = Curve3::circle(cc, if from_end { -a } else { a }, geom_core::Size::fixture(r), -up).fixture_at(geom_core::lift::Certified);
            let span = if from_end { (-t1, 0.0) } else { (t0, t1) };
            return (format!("arc r {r:.2e} s {s:.2e} len {len:.2e} end {from_end}"), (circ, span, from_end));
        }
    };
    if from_end { pts.reverse(); w.reverse(); }
    (format!("{what} s {s:.2e} len {len:.2e} end {from_end} w {:?}", w), (net(deg, &[], &pts, w), (0.0, 1.0), from_end))
}

fn square(p: Point3<f64>, (a, b): (f64, f64)) -> f64 {
    let o = |x: f64| (x - b).max(a - x).max(0.0);
    o(p.x).hypot(o(p.y))
}
pub(crate) fn off_top(p: Point3<f64>) -> f64 { square(p, (0.0, 1.0)).hypot(p.z - 1.0) }
/// The top of the holed block of width two: `[0,2]²` less the open hole.
fn off_holed(p: Point3<f64>) -> f64 {
    let i = |x: f64| (x - 0.5).min(1.5 - x);
    let hole = i(p.x).min(i(p.y)).max(0.0);
    square(p, (0.0, 2.0)).max(hole).hypot(p.z - 2.0)
}

fn count() -> usize { std::env::var("HBG_N").ok().and_then(|v| v.parse().ok()).unwrap_or(150) }

fn sweep<T>(tag: &str, body: &crate::Body<T>, face: crate::FaceKey, z: f64, holed: bool) -> usize
where T: geom_core::Certifies + geom_core::CertifiedBounds + geom_brep::ScalarLanes {
    let mut rng = test_utils::fuzz::start(tag);
    let eps = band().zero();
    let (mut names, mut edges) = (vec![], vec![]);
    for _ in 0..count() {
        // The side x = X, y from A to B, inward +x where `inw`.
        let (x, inw) = if holed { (0.5, -1.0) } else { (1.0, -1.0) };
        let (y0, y1) = if holed { (0.5, 1.5) } else { (0.0, 1.0) };
        let y = match rng.below(3) { 0 => y0, _ => rng.range(y0, y1) };
        let inset = match rng.below(3) { 0 => 0.0, _ => rng.log_uniform(eps, 1e-1) };
        let p = Point3::new(x + inw * inset, y, z);
        let (sa, ca) = (match rng.below(3) { 0 => rng.log_uniform(1e-6, 0.1), _ => rng.range(-3.2, 3.2) }).sin_cos();
        let s = match rng.below(8) { 0 => 0.0, _ => rng.log_uniform(1e-6, 1.0) };
        let len = rng.log_uniform(1e-7, 0.4);
        let (n, e) = random_edge(&mut rng, p, Vec3::new(ca, sa, 0.0), Vec3::unit_z(), s, len);
        names.push(format!("[inset {inset:.2e} y {y:.3} az {:.2e}] {n}", sa.atan2(ca))); edges.push(e);
    }
    let got = both(body, face, &edges, rng.below(2) == 0);
    let f: &dyn Fn(Point3<f64>) -> f64 = if holed { &off_holed } else { &off_top };
    judge(tag, &names, &edges, &got, Some(f))
}

#[test]
fn second_cube_f64() { let (b, f) = cube_top(Tol::witness()); assert_eq!(sweep("cube64", &b, f, 1.0, false), 0); }
#[test]
fn second_cube_interval() {
    let (_, f) = cube_top(Tol::witness());
    let mut b = crate::test_support_fixtures::geometric_cube::<Interval>(Tol::witness()).body;
    crate::test_support_fixtures::describe_as_intersections(&mut b, Tol::witness());
    assert_eq!(sweep("cubeiv", &b, f, 1.0, false), 0);
}
fn holed() -> (crate::Body<f64>, crate::FaceKey) {
    let mut b = crate::test_support_fixtures::holed_block::<f64>(2.0, &[1.0], Tol::witness());
    crate::test_support_fixtures::describe_as_intersections(&mut b, Tol::witness());
    let f = b.faces().map(|(k, _)| k).find(|&k| match b.face(k).unwrap().surface().unwrap() {
        geom::Surface::Plane { frame } => frame.axis_unit().get().z.abs() > 0.5 && (frame.origin().z - 2.0).abs() < 1e-12,
        _ => false,
    }).unwrap();
    (b, f)
}
#[test]
fn second_holed() { let (b, f) = holed(); assert_eq!(sweep("holed", &b, f, 2.0, true), 0); }

/// Courses `(x, y, height)` in ε off x = 1 where `near`, run as a polyline.
fn poly(pts: &[(f64, f64)], paces: &[f64], from_end: bool) -> (Curve3<Interval>, (f64, f64), bool) {
    let mut t = 0.0;
    let mut ts = vec![];
    for (i, w) in pts.windows(2).enumerate() { t += paces.get(i).copied().unwrap_or(1.0) * (w[1].0 - w[0].0).hypot(w[1].1 - w[0].1); ts.push(t); }
    let mut k: Vec<f64> = ts[..ts.len() - 1].iter().map(|x| x / t).collect();
    let mut net_: Vec<_> = pts.iter().map(|&(x, z)| Point3::new(x, 0.5, 1.0 + z)).collect();
    if from_end { k = k.iter().rev().map(|x| 1.0 - x).collect(); net_.reverse(); }
    let n = net_.len();
    (net(1, &k, &net_, vec![1.0; n]), (0.0, 1.0), from_end)
}

#[test]
fn second_courses() {
    let e = band().zero();
    let (b, f) = cube_top(Tol::witness());
    let mut names = vec![]; let mut edges = vec![];
    let mut add = |n: &str, pts: Vec<(f64, f64)>| for end in [false, true] { names.push(format!("{n} end {end}")); edges.push(poly(&pts, &[], end)); };
    // Comes up near the side, passes over the trim high, comes down off the face to the level, goes on.
    for (h, inn, peak, out) in [(3.0, 8.0, 40.0, 40.0), (5.0, 6.0, 30.0, 60.0), (0.0, 10.0, 200.0, 200.0), (0.0, 10.7, 13.0, 9.0)] {
        for far in [1e-3, 1e-1, 0.2] {
            add(&format!("hump over the trim h{h} in{inn} peak{peak} out{out} far{far}"), vec![(0.7, 0.0), (1.0 - 2.0 * inn * e, h * e), (1.0 - inn * e, h * e), (1.0, peak * e), (1.0 + out * e, 0.0), (1.0 + far, 0.0)]);
            add(&format!("hump beyond the trim h{h} far{far}"), vec![(0.7, 0.0), (1.0 - inn * e, h * e), (1.0, peak * e), (1.0 + 0.5 * far, 1e-3), (1.0 + far, 1e-2)]);
        }
    }
    // Rises to just under the level, dips into the band, leaves.
    for peak in [10.8, 10.88, 10.9, 10.95, 10.99, 11.01] { for dip in [0.0, 5.0, 10.2] {
        add(&format!("peak {peak} dip {dip}"), vec![(0.2, 0.0), (0.3, peak * e), (0.4, dip * e), (0.6, 1e-2)]);
        add(&format!("wide peak {peak} dip {dip}"), vec![(0.2, 0.0), (0.21, peak * e), (0.4, peak * e), (0.45, dip * e), (0.6, 1e-2)]);
        add(&format!("plateau {peak}"), vec![(0.2, 0.0), (0.21, peak * e), (0.6, peak * e)]);
    } }
    // Returns by less than an eps.
    for (up, down) in [(11.3, 10.6), (11.05, 10.95), (12.0, 11.2), (11.2, 10.3), (11.05, 9.9), (10.98, 9.99)] {
        add(&format!("returns {up} {down}"), vec![(0.2, 0.0), (0.3, up * e), (0.31, down * e), (0.5, 1e-2)]);
    }
    // Needles between doubling steps.
    for at in [1e-6, 3e-5, 1e-3, 3e-2] { for wide in [30.0, 300.0, 3000.0] {
        add(&format!("needle at {at:e} wide {wide}"), vec![(0.2, 0.0), (0.2 + at, 0.0), (0.2 + at + 0.5 * wide * e, 60.0 * e), (0.2 + at + wide * e, 0.0), (0.6, 0.0), (0.7, 1e-2)]);
    } }
    // All head; shorter than the band; within the window at its end.
    add("flat", vec![(0.2, 0.0), (0.4, 0.0), (0.8, 0.0)]);
    for l in [1e-3, 0.5, 5.0, 10.0, 10.9, 11.5, 30.0] { add(&format!("short up {l}"), vec![(0.5, 0.0), (0.5, l * e)]); add(&format!("short off {l}"), vec![(1.0, 0.0), (1.0 + l * e, 0.0)]); }
    for slow in [1e-1, 1e-3] {
        for l in [10.9, 11.5, 100.0] { add(&format!("askew off the side {slow} {l}"), vec![(1.0 - 1e3 * e, 0.0), (1.0 + l * e, slow * l * e)]); }
    }
    let got = both(&b, f, &edges, false);
    for (n, g) in names.iter().zip(&got) { if n.contains("peak") || n.contains("returns") || n.contains("short") || n.contains("flat") {
        println!("ALL {n}: new {:?} at {:.4?} {}p rest {:?} | old at {:.4?} {} {}p rest {:?}", g.new.stop, g.noff.map(|x| x / e), g.np, g.nrest, g.ooff.map(|x| x / e), g.oend, g.op, g.orest); } }
    assert_eq!(judge("courses", &names, &edges, &got, Some(&off_top)), 0);
}

/// A closed edge: a circle tangent to the top, or crossing it, from a point on the face, whole turn.
#[test]
fn second_closed() {
    let e = band().zero();
    let (b, f) = cube_top(Tol::witness());
    let (mut names, mut edges) = (vec![], vec![]);
    for r in [2.0 * e, 5.4 * e, 5.6 * e, 1e-7, 1e-3, 0.3] { for x in [0.5, 1.0 - 5.0 * e, 1.0] { for end in [false, true] {
        // stands on the face at its lowest
        let c = Curve3::circle(Point3::new(x, 0.5, 1.0 + r), Vec3::unit_y(), geom_core::Size::fixture(r), -Vec3::unit_z()).fixture_at(geom_core::lift::Certified);
        names.push(format!("upright r {r:e} x {x} end {end}")); edges.push((c, (0.0, core::f64::consts::TAU), end));
        // lies on the face
        let c = Curve3::circle(Point3::new(x - r, 0.5, 1.0), Vec3::unit_z(), geom_core::Size::fixture(r), Vec3::unit_x()).fixture_at(geom_core::lift::Certified);
        names.push(format!("lying r {r:e} x {x} end {end}")); edges.push((c, (0.0, core::f64::consts::TAU), end));
    } } }
    let got = both(&b, f, &edges, false);
    assert_eq!(judge("closed", &names, &edges, &got, Some(&off_top)), 0);
}

/// Forced goals: what each costs, and whether each ends in the window.
#[test]
fn second_forced() {
    let e = band().zero();
    let (b, f) = cube_top(Tol::witness());
    let mut wrong = 0;
    for (what, c, span) in [
        ("line", net(1, &[], &[Point3::new(0.5, 0.5, 1.0), Point3::new(0.9, 0.5, 1.004)], vec![1.0; 2]), (0.0, 1.0)),
        ("uneven", net(2, &[], &[Point3::new(0.5, 0.5, 1.0), Point3::new(0.51, 0.5, 1.0001), Point3::new(0.9, 0.5, 1.004)], vec![1.0; 3]), (0.0, 1.0)),
        ("off", net(1, &[], &[Point3::new(1.0 - 1e-5, 0.5, 1.0), Point3::new(1.3, 0.5, 1.0 + 3e-5)], vec![1.0; 2]), (0.0, 1.0)),
    ] {
        on_body(&b, f, None, band(), |w, k, r| {
            for g in [None, Some(f64::NAN), Some(f64::INFINITY), Some(-1.0), Some(0.0), Some(1.0), Some(f64::from_bits(1)), Some(1e-300), Some(1e-12), Some(1e-9), Some(1e-7), Some(1e-6), Some(2e-6), Some(1.4e-6), Some(1e-5), Some(3e-5), Some(1e-3), Some(0.5), Some(1.0 - 1e-16)] {
                let mut feet = Feet::on(&c, w.surface, head_level(band()));
                let t = std::time::Instant::now();
                let (h, n) = crate::clearance::head_pieces_of(|| head_to(g, &mut feet, Way::along(span, false), (w, k), r, band()));
                let off = off_top(plain(&c, h.reached)) / e;
                let ok = (10.8749..=11.0001).contains(&off) && h.stop == Some(HeadStop::Leave);
                wrong += usize::from(!ok);
                println!("FORCED {what} {g:?}: at {off:.4} {:?} {n}p {:.1e}s {}", h.stop, t.elapsed().as_secs_f64(), if ok { "" } else { "BAD" });
            }
        });
    }
    assert_eq!(wrong, 0);
}

/// Read through a motion: the edge in the posed frame.
#[test]
fn second_posed() {
    let e = band().zero();
    let (b, f) = cube_top(Tol::witness());
    let mut bad = 0;
    for (what, by) in [("still", Vec3::new(0.0, 0.0, 0.0)), ("shift y 2", Vec3::new(0.0, 2.0, 0.0)), ("lift 20 eps", Vec3::new(0.0, 0.0, 20.0 * e))] {
        let m = geom_core::test_support::rigid(&geom_core::Affine3 { linear: geom_core::Mat3::identity(), translation: by }, Tol::witness());
        for (edge, p, d) in [("up from the middle", [0.5, 0.5, 1.0], [0.0, 0.0, 0.1]), ("from a corner, shallow", [0.0, 0.0, 1.0], [0.3, 0.3, 1e-4]), ("from a corner, up", [0.0, 0.0, 1.0], [0.01, 0.01, 0.2]), ("off a side", [1.0, 0.5, 1.0], [0.2, 0.0, 0.0])] {
            let p = Point3::new(p[0], p[1], p[2]) + by;
            let c = net(1, &[], &[p, p + Vec3::new(d[0], d[1], d[2])], vec![1.0; 2]);
            on_body(&b, f, Some(&m), band(), |w, k, r| {
                let (h, n) = crate::clearance::head_pieces_of(|| within_band_from(&c, (0.0, 1.0), false, w, k, r, band()));
                let off = off_top(plain(&c, h.reached) - by) / e;
                let mut feet = Feet::on(&c, w.surface, head_level(band()));
                let (o, end, on) = halved(&mut feet, Way::along((0.0, 1.0), false), w, k, r);
                let oo = off_top(plain(&c, o) - by) / e;
                let ok = h.stop != Some(HeadStop::Leave) || off > 10.87;
                bad += usize::from(!ok);
                println!("POSED {what}, {edge}: at {off:.4} {:?} {n}p | halved at {oo:.4} {end} {on}p {}", h.stop, if ok { "" } else { "BAD" });
            });
        }
    }
    assert_eq!(bad, 0);
}

/// Spline faces: heads from a side, a corner and the middle, over a roof's crease, a tube's seam, a twisted sheet and a holed one.
#[test]
fn second_splines() {
    use crate::spline_region::rows::{holed_sheet, rect, ruled, sheet, square_tube, twisted};
    let mut rng = test_utils::fuzz::start("splines2");
    let e = band().zero();
    // Two sheets 25 ε, and 14 ε, apart.
    let folded = |g: f64| ruled(&[(0.0, 0.0), (1.0, 0.0), (1.0, g * e), (0.0, g * e)]);
    let faces: Vec<(&str, geom::NurbsSurface<f64>, Vec<(f64, f64)>, Vec<Vec<(f64, f64)>>)> = vec![
        ("roof", ruled(&[(0.0, 0.0), (1.0, 0.0), (2.0, 1.0)]), vec![(0.25, 0.25), (0.75, 0.25), (0.75, 0.5), (0.75, 0.75), (0.25, 0.75), (0.25, 0.5)], vec![]),
        ("tube", square_tube(), vec![(0.9, 0.2), (1.0, 0.2), (1.1, 0.2), (1.1, 0.8), (1.0, 0.8), (0.9, 0.8)], vec![]),
        ("twisted", twisted(0.6), rect((0.1, 0.9), (0.1, 0.9)).to_vec(), vec![]),
        ("twisted holed", twisted(0.6), rect((0.1, 0.9), (0.1, 0.9)).to_vec(), vec![rect((0.5, 0.7), (0.4, 0.6)).to_vec()]),
        ("folded 25", folded(25.0), rect((0.05, 0.3), (0.1, 0.9)).to_vec(), vec![]),
        ("folded 5e3", folded(5e3), rect((0.05, 0.3), (0.1, 0.9)).to_vec(), vec![]),
    ];
    let mut bad = 0;
    let only = std::env::var("HBG_FACE").unwrap_or_default();
    for (what, chart, outer, rings) in faces {
        if !only.is_empty() && only != what { continue; }
        let rings: Vec<&[(f64, f64)]> = rings.iter().map(Vec::as_slice).collect();
        let Ok((body, face)) = std::panic::catch_unwind(core::panic::AssertUnwindSafe(|| holed_sheet(&chart, &outer, &rings))) else { println!("NO FACE {what}"); continue };
        let (mut names, mut edges) = (vec![], vec![]);
        for _ in 0..count() / 5 {
            let mix = |a: (f64, f64), b: (f64, f64), t: f64| (a.0 + (b.0 - a.0) * t, a.1 + (b.1 - a.1) * t);
            let poly: &[(f64, f64)] = if rings.is_empty() || rng.below(2) == 0 { &outer } else { rings[0] };
            let i = rng.below(poly.len());
            let mut uv = mix(poly[i], poly[(i + 1) % poly.len()], if rng.below(3) == 0 { 0.0 } else { rng.unit() });
            if rng.below(4) == 0 { let (a, b) = (outer[0], outer[outer.len() / 2]); uv = (rng.range(a.0.min(b.0), a.0.max(b.0)), rng.range(a.1.min(b.1), a.1.max(b.1))); }
            if uv.0 > 1.0 { uv.0 -= 1.0; }
            let j = chart.ders(uv.0, uv.1);
            let n = j.du.cross(j.dv).normalize();
            let az = rng.range(-3.2, 3.2);
            let flat = (j.du.normalize() * az.cos() + n.cross(j.du.normalize()) * az.sin()).normalize();
            let n = if rng.below(2) == 0 { n } else { -n };
            let s = rng.log_uniform(1e-5, 1.0);
            let len = rng.log_uniform(1e-6, 0.2);
            let (nm, ed) = random_edge(&mut rng, chart.eval(uv.0, uv.1), flat, n, s, len);
            names.push(format!("uv {uv:?} az {az:.2} {nm}")); edges.push(ed);
        }
        let got = both(&body, face, &edges, false);
        bad += judge(what, &names, &edges, &got, None);
    }
    assert_eq!(bad, 0);
}

/// An edge at no speed where it starts (its first control point doubled): from the top's corner,
/// in over the face, out over the far side; and a smooth arc-like one.
#[test]
fn second_no_speed() {
    let (b, f) = cube_top(Tol::witness());
    let (mut names, mut edges) = (vec![], vec![]);
    let v = Point3::new(0.0, 0.0, 1.0);
    for elev in [0.1_f64, 0.3, 0.7, 1.2] { for az in [0.05_f64, 0.3, 0.78] { for len in [0.5, 1.6] { for deg in [2, 3] { for slow in [0.0, 1e-300, 1e-12, 1e-6] { for end in [false, true] {
        let d = Vec3::new(az.cos(), az.sin(), elev.tan()) * len;
        let mut pts = vec![v, v + d * slow];
        if deg == 3 { pts.push(v + d * 0.5); }
        pts.push(v + d);
        if end { pts.reverse(); }
        names.push(format!("elev {elev} az {az} len {len} deg {deg} slow {slow:e} end {end}"));
        edges.push((net(deg, &[], &pts, vec![1.0; deg + 1]), (0.0, 1.0), end));
    } } } } } }
    let got = both(&b, f, &edges, false);
    assert_eq!(judge("nospeed", &names, &edges, &got, Some(&off_top)), 0);
}

/// A whole finished body: an oblique pyramid, its slanted edges re-carried on the
/// quadratic whose first control point is doubled (the same segment, at no speed at one end).
#[test]
fn second_pyramid() {
    use geom_brep::{CurveSelector, EdgeCurveSpec, EdgeDescriptionSpec, SurfacePair};
    let tol = Tol::witness();
    let mut lost_all = 0;
    for apex in [[1.5, 0.5, 1.0], [1.5, 0.5, 0.3], [2.0, 1.4, 0.5], [0.9, 0.9, 0.2]] { for slow_at in [None, Some(false), Some(true)] {
        let fin = crate::test_support_meeting::posed_pyramid_at::<f64>(&[[0.0, 0.0, 0.0], [1.0, 0.0, 0.0], [0.0, 1.0, 0.0]], apex, &crate::test_support_meeting::Pose::rest(), tol);
        let plain_body: &crate::Body<f64> = &fin;
        let mut body = plain_body.clone();
        if let Some(at_end) = slow_at {
            let all: Vec<_> = body.edges().map(|(k, e)| (k, [e.he_plus, e.he_minus])).collect();
            for (k, he) in all {
                let c = body.proven_edge(k).certified().unwrap();
                let (carrier, (t0, t1)) = (c.carrier().clone(), c.params());
                let (p, q) = (carrier.eval(t0), carrier.eval(t1));
                let [a, b] = he.map(|h| { let f = body.face_of_half_edge(h).unwrap(); body.get_face(f).unwrap().surface });
                let n = geom::NurbsCurve3::new(KnotVector::clamped(vec![0.0, 0.0, 0.0, 1.0, 1.0, 1.0], 2).unwrap(), vec![p, if at_end { q } else { p }, q], vec![1.0; 3]).unwrap();
                let spec = EdgeCurveSpec {
                    description: EdgeDescriptionSpec::Intersection { pair: SurfacePair::new(a, b), selector: CurveSelector::Witness(carrier.mid_point(t0, t1)) },
                    carrier: Curve3::Nurbs(std::sync::Arc::new(n)), param_start: 0.0, param_end: 1.0,
                };
                if let Err(e) = body.set_edge_curve(k, spec, tol) { println!("PYR edge refused {e:?}"); }
            }
            println!("PYR gate {slow_at:?}: {}", match crate::finish::finish(crate::finish::Built::of(body.clone()), tol) { Ok(_) => "a finished body".to_string(), Err(e) => format!("{e:?}").chars().take(300).collect() });
        }
        let lines = crate::clearance::rest_census(&body, band(), super::STALL_CUTS);
        let mut lost = 0;
        for l in &lines {
            let ok = matches!(l.rest, Some(Read::Clear));
            if !ok { lost += 1; println!("PYR apex {apex:?} {slow_at:?} not clear: heads {:?} rest {:?}", l.heads, l.rest); }
        }
        println!("PYR apex {apex:?} slow {slow_at:?}: {} rests, {lost} not clear", lines.len());
        lost_all += lost;
    } }
    assert_eq!(lost_all, 0);
}

/// The hump of an ordinary size: an edge along the face to ten ε short of its side, over it
/// by a twentieth, and down to the plane beyond.
#[test]
fn second_big_hump() {
    let e = band().zero();
    let (b, f) = cube_top(Tol::witness());
    let (mut names, mut edges) = (vec![], vec![]);
    for inn in [0.0, 5.0, 10.0, 12.0, 100.0] { for h in [1e-3, 0.05] { for start in [0.45, 0.5, 0.55, 0.6] { for out in [0.05, 0.1, 0.15] { for end in [false, true] {
        names.push(format!("in {inn} h {h} from {start} out {out} end {end}"));
        edges.push(poly(&[(start, 0.0), (1.0 - inn * e, 0.0), (1.0, h), (1.0 + out, 0.0), (1.6, 0.0)], &[], end));
    } } } } }
    let got = both(&b, f, &edges, false);
    assert_eq!(judge("bighump", &names, &edges, &got, Some(&off_top)), 0);
}
