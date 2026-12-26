//! Reviewer probe: nesting against an oracle that shares no code (sampled polylines + winding number).
#![allow(warnings, clippy::all, clippy::pedantic)]
use geom_core::{Point2, Tol};
use profile::{Profile, ProfileLoop, RawLoop, RegionLoops, SketchPlane, test_support::bulge_loop};
use std::collections::BTreeSet;
use std::f64::consts::PI;
struct R(u64);
impl R { fn u(&mut self) -> f64 { self.0 ^= self.0 << 13; self.0 ^= self.0 >> 7; self.0 ^= self.0 << 17; (self.0 >> 11) as f64 / (1u64 << 53) as f64 } fn n(&mut self, k: usize) -> usize { (self.u() * k as f64) as usize % k } }
type L = Vec<((f64, f64), f64)>;
fn sample(l: &L) -> Vec<(f64, f64)> {
    let mut out = vec![];
    for i in 0..l.len() {
        let (a, b) = l[i]; let (c, _) = l[(i + 1) % l.len()];
        if b == 0.0 { for k in 0..8 { let t = k as f64 / 8.0; out.push((a.0 + (c.0 - a.0) * t, a.1 + (c.1 - a.1) * t)); } continue; }
        let sw = 4.0 * b.atan(); let (dx, dy) = (c.0 - a.0, c.1 - a.1); let h = (1.0 - b * b) / (4.0 * b);
        let ctr = ((a.0 + c.0) / 2.0 - dy * h, (a.1 + c.1) / 2.0 + dx * h);
        for k in 0..24 { let t = sw * k as f64 / 24.0; let (s, co) = t.sin_cos(); let (x, y) = (a.0 - ctr.0, a.1 - ctr.1); out.push((ctr.0 + co * x - s * y, ctr.1 + s * x + co * y)); }
    }
    out
}
fn inside(p: (f64, f64), q: &[(f64, f64)]) -> bool {
    let mut w = 0.0;
    for i in 0..q.len() { let (a, b) = (q[i], q[(i + 1) % q.len()]); let (ax, ay, bx, by) = (a.0 - p.0, a.1 - p.1, b.0 - p.0, b.1 - p.1); w += (ax * by - ay * bx).atan2(ax * bx + ay * by); }
    (w / (2.0 * PI)).round() as i64 != 0
}
fn seg_d(p: (f64, f64), a: (f64, f64), b: (f64, f64)) -> f64 { let (dx, dy) = (b.0 - a.0, b.1 - a.1); let t = (((p.0 - a.0) * dx + (p.1 - a.1) * dy) / (dx * dx + dy * dy)).clamp(0.0, 1.0); ((p.0 - a.0 - t * dx).powi(2) + (p.1 - a.1 - t * dy).powi(2)).sqrt() }
fn crosses(a: (f64, f64), b: (f64, f64), c: (f64, f64), d: (f64, f64)) -> bool { let o = |p: (f64, f64), q: (f64, f64), r: (f64, f64)| ((q.0 - p.0) * (r.1 - p.1) - (q.1 - p.1) * (r.0 - p.0)).signum(); o(a, b, c) != o(a, b, d) && o(c, d, a) != o(c, d, b) }
fn gap(p: &[(f64, f64)], q: &[(f64, f64)]) -> f64 {
    let bb = |p: &[(f64, f64)]| p.iter().fold((1e9f64, -1e9f64, 1e9f64, -1e9f64), |b, v| (b.0.min(v.0), b.1.max(v.0), b.2.min(v.1), b.3.max(v.1))); let (a, b) = (bb(p), bb(q)); if a.0 > b.1 + 0.2 || b.0 > a.1 + 0.2 || a.2 > b.3 + 0.2 || b.2 > a.3 + 0.2 { return 1.0; }
    let mut m = f64::INFINITY;
    for i in 0..p.len() { for j in 0..q.len() { let (a, b, c, d) = (p[i], p[(i + 1) % p.len()], q[j], q[(j + 1) % q.len()]); if crosses(a, b, c, d) { return 0.0; } m = m.min(seg_d(a, c, d)).min(seg_d(c, a, b)); } }
    m
}
fn oracle(s: &[Vec<(f64, f64)>]) -> BTreeSet<(usize, Vec<usize>)> {
    let n = s.len(); let within: Vec<Vec<usize>> = (0..n).map(|i| (0..n).filter(|&j| j != i && inside(s[i][0], &s[j])).collect()).collect();
    (0..n).filter(|&i| within[i].len() % 2 == 0).map(|i| (i, (0..n).filter(|&h| within[h].len() == within[i].len() + 1 && within[h].contains(&i)).collect())).collect()
}
fn mk(l: &L) -> ProfileLoop<f64> { if l.iter().all(|x| x.1 == 0.0) { ProfileLoop::polygon(l.iter().map(|x| Point2::new(x.0.0, x.0.1)).collect::<Vec<_>>()) } else { bulge_loop(l.iter().map(|x| (Point2::new(x.0.0, x.0.1), x.1)).collect()) } }
fn got(ls: &[L]) -> Result<BTreeSet<(usize, Vec<usize>)>, String> {
    let (_, rec) = Profile::new(SketchPlane::xy(), ls.iter().map(mk).collect()).validate_recording(Tol::witness()).map_err(|e| e.to_string())?;
    Ok(rec.regions().map_err(|e| format!("{e:?}"))?.into_iter().map(|r| { let mut h = r.holes.clone(); h.sort(); (r.outer, h) }).collect())
}
fn rev(l: &L) -> L { let n = l.len(); (0..n).map(|k| { let i = (n - k) % n; (l[i].0, -l[(i + n - 1) % n].1) }).collect() }
fn star(r: &mut R, c: (f64, f64), s: f64) -> L {
    if r.n(5) == 0 { return vec![((c.0 - s, c.1), 1.0), ((c.0 + s, c.1), 1.0)]; }
    let n = 3 + r.n(7); let ph = r.u() * 6.0;
    (0..n).map(|k| { let t = ph + 2.0 * PI * k as f64 / n as f64; let q = s * (0.25 + 0.75 * r.u()); ((c.0 + q * t.cos(), c.1 + q * t.sin()), if r.n(2) == 0 { 0.0 } else { 1.6 * r.u() - 0.8 }) }).collect()
}
fn lattice(r: &mut R) -> L {
    let (x, y, w, h) = (r.n(24) as f64, r.n(24) as f64, 1.0 + r.n(18) as f64, 1.0 + r.n(18) as f64);
    if r.n(2) == 0 || w < 3.0 || h < 3.0 { return [(x, y), (x + w, y), (x + w, y + h), (x, y + h)].map(|p| (p, 0.0)).to_vec(); }
    let (a, b, d) = (1.0 + r.n(w as usize - 2) as f64, w, 1.0 + r.n(h as usize - 1) as f64);
    let e = a + 1.0 + r.n((b - a - 1.0) as usize) as f64; // a U
    let e = e.min(w - 1.0).max(a + 0.5);
    [(x, y), (x + w, y), (x + w, y + h), (x + e, y + h), (x + e, y + h - d.min(h - 0.5)), (x + a, y + h - d.min(h - 0.5)), (x + a, y + h), (x, y + h)].map(|p| (p, 0.0)).to_vec()
}
fn main() {
    let eps = Tol::witness().eps(); let seed: u64 = std::env::args().nth(1).map_or(1, |a| a.parse().unwrap()); let mut r = R(0x9E3779B97F4A7C15u64.wrapping_mul(2 * seed + 1)); let t0 = std::time::Instant::now();
    let (mut ok, mut wrong, mut refused, mut islands, mut deepest) = (0, 0, 0, 0, 0usize); let mut why = std::collections::BTreeMap::<String, usize>::new();
    for t in 0..3000 { if t0.elapsed().as_secs() > 40 { break; }
        let latt = t % 2 == 0; let mut ls: Vec<L> = vec![]; let mut ss: Vec<Vec<(f64, f64)>> = vec![];
        for _ in 0..60 {
            if ls.len() >= 9 { break; }
            let l = if latt { lattice(&mut r) } else if !ls.is_empty() && r.n(2) == 0 { let q = &ls[r.n(ls.len())]; let c = q.iter().fold((0.0, 0.0), |a, v| (a.0 + v.0.0 / q.len() as f64, a.1 + v.0.1 / q.len() as f64)); let s = 0.1 + 6.0 * r.u(); star(&mut r, c, s) } else { let c = (30.0 * r.u(), 30.0 * r.u()); let s = 0.2 + 12.0 * r.u(); star(&mut r, c, s) };
            let s = sample(&l);
            // self-simple by the profile's own word; the oracle is asked only of the nesting
            if got(&[l.clone()]).is_err() { continue; }
            if ss.iter().any(|q| gap(q, &s) < 0.1) { continue; }
            let l = if r.n(2) == 0 { rev(&l) } else { l };
            let at = r.n(ls.len() + 1); ss.insert(at, sample(&l)); ls.insert(at, l);
        }
        let want = oracle(&ss); let n = ss.len();
        let depth = (0..n).map(|i| (0..n).filter(|&j| j != i && inside(ss[i][0], &ss[j])).count()).max().unwrap_or(0); deepest = deepest.max(depth); if depth >= 2 { islands += 1; }
        match got(&ls) { Ok(g) if g == want => ok += 1, Ok(g) => { wrong += 1; if wrong < 4 { println!("WRONG {ls:?}\n got {g:?}\nwant {want:?}"); } } Err(e) => { refused += 1; *why.entry(e.chars().take(140).collect()).or_default() += 1; } }
    }
    println!("eps {eps:e}: forests ok {ok} wrong {wrong} refused {refused}; {islands} with an island, deepest {deepest}");
    for (k, v) in &why { println!("   {v} x {k}"); }
    // meeting pairs: any lattice pair whose boundaries share a point must refuse
    let (mut m, mut bad) = (0, 0);
    for _ in 0..4000 { if t0.elapsed().as_secs() > 60 { break; } let (a, b) = (lattice(&mut r), lattice(&mut r)); if got(&[a.clone()]).is_err() || got(&[b.clone()]).is_err() { continue; } let g = gap(&sample(&a), &sample(&b)); if g < 1e-9 { m += 1; if got(&[a.clone(), b.clone()]).is_ok() { bad += 1; if bad < 4 { println!("MEET ACCEPTED {a:?} {b:?}"); } } } }
    println!("  touching/crossing pairs {m}, accepted {bad}");
    // a square inside, outside, or on the boundary by k eps, against a line and an arc
    for (nm, big) in [("line", vec![((0.0, 0.0), 0.0), ((4.0, 0.0), 0.0), ((4.0, 4.0), 0.0), ((0.0, 4.0), 0.0)]), ("bulged", vec![((0.0, 0.0), 0.0), ((4.0, 0.0), 1.0), ((4.0, 4.0), 0.0), ((0.0, 4.0), 0.0)])] {
        let wall = if nm == "line" { 4.0 } else { 6.0 };
        print!("  {nm}:");
        for k in [-1000.0, -100.0, -20.0, -11.0, -9.0, -5.0, -2.0, -1.0, -0.5, 0.0, 0.5, 1.0, 2.0, 5.0, 9.0, 11.0, 20.0, 100.0, 1000.0] {
            let x = wall + k * eps; // tip of a small diamond at the wall: right tip for k<0 (inside), left tip for k>0 (outside)
            let d = if k < 0.0 { vec![((x - 0.5, 1.5), 0.0), ((x, 2.0), 0.0), ((x - 0.5, 2.5), 0.0), ((x - 1.0, 2.0), 0.0)] } else { vec![((x, 2.0), 0.0), ((x + 0.5, 1.5), 0.0), ((x + 1.0, 2.0), 0.0), ((x + 0.5, 2.5), 0.0)] };
            let g = got(&[d, big.clone()]); let s = match &g { Ok(g) => { let right = if k < 0.0 { g.len() == 1 } else { g.len() == 2 }; if right { "ok" } else { "WRONG" } } Err(_) => "ref" }; print!(" {k}:{s}");
        }
        println!();
    }
    // the same verdict in every order of a refused trio
    let trio = [star(&mut r, (0.0, 0.0), 3.0), vec![((0.0, 0.0), 0.0), ((9.0, 0.0), 0.0), ((9.0, 9.0), 0.0)], vec![((9.0, 9.0), 0.0), ((12.0, 9.0), 0.0), ((12.0, 12.0), 0.0)]];
    for o in [[0, 1, 2], [1, 0, 2], [2, 1, 0], [1, 2, 0]] { println!("  refused trio {o:?}: {}", got(&o.map(|i| trio[i].clone())).unwrap_err()); }
}
