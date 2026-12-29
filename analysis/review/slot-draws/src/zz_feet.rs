//! Review draws for PR 12165: blends on one face, against whatever else bounds that face.
#![allow(clippy::all, clippy::pedantic, warnings)]
use super::band_round_turn::{edges_where, prism, tol, volume, zz_corners, Outline, Side, Verb, VERBS};
use core::f64::consts::{PI, TAU};
use geom_core::{Band, Point3, Vec3};
use sweep::blend::ZZ;
use sweep::test_support::{at_rest, sketch_from_axes};
use topo::solid_contain::{point_in_solid, SolidContainment};
use topo::{validate_geometric, validate_pseudomanifold, AtRestBody, ContactRecords};
pub(super) type P = (f64, f64);
pub(super) struct R(pub u64);
impl R {
    pub(super) fn u(&mut self) -> f64 { self.0 = self.0.wrapping_add(0x9E3779B97F4A7C15); let mut z = self.0; z = (z ^ (z >> 30)).wrapping_mul(0xBF58476D1CE4E5B9); z = (z ^ (z >> 27)).wrapping_mul(0x94D049BB133111EB); ((z ^ (z >> 31)) >> 11) as f64 / (1u64 << 53) as f64 }
    pub(super) fn r(&mut self, a: f64, b: f64) -> f64 { a + (b - a) * self.u() }
    pub(super) fn n(&mut self, n: usize) -> usize { ((self.u() * n as f64) as usize).min(n - 1) }
}
/// Points along side `i` from `p` to `q`, whose carrier is `s`.
pub(super) fn walk(s: Side, p: P, q: P, step: f64) -> Vec<P> {
    match s {
        Side::Line { .. } => { let l = (q.0 - p.0).hypot(q.1 - p.1); let n = (l / step).ceil().max(1.0) as usize; (0..=n).map(|k| { let t = k as f64 / n as f64; (p.0 + (q.0 - p.0) * t, p.1 + (q.1 - p.1) * t) }).collect() }
        Side::Arc { c, r, ccw } => { let at = |p: P| (p.1 - c.1).atan2(p.0 - c.0); let a = at(p); let t = if ccw { (at(q) - a).rem_euclid(TAU) } else { -(a - at(q)).rem_euclid(TAU) };
            let n = ((r * t.abs()) / step).ceil().max(12.0) as usize; (0..=n).map(|k| { let x = a + t * k as f64 / n as f64; (c.0 + r * x.cos(), c.1 + r * x.sin()) }).collect() }
    }
}
pub(super) fn inside(poly: &[P], q: P) -> bool { let mut c = false; let n = poly.len(); for i in 0..n { let (a, b) = (poly[i], poly[(i + 1) % n]); if (a.1 > q.1) != (b.1 > q.1) && q.0 < (b.0 - a.0) * (q.1 - a.1) / (b.1 - a.1) + a.0 { c = !c } } c }
pub(super) fn off(poly: &[P], q: P) -> f64 { let n = poly.len(); let mut d = f64::MAX; for i in 0..n { let (a, b) = (poly[i], poly[(i + 1) % n]); let (ux, uy) = (b.0 - a.0, b.1 - a.1); let l = ux * ux + uy * uy; let t = if l == 0.0 { 0.0 } else { (((q.0 - a.0) * ux + (q.1 - a.1) * uy) / l).clamp(0.0, 1.0) }; d = d.min((q.0 - a.0 - t * ux).hypot(q.1 - a.1 - t * uy)) } if inside(poly, q) { -d } else { d } }
pub(super) fn ring(o: &Outline, step: f64) -> Vec<P> { (0..o.len()).flat_map(|i| { let j = (i + 1) % o.len(); let mut w = walk(Side::of(o, i), (o[i].0, o[i].1), (o[j].0, o[j].1), step); w.pop(); w }).collect() }
/// Per requested side the region of the face it takes at the offset `g` (signed as `inset`'s), or None where the outline closes.
pub(super) fn regions(o: &Outline, run: &[bool], g: f64, step: f64) -> Option<Vec<(usize, Vec<P>)>> {
    let n = o.len(); let m = |i: usize| run[i]; let c = zz_corners(o, &m, g); let mut out = vec![];
    for i in 0..n { let j = (i + 1) % n; if !(c[i].0.is_finite() && c[i].1.is_finite()) { return None }
        let s = Side::of(o, i); let (p, q) = ((o[i].0, o[i].1), (o[j].0, o[j].1)); let t = if run[i] { s.inset(g) } else { s };
        match (s, t) { (Side::Line { .. }, _) => { if (q.0 - p.0) * (c[j].0 - c[i].0) + (q.1 - p.1) * (c[j].1 - c[i].1) <= 0.0 { return None } }
            (Side::Arc { c: k, .. }, Side::Arc { r, ccw, .. }) => { if r <= 1e-9 { return None } for z in [c[i], c[j]] { if ((z.0 - k.0).hypot(z.1 - k.1) - r).abs() > 1e-5 { return None } }
                let w = |p: P, q: P| { let a = |p: P| (p.1 - k.1).atan2(p.0 - k.0); if ccw { (a(q) - a(p)).rem_euclid(TAU) } else { (a(p) - a(q)).rem_euclid(TAU) } }; if (w(p, q) - w(c[i], c[j])).abs() > PI * 0.9 { return None } } _ => {} }
        if run[i] { let mut r = walk(s, p, q, step); let mut b = walk(t, c[i], c[j], step); b.reverse(); r.extend(b); out.push((i, r)); } }
    Some(out)
}
pub(super) fn boss(r: &mut R) -> Outline {
    let t: Vec<P> = match r.n(9) { 0 => vec![(0., 0.), (2., 0.), (2., 2.), (0., 2.)], 1 => vec![(0., 0.), (2., 0.), (0.6, 1.8)], 2 => vec![(0., 0.), (1.5, 0.), (2., 1.), (1., 2.), (0., 1.5)],
        3 => vec![(0., 0.), (2., 0.), (2., 0.8), (0.8, 0.8), (0.8, 2.), (0., 2.)], 4 => vec![(0., 0.), (2., 1.), (0., 2.), (0.6, 1.)], 5 => vec![(0., 0.), (2.4, 0.), (2.4, 2.), (1.7, 2.), (1.7, 0.7), (0.7, 0.7), (0.7, 2.), (0., 2.)],
        6 => vec![(0., 0.), (3., 0.), (3., 0.5), (0., 0.8)], 7 => vec![(0., 0.), (3., 0.), (3., 0.9), (1.2, 0.9), (2.2, 2.6), (1.2, 3.2)], _ => vec![(0., 0.), (1.8, 0.3), (2.2, 1.6), (0.9, 2.3), (-0.5, 1.2)] };
    let (k, a) = (r.r(0.6, 1.3), r.r(0., TAU)); let (s, c) = a.sin_cos();
    let mut o: Outline = vec![]; let n = t.len(); let clip = if r.u() < 0.6 { r.n(n) } else { 99 }; let c_ = r.r(0.08, 0.3);
    let j: Vec<P> = t.iter().map(|&(x, y)| (x + r.r(-0.08, 0.08), y + r.r(-0.08, 0.08))).collect();
    for i in 0..n { let v = j[i]; if i == clip { for w in [j[(i + n - 1) % n], j[(i + 1) % n]] { let l = (w.0 - v.0).hypot(w.1 - v.1); let z = c_ * r.r(0.6, 1.4) / l; o.push((v.0 + (w.0 - v.0) * z, v.1 + (w.1 - v.1) * z, 0.0)) } } else { o.push((v.0, v.1, 0.0)) } }
    if r.u() < 0.45 { let i = r.n(o.len()); o[i].2 = r.r(0.06, 0.55) * if r.u() < 0.6 { 1. } else { -0.6 } }
    o.iter().map(|&(x, y, b)| (k * (x * c - y * s), k * (x * s + y * c), b)).collect()
}
pub(super) fn block(r: &mut R) -> Outline {
    let mut o: Outline = match r.n(6) { 0 => vec![(-6., -5., 0.), (7., -5., 0.), (7., 6., 0.), (-6., 6., 0.)], 1 => vec![(-6., 0., 1.), (6., 0., 1.)], 2 => vec![(-6., -5., 0.), (6., -5., r.r(0.3, 1.)), (6., 5., 0.), (-6., 5., 0.)],
        3 => vec![(-6., -6., 0.), (6., -6., 0.), (6., -3., -r.r(0.2, 0.9)), (6., 3., 0.), (6., 6., 0.), (-6., 6., 0.)], 4 => vec![(-6., -6., 0.), (6., -4., 0.), (5., 1., 0.), (0.5, 7., 0.), (-5., 6., 0.)],
        _ => vec![(-6., -6., 0.), (6., -6., 0.), (6., 0.4, 0.), (1.5, 0.4 + r.r(0., 1.), 0.), (0.4, 6., 0.), (-6., 6., 0.)] };
    let (s, c) = r.r(0., TAU).sin_cos(); let k = r.r(0.8, 1.1);
    for v in &mut o { let (x, y) = (v.0, v.1); v.0 = k * (x * c - y * s); v.1 = k * (x * s + y * c); } o
}
pub(super) fn simple(o: &Outline) -> bool { let w = ring(o, 0.02); let a: f64 = (0..w.len()).map(|i| { let (p, q) = (w[i], w[(i + 1) % w.len()]); p.0 * q.1 - q.0 * p.1 }).sum(); if a < 0.2 { return false }
    let n = o.len(); let ws: Vec<Vec<P>> = (0..n).map(|i| { let j = (i + 1) % n; walk(Side::of(o, i), (o[i].0, o[i].1), (o[j].0, o[j].1), 0.02) }).collect();
    for i in 0..n { for j in i + 1..n { let adj = j == i + 1 || (i == 0 && j == n - 1); let (a, b) = (&ws[i], &ws[j]); for (x, p) in a.iter().enumerate() { for (y, q) in b.iter().enumerate() { let near = adj && (((x + 4 >= a.len()) && y < 4) || (x < 4 && y + 4 >= b.len())); if !near && (p.0 - q.0).hypot(p.1 - q.1) < 0.03 { return false } } } } } true }
fn simple_slit(o: &Outline) -> bool { let i = 0; let w = ring(o, 0.05); let a: f64 = (0..w.len()).map(|i| { let (p, q) = (w[i], w[(i + 1) % w.len()]); p.0 * q.1 - q.0 * p.1 }).sum(); a > 100. }
pub(super) fn shift(o: &Outline, d: P) -> Outline { o.iter().map(|&(x, y, b)| (x + d.0, y + d.1, b)).collect() }


pub fn zz_draws() {
    let get = |k: &str, d: usize| std::env::var(k).ok().and_then(|v| v.parse().ok()).unwrap_or(d);
    let (from, count, probes) = (get("FROM", 0), get("COUNT", 20), get("PROBES", 40)); let say = std::env::var("SAY").is_ok();
    let mut tally = std::collections::BTreeMap::<String, usize>::new();
    let t0 = std::time::Instant::now();
    'case: for id in from..from + count {
        if std::env::var("IDSAY").is_ok() { eprintln!("at {id}"); }
        let mut r = R(id as u64 * 7919 + 13);
        let role = r.n(5); // 0,1,2 foot/mouth; 3 a plate's top; 4 a pocket's floor
        let (mut o, blk) = (boss(&mut r), block(&mut r));
        if !simple(&o) { *tally.entry("skip".into()).or_default() += 1; continue; }
        let (foot_like, is_boss) = (role < 3, role == 0 || role == 1); let n = o.len();
        let size = if r.u() < 0.5 { r.r(0.02, 0.2) } else { r.r(0.1, 0.8) };
        let gap = size * match r.n(6) { 0 => r.r(0.90, 0.999), 1 => r.r(1.001, 1.1), 2 => r.r(0.1, 0.9), 3 => r.r(1.1, 2.5), 4 => 1. + r.r(-1., 1.) * 1e-3, _ => r.r(1., 8.) };
        let run: Vec<bool> = if r.u() < 0.6 { vec![true; n] } else { let (a, k) = (r.n(n), 1 + r.n(n - 1)); (0..n).map(|i| (i + n - a) % n < k).collect() };
        let whole = run.iter().all(|&b| b); let way = if foot_like { -1. } else { 1. };
        let mut blk = blk;
        if role != 3 { // slide it toward the rim until the gap is met
            let rim = ring(&blk, 0.05); let b0 = ring(&o, 0.05);
            let cen = (b0.iter().map(|p| p.0).sum::<f64>() / b0.len() as f64, b0.iter().map(|p| p.1).sum::<f64>() / b0.len() as f64);
            let (s, c) = r.r(0., TAU).sin_cos(); let at = |t: f64| (t * c - cen.0 - 1.5 * 0., t * s - cen.1);
            let room = |t: f64| { let d = at(t); b0.iter().map(|&(x, y)| -off(&rim, (x + d.0, y + d.1))).fold(f64::MAX, f64::min) };
            if room(0.) < gap * 1.2 { *tally.entry("skip".into()).or_default() += 1; continue; }
            let (mut a, mut b) = (0., 9.); for _ in 0..34 { let m = 0.5 * (a + b); if room(m) > gap { a = m } else { b = m } } o = shift(&o, at(a));
        }
        // SLIT: a slit in the rim whose tip stands at a corner of what the band takes
        if std::env::var("SLIT").is_ok() && role != 3 && role != 4 {
            let cen = (o.iter().map(|p| p.0).sum::<f64>() / n as f64, o.iter().map(|p| p.1).sum::<f64>() / n as f64); o = shift(&o, (-cen.0, -cen.1));
            let c = zz_corners(&o, &|i| run[i], way * size); let on: Vec<usize> = (0..n).filter(|&i| run[i]).collect(); let i = on[r.n(on.len())]; let i = if r.u() < 0.5 { i } else { (i + 1) % n };
            let l = size * [0.002, 0.03, 0.4][r.n(3)] * r.u(); let t = r.r(0., TAU); let e = (o[i].0, o[i].1); let f = if r.u() < 0.6 { 1. } else { r.u() };
            let tip = (e.0 + (c[i].0 - e.0) * f + l * t.cos(), e.1 + (c[i].1 - e.1) * f + l * t.sin()); let w = r.r(0.01, 0.6); let lean = r.r(-1.2, 1.2);
            let k = r.r(0., TAU); let _ = k; let mut b: Outline = vec![(-6., -6., 0.), (6., -6., 0.), (6., 6., 0.), (-6., 6., 0.)];
            let side = if tip.0.abs() > tip.1.abs() { if tip.0 > 0. { 1 } else { 3 } } else if tip.1 > 0. { 2 } else { 0 };
            let bulge = if r.u() < 0.3 { r.r(-0.15, 0.15) } else { 0. };
            let (p, q) = match side { 0 => ((tip.0 + lean - w, -6.), (tip.0 + lean + w, -6.)), 1 => ((6., tip.1 + lean - w), (6., tip.1 + lean + w)), 2 => ((tip.0 + lean + w, 6.), (tip.0 + lean - w, 6.)), _ => ((-6., tip.1 + lean + w), (-6., tip.1 + lean - w)) };
            b.splice(side + 1..side + 1, [(p.0, p.1, bulge), (tip.0, tip.1, -bulge), (q.0, q.1, 0.)]); blk = b;
            let ro = ring(&o, 0.02); if ring(&blk, 0.02).iter().any(|&q| off(&ro, q) < size * 0.02) || !simple_slit(&blk) { *tally.entry("skip".into()).or_default() += 1; continue; }
        }
        let turned = r.u() < 0.4;
        let (foot, u, v) = if turned { let k = Vec3::new(r.r(-1., 1.), r.r(-1., 1.), r.r(-1., 1.)).normalize(); let u = k.cross(Vec3::new(0.2, 1.0, 0.1)).normalize(); (Point3::new(r.r(-1., 1.), r.r(-1., 1.), 0.7), u, k.cross(u)) } else { (Point3::new(0., 0., 0.), Vec3::new(1., 0., 0.), Vec3::new(0., 1., 0.)) };
        let nn = u.cross(v); let sk = |z: f64| sketch_from_axes(foot + nn * z, u, v, tol());
        let slab = |o: &Outline, a: f64, b: f64| at_rest(&prism::<f64>(o, sk(a), b - a), tol());
        let ok = std::panic::catch_unwind(std::panic::AssertUnwindSafe(|| { let _ = slab(&blk, 0., 1.); let _ = slab(&o, 0., 1.); })).is_ok(); if !ok { *tally.entry("skip".into()).or_default() += 1; continue; }
        let made = match role { 3 => Ok(slab(&o, -3., 0.)), 4 => topo::boolean::subtract(&slab(&blk, -3., 2.5), &slab(&o, 0., 4.), tol()).map(|m| at_rest(&m.body().unwrap().body, tol())),
            _ if is_boss => topo::boolean::union(&slab(&blk, -3., 0.), &slab(&o, -1., 2.5), tol()).map(|m| at_rest(&m.body().unwrap().body, tol())), _ => topo::boolean::subtract(&slab(&blk, -3., 0.), &slab(&o, -4., 1.), tol()).map(|m| at_rest(&m.body().unwrap().body, tol())) };
        let body: AtRestBody<f64> = match made { Ok(b) => b, Err(e) => { *tally.entry("fixture".into()).or_default() += 1; continue } };
        let p3 = |x: f64, y: f64, z: f64| foot + u * x + v * y + nn * z;
        let mut want = vec![]; for i in 0..n { if run[i] { let j = (i + 1) % n; let (a, b) = (p3(o[i].0, o[i].1, 0.), p3(o[j].0, o[j].1, 0.)); let e = edges_where(&body, |p| (p - a).norm() < 1e-7 || (p - b).norm() < 1e-7); if e.len() != 1 { *tally.entry("fixture".into()).or_default() += 1; continue 'case } want.push(e[0]) } }
        if std::env::var("DUMP").is_ok() { println!("size {size:?} turned {turned}\noutline {o:?}\nblock {blk:?}\nrun {run:?}"); }
        // the truth in the plane
        let step = (size * 0.05).max(0.003); let reg = regions(&o, &run, way * size, step);
        let mut room = f64::MAX;
        if let Some(rg) = &reg {
            if foot_like { let rim = ring(&blk, step); for (_, g) in rg { for &q in &rim { if q.0 > -99. { room = room.min(off_fast(g, q, room)) } } } }
            let c = zz_corners(&o, &|i| run[i], way * size);
            for (i, g) in rg { for j in 0..n { let adj = j == *i || (j + 1) % n == *i || (i + 1) % n == j; if adj { continue } let k = (j + 1) % n; for &q in &walk(Side::of(&o, j), (o[j].0, o[j].1), (o[k].0, o[k].1), step) { room = room.min(off_fast(g, q, room)) }
                if run[j] { for &q in &walk(Side::of(&o, j).inset(way * size), c[j], c[k], step) { room = room.min(off_fast(g, q, room)) } } } }
        }
        let (v0, w0) = volume::<f64>(&body);
        for verb in VERBS {
            let go = |f: u8| { ZZ.store(f, core::sync::atomic::Ordering::Relaxed); verb.apply::<f64>(&body, &want, size) };
            let (old, new) = (go(8), go(get("NEW", 0) as u8));
            let k = |x: &Result<_, _>| if x.is_ok() { "built" } else { "refused" };
            let place = if reg.is_none() { "closes" } else if room < -1e-4 * size { "MEETS" } else if room < 1e-4 * size { "edge" } else { "clear" };
            let name = format!("{} {} {}", ["foot", "foot", "mouth", "top", "floor"][role], if whole { "whole" } else { "part" }, if o.iter().all(|v| v.2 == 0.) { "straight" } else { "arc" });
            let word = |e: &sweep::blend::BlendError| format!("{e:?}").split(|c: char| !c.is_alphanumeric()).next().unwrap().to_string();
            *tally.entry(format!("{place:7} main {:7} here {:7}", k(&old), k(&new))).or_default() += 1;
            let tag = format!("id {id} {verb:?} s={size:.5} {name} turned={turned} room={room:.6} run={run:?}");
            if old.is_ok() && new.is_err() { println!("LOST {tag} {}", new.as_ref().err().unwrap()); }
            if place == "clear" && old.is_err() && new.is_err() { let e = new.as_ref().err().unwrap(); *tally.entry(format!("  clear, both refuse: {} [{}]", word(e), if whole { "whole" } else { "part" })).or_default() += 1; if say { println!("over {tag} {e}") } }
            if let Err(e) = &new { let t = e.to_string(); if t.contains("the -") || t.contains("-0.") || t.split_whitespace().count() > 90 { println!("WORDS {tag} {t}") } }
            let Ok(out) = new else { continue };
            if place == "MEETS" { println!("BUILT OVER A MEETING {tag}"); *tally.entry("** built over a meeting".into()).or_default() += 1; }
            if let Err(e) = validate_geometric(&out.body, tol()) { println!("INVALID {tag} {e:?}"); *tally.entry("** invalid".into()).or_default() += 1; }
            if let Err(e) = validate_pseudomanifold(&out.body, &ContactRecords::default(), tol()) { println!("PSEUDO {tag} main {} {e:?}", k(&old)); *tally.entry("** pseudo".into()).or_default() += 1; }
            let (v1, w1) = volume::<f64>(&out.body); let moved = (v1 - v0).abs(); let run_ = run.clone();
            let truth = verb.moves_along(&o, &move |i| run_[i], size, way);
            if (moved - truth).abs() > w0 + w1 + 1e-8 { println!("VOLUME {tag} moved {moved} not {truth} by {:.3e}", moved - truth); *tally.entry(format!("** volume off [{}]{}", if whole { "whole" } else { "part" }, if old.is_ok() { " on main too" } else { "" })).or_default() += 1; }
            if let Ok(o2) = &old { let (v2, _) = volume::<f64>(&o2.body); if v2 != v1 { println!("DIFFERS {tag} {v2} {v1}"); } }
            // point by point: which side of the solid each point near the blend is on
            if let Some(rg) = &reg { let grow = matches!(role, 0 | 1 | 4); let band = Band::linear(tol()).unwrap();
                for _ in 0..probes { let (_, g) = &rg[r.n(rg.len())]; let q0 = g[r.n(g.len())]; let q = (q0.0 + r.r(-1., 1.) * size, q0.1 + r.r(-1., 1.) * size); let h = r.r(0.02, 1.1) * size;
                    let x = if h < size { match verb { Verb::Chamfer => size - h, Verb::Fillet => size - (size * size - (size - h).powi(2)).sqrt() } } else { 0. };
                    let ins = inside(&ring(&o, step), q); let moved_in = if x > 1e-9 { match regions(&o, &run, way * x, step) { Some(z) => { if z.iter().any(|(_, g)| off(g, q).abs() < 3e-3) { continue } z.iter().any(|(_, g)| inside(g, q)) } None => continue } } else { false };
                    let onb = off(&ring(&blk, 0.02), q); if role != 3 && onb.abs() < 3e-3 || off(&ring(&o, step), q).abs() < 3e-3 { continue }
                    let base = match role { 0 | 1 => ins, 2 => onb < 0. && !ins, 3 => ins, _ => onb < 0. && !ins }; let z = if grow { h } else { -h };
                    let truth = if grow { base || moved_in } else { base && !moved_in };
                    *tally.entry("points".into()).or_default() += 1;
                    match point_in_solid(&out.body, p3(q.0, q.1, z), band, tol()) { Ok(SolidContainment::In) if truth => {} Ok(SolidContainment::Out) if !truth => {} Ok(s @ (SolidContainment::In | SolidContainment::Out)) => { println!("POINT {tag} at {q:?} h={h} says {s:?}, truth {truth}"); *tally.entry("** point wrong".into()).or_default() += 1 } _ => {} } } }
        }
    }
    println!("{} cases in {:?}", count, t0.elapsed()); for (k, v) in tally { println!("{v:6} {k}"); }
}
pub(super) fn off_fast(poly: &[P], q: P, best: f64) -> f64 { let (mut a, mut b, mut c, mut d) = (f64::MAX, f64::MIN, f64::MAX, f64::MIN); for p in poly.iter().step_by(1) { a = a.min(p.0); b = b.max(p.0); c = c.min(p.1); d = d.max(p.1) } let g = (a - q.0).max(q.0 - b).max(c - q.1).max(q.1 - d); if g > best { return g } off(poly, q) }

#[path = "zz_feet_drawn.rs"]
mod zz_drawn;
/// Every tenth request of the author's ladder (`OFF` picks which), with the new readings off and on, and the volume of each body.

pub fn zz_ladder() {
    let get = |k: &str, d: usize| std::env::var(k).ok().and_then(|v| v.parse().ok()).unwrap_or(d); let (off_, of, shard, shards) = (get("OFF", 3), get("OF", 10), get("SHARD", 0), get("SHARDS", 1));
    let mut idx = 0usize; let mut scene = 0usize;
    for (name, o) in zz_drawn::drawn() { for turned in [false, true] { for kind in ["plate", "mouth", "floor", "foot"] {
        scene += 1; if scene % shards != shard { idx += 90; continue }
        let (f, u, v) = if turned { let n = Vec3::new(0.3, -0.5, 0.8).normalize(); let u = n.cross(Vec3::new(0.2, 1.0, 0.1)).normalize(); (Point3::new(0.3, -0.2, 0.7), u, n.cross(u)) } else { (Point3::new(0.0, 0.0, 0.0), Vec3::new(1.0, 0.0, 0.0), Vec3::new(0.0, 1.0, 0.0)) };
        let n = u.cross(v); let slab = |o: &Outline, z: f64, h: f64| at_rest(&prism::<f64>(o, sketch_from_axes(f + n * z, u, v, tol()), h), tol());
        let sq = vec![(-6.0, -6.0, 0.0), (7.0, -6.0, 0.0), (7.0, 7.0, 0.0), (-6.0, 7.0, 0.0)];
        let b = match kind { "plate" => slab(&o, -1.5, 3.0), "mouth" => at_rest(&topo::boolean::subtract(&slab(&sq, -1.5, 3.0), &slab(&o, -2.0, 4.0), tol()).unwrap().body().unwrap().body, tol()), "floor" => at_rest(&topo::boolean::subtract(&slab(&sq, -1.5, 6.0), &slab(&o, 1.5, 4.0), tol()).unwrap().body().unwrap().body, tol()), _ => at_rest(&topo::boolean::union(&slab(&sq, -1.5, 3.0), &slab(&o, 1.0, 4.0), tol()).unwrap().body().unwrap().body, tol()) };
        let es = edges_where(&b, |p| { let p = p - f; (p.dot(n) - 1.5).abs() < 1e-9 && p.dot(u).abs() < 5.0 && p.dot(v).abs() < 5.0 });
        let (v0, w0) = volume::<f64>(&b); let way = if matches!(kind, "plate" | "floor") { 1. } else { -1. };
        for verb in [Verb::Fillet, Verb::Chamfer] { let mut s = 0.02; while s < 1.4 { idx += 1; if idx % of == off_ {
            let run = |z: u8| { ZZ.store(z, core::sync::atomic::Ordering::Relaxed); std::panic::catch_unwind(std::panic::AssertUnwindSafe(|| verb.apply::<f64>(&b, &es, s))) };
            let say = |r: &std::thread::Result<Result<sweep::blend::Blended<f64>, sweep::blend::BlendError>>| match r { Err(_) => "PANIC".into(), Ok(Ok(_)) => "built".to_string(), Ok(Err(e)) => format!("{:.90}", format!("{e:?}")).replace('|', "/") };
            let (old, new) = (run(8), run(0)); let mut vol = "-".to_string();
            if let Ok(Ok(out)) = &new { let (v1, w1) = volume::<f64>(&out.body); let d = (v1 - v0).abs() - verb.moves(&o, s, way); let ok = validate_geometric(&out.body, tol()).is_ok() && validate_pseudomanifold(&out.body, &ContactRecords::default(), tol()).is_ok(); vol = format!("{} {d:.2e}", if !ok { "INVALID" } else if d.abs() > w0 + w1 + 1e-8 { "WRONG" } else { "right" }); }
            println!("L|{name}|{kind}|{turned}|{}|{s:.4}|{}|{}|{vol}", if verb == Verb::Fillet { "fillet" } else { "chamfer" }, say(&old), say(&new)); }
            s *= 1.1; } }
    } } }
}

/// Narrow pockets in place, their mouth's long sides asked for alone or whole: `sides` of the outline, by size.
pub fn zz_plain() {
    let sq: Outline = vec![(-6., -6., 0.), (7., -6., 0.), (7., 7., 0.), (-6., 7., 0.)];
    for (what, o) in [(1., 0.8, 0.), (1., 0.6, 0.), (1., 0.5, 0.), (1., 0.4, 0.), (1., 0.2, 0.), (3., 0.8, 0.), (3., 0.4, 0.), (0.5, 0.8, 0.), (1., 0.8, 0.5), (1., 0.8, 0.7854), (1., 0.8, 1.5708)].map(|(l, w, a): (f64, f64, f64)| { let (s, c) = a.sin_cos(); (format!("slot {l} long {w} wide turned {a} in plan"), [(0., 0., 0.), (l, 0., half()), (l, w, 0.), (0., w, half())].map(|(x, y, b): (f64, f64, f64)| (x * c - y * s, x * s + y * c, b)).to_vec()) }) {

        let (pl, n) = (sketch_from_axes(Point3::new(0., 0., 0.), Vec3::new(1., 0., 0.), Vec3::new(0., 1., 0.), tol()), o.len());
        let top: f64 = std::env::var("TOP").map_or(0., |t| t.parse().unwrap()); let at = |z: f64| sketch_from_axes(Point3::new(0., 0., z + top), Vec3::new(1., 0., 0.), Vec3::new(0., 1., 0.), tol());
        let b = at_rest(&topo::boolean::subtract(&at_rest(&prism::<f64>(&sq, at(-DEEP), DEEP), tol()), &at_rest(&prism::<f64>(&o, at(-DEEP - 0.5), DEEP + 1.), tol()), tol()).unwrap().body().unwrap().body, tol());
        let es = edges_where(&b, |p| (p.z - top).abs() < 1e-9 && p.x > -5. && p.x < 5. && p.y > -5. && p.y < 5.);
        for verb in VERBS { for s in [0.09, 0.42, 0.6] { ZZ.store(std::env::var("OLD").map_or(0, |_| 8), core::sync::atomic::Ordering::Relaxed); println!("{what} whole {verb:?} {s}: {}", match verb.apply::<f64>(&b, &es, s) { Ok(_) => "built".into(), Err(e) => e.to_string().chars().take(170).collect::<String>() }); } }
    }
}

const DEEP: f64 = 3.;
fn half() -> f64 { std::env::var("HALF").map_or(1., |t| t.parse().unwrap()) }
