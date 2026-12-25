//! Review probe: `region_meeting` against an exact grid oracle, both ways round.
#![allow(clippy::all, clippy::unwrap_used, clippy::panic, unused)]
use std::collections::{BTreeMap, BTreeSet};
use geom_core::{Band, Tol};
use topo::*;
type S = (i32, i32);
struct R(u64);
impl R { fn n(&mut self, k: u64) -> u64 { self.0 ^= self.0 << 13; self.0 ^= self.0 >> 7; self.0 ^= self.0 << 17; self.0 % k } }
/// A random simply connected polyomino with no pinch, and its outline (ccw).
fn poly(r: &mut R) -> (BTreeSet<S>, Vec<S>) {
    loop {
        let (ox, oy) = (r.n(6) as i32, r.n(6) as i32);
        let mut s: BTreeSet<S> = [(ox, oy)].into();
        for _ in 0..r.n(9) { let v: Vec<S> = s.iter().copied().collect(); let (x, y) = v[r.n(v.len() as u64) as usize]; let d = [(1, 0), (-1, 0), (0, 1), (0, -1)][r.n(4) as usize]; s.insert((x + d.0, y + d.1)); }
        if let Some(o) = outline(&s) { return (s, o); }
    }
}
fn outline(s: &BTreeSet<S>) -> Option<Vec<S>> {
    let mut nx: BTreeMap<S, S> = BTreeMap::new();
    for &(x, y) in s { for (a, b, o) in [((x, y), (x + 1, y), (x, y - 1)), ((x + 1, y), (x + 1, y + 1), (x + 1, y)), ((x + 1, y + 1), (x, y + 1), (x, y + 1)), ((x, y + 1), (x, y), (x - 1, y))] {
        if !s.contains(&o) { if nx.insert(a, b).is_some() { return None; } } } }
    let st = *nx.keys().next()?; let mut p = vec![]; let mut c = st;
    loop { p.push(c); c = nx[&c]; if c == st { break; } }
    if p.len() != nx.len() { return None; }
    let n = p.len();
    Some((0..n).filter(|&i| { let (a, b, c) = (p[(i + n - 1) % n], p[i], p[(i + 1) % n]); (b.0 - a.0) * (c.1 - b.1) != (b.1 - a.1) * (c.0 - b.0) }).map(|i| p[i]).collect())
}
fn edges(s: &BTreeSet<S>) -> BTreeSet<(S, S)> { s.iter().flat_map(|&(x, y)| [((x, y), (x + 1, y)), ((x, y + 1), (x + 1, y + 1)), ((x, y), (x, y + 1)), ((x + 1, y), (x + 1, y + 1))]).collect() }
fn pts(e: &BTreeSet<(S, S)>) -> BTreeSet<S> { e.iter().flat_map(|&(a, b)| [a, b]).collect() }
fn truth(a: &BTreeSet<S>, ea: &BTreeSet<(S, S)>, b: &BTreeSet<S>, eb: &BTreeSet<(S, S)>) -> Option<RegionMeets> {
    if a.intersection(b).next().is_some() { Some(RegionMeets::Area) } else if ea.intersection(eb).next().is_some() { Some(RegionMeets::Edges) } else if pts(ea).intersection(&pts(eb)).next().is_some() { Some(RegionMeets::Points) } else { None }
}
fn main_run(seed: u64, n: usize, rot: f64, scale: f64, gap: f64) {
    let t = Tol::witness(); let band = Band::linear(t).unwrap(); let mut r = R(seed);
    let (c, s) = (rot.cos(), rot.sin());
    let map = |p: S, g: f64| { let (x, y) = (p.0 as f64 * scale + g, p.1 as f64 * scale + 0.7 * g); (c * x - s * y + 3.0 * rot, s * x + c * y - rot) };
    let mut tally: BTreeMap<String, usize> = BTreeMap::new();
    for i in 0..n {
        let ((sa, oa), (sb, ob)) = (poly(&mut r), poly(&mut r));
        let mk = |o: &Vec<S>, g: f64| { let v: Vec<_> = o.iter().map(|&p| map(p, g)).collect(); let p = topo::test_support::prism_z::<f64>(&v, 0.0, 1.0, t); (p.body, p.top_face) };
        let ((ba, fa), (bb, fb)) = (mk(&oa, 0.0), mk(&ob, gap));
        let (ea, eb) = (edges(&sa), edges(&sb));
        // face against face
        let (fa_, fb_) = (CarrierRegion::face(&ba, fa), CarrierRegion::face(&bb, fb));
        let mut check = |what: &str, x, y, want: Option<RegionMeets>| { { let want = want.map_or("Apart".to_string(), |w| format!("{w:?}"));
            let (m, w) = (region_meeting(x, y, band), region_meeting(y, x, band));
            let f = |m: &Result<RegionMeeting, OverlapRefusal>| match m { Ok(m) => { let q: Vec<_> = [RegionMeets::Points, RegionMeets::Edges, RegionMeets::Area].into_iter().map(|h| m.clone().at_least(h)).collect(); let least = [RegionMeets::Area, RegionMeets::Edges, RegionMeets::Points].into_iter().zip(q.iter().rev()).find(|(_, a)| matches!(a, Ok(true))).map_or("Apart".to_string(), |(h, _)| format!("{h:?}")); format!("{least}/{}", if q.iter().any(|a| a.is_err()) { "open" } else { "shut" }) }, Err(e) => format!("Err {e}").chars().take(60).collect() };
            let k = format!("{what} want {want}: {} | swapped {}", f(&m), f(&w));
            let ok = f(&m) == f(&w) && f(&m) == format!("{want}/shut");
            if !ok && tally.get(&k).is_none() { println!("  first at {i}: {oa:?} / {ob:?}"); }
            *tally.entry(k).or_default() += 1; }
        };
        check("face-face", fa_, fb_, truth(&sa, &ea, &sb, &eb));
        // each vertical wall line of b's outline as a line, against a's face, and against a's outline lines
        let edge_of = |body: &Body<f64>, p: S, q: S, g: f64| { let (p, q) = (map(p, g), map(q, g)); let near = |v, a: (f64, f64)| { let k = body.get_point(body.get_vertex(v).unwrap().point).unwrap(); (*k - geom_core::Point3::new(a.0, a.1, 1.0)).norm() < 1e-7 * scale.max(1e-3) }; body.edges().map(|(e, _)| e).find(|&e| { let (u, w) = body.edge_vertices(e).unwrap(); (near(u, p) && near(w, q)) || (near(u, q) && near(w, p)) }).unwrap() };
        let line = |p: S, q: S| -> BTreeSet<(S, S)> { let (p, q) = (p.min(q), p.max(q)); if p.1 == q.1 { (p.0..q.0).map(|x| ((x, p.1), (x + 1, p.1))).collect() } else { (p.1..q.1).map(|y| ((p.0, y), (p.0, y + 1))).collect() } };
        let j = r.n(ob.len() as u64) as usize; let (p, q) = (ob[j], ob[(j + 1) % ob.len()]);
        let lb = CarrierRegion::new(&bb, RegionCell::Line(edge_of(&bb, p, q, gap)), false); let le = line(p, q);
        check("line-face", lb, fa_, truth(&BTreeSet::new(), &le, &sa, &ea));
        let j = r.n(oa.len() as u64) as usize; let (p, q) = (oa[j], oa[(j + 1) % oa.len()]);
        let la = CarrierRegion::new(&ba, RegionCell::Line(edge_of(&ba, p, q, 0.0)), false); let l2 = line(p, q);
        check("line-line", lb, la, truth(&BTreeSet::new(), &le, &BTreeSet::new(), &l2));
    }
    for (k, v) in tally { println!("{v:6}  {k}"); }
}
#[test]
fn door() {
    let e = Tol::witness().eps();
    for (rot, scale, gap) in [(0.0, 1.0, 0.0), (0.7, 1.0, 0.0), (0.3, 20.0, 0.0), (0.3, 1.0, 0.3 * e), (0.3, 1.0, 40.0 * e)] { println!("rot {rot} scale {scale} gap {gap}"); main_run(0x9e3779b97f4a7c15, 1500, rot, scale, gap); }
}
