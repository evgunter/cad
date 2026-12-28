//! PROBE: hats (a frame under a lid) holding round plugs that touch, on a plate.
use geom_core::{Affine3, Point2, Point3, RigidMotion, Tol, Vec3};
use std::collections::BTreeMap;
use topo::test_support as fx;
use topo::{AtRestBody, BooleanError, BooleanResult};
type B = AtRestBody<f64>;
type P = (f64, f64);
struct R(u64);
impl R {
    fn u(&mut self) -> f64 { self.0 = self.0.wrapping_add(0x9E37_79B9_7F4A_7C15); let mut z = self.0; z = (z ^ (z >> 30)).wrapping_mul(0xBF58_476D_1CE4_E5B9); z = (z ^ (z >> 27)).wrapping_mul(0x94D0_49BB_1331_11EB); ((z ^ (z >> 31)) >> 11) as f64 / (1u64 << 53) as f64 }
    fn r(&mut self, a: f64, b: f64) -> f64 { a + (b - a) * self.u() }
    fn n(&mut self, n: usize) -> usize { ((self.u() * n as f64) as usize).min(n - 1) }
}
fn tol() -> Tol { Tol::witness() }
fn fin(b: topo::Body<f64>) -> B { topo::finish(topo::Built::of(b), tol()).unwrap() }
fn area(p: &[P]) -> f64 { let n = p.len(); (0..n).map(|i| { let (a, b) = (p[i], p[(i + 1) % n]); a.0 * b.1 - b.0 * a.1 }).sum::<f64>() / 2.0 }
fn go(f: impl FnOnce() -> Result<BooleanResult<f64>, BooleanError>, want: f64) -> (String, Option<B>) {
    match std::panic::catch_unwind(std::panic::AssertUnwindSafe(f)) {
        Err(_) => ("PANIC".into(), None), Ok(Err(e)) => { let s = format!("{e:?}"); if std::env::var("LOUD").is_ok() { eprintln!("{s:.900}"); } let w = ["RingMeetsOuter", "RingMeetsRing", "LoopCrossesItself", "Escalated", "Undecided", "Overlap"].into_iter().find(|w| s.contains(w)).unwrap_or(""); (format!("ERR {}/{w}", s.chars().take_while(|c| c.is_alphanumeric()).collect::<String>()), None) }
        Ok(Ok(BooleanResult::Empty)) => ("empty".into(), None),
        Ok(Ok(BooleanResult::Body(b))) => { if want.is_nan() { return ("built".into(), Some(b.body)); }
            if let Err(e) = topo::validate_pseudomanifold(&b.body, b.contacts(), tol()) { return (format!("WRONG 3' {:.120}", format!("{e:?}")), Some(b.body)); }
            let v = topo::mass_properties(&b.body, tol(), fx::pinned_resolution(tol())).map(|m| m.enclosure.volume).unwrap_or(f64::NAN);
            if (v - want).abs() < 1e-7 { ("ok".into(), Some(b.body)) } else { (format!("WRONG vol {v} want {want}"), Some(b.body)) } }
    }
}
fn main() {
    if std::env::var("LOUD").is_err() { std::panic::set_hook(Box::new(|_| {})); }
    let a: Vec<f64> = std::env::args().skip(1).filter_map(|s| s.parse().ok()).collect();
    let press = a.get(2).copied().unwrap_or(0.0) * tol().eps(); // the plug's radius over its touch, in ε
    let mut tally: BTreeMap<(String, &str, String), (usize, u64)> = BTreeMap::new();
    for seed in a[0] as u64..a[1] as u64 {
        let mut g = R(seed.wrapping_mul(104_729) + 5);
        let th = if g.n(4) == 0 { 0.0 } else { g.r(0.0, 6.3) }; let off = (g.r(-0.4, 0.4), g.r(-0.4, 0.4));
        let pose = RigidMotion::rotation_about_axis_checked(th, off);
        let at = |b: B| -> B { fin(topo::transform_rigid(&b, &pose).unwrap()) };
        let kind = g.n(6);
        let hole: Vec<P> = if kind == 3 { vec![(1.2, -1.2), (1.2, 1.2), (-1.2, 1.2), (-1.2, -1.2)] } else { (0..4).map(|i| { let t = std::f64::consts::FRAC_PI_2 * i as f64 + 0.785 + g.r(-0.25, 0.25); let r = g.r(1.5, 1.9); (r * t.cos(), r * t.sin()) }).collect() };
        let line = |i: usize| { let (p, q) = (hole[i], hole[(i + 1) % 4]); let l = (q.0 - p.0).hypot(q.1 - p.1); let n = (-(q.1 - p.1) / l, (q.0 - p.0) / l); (n, n.0 * p.0 + n.1 * p.1) };
        let dist = |c: P, i: usize| { let (n, d) = line(i); n.0 * c.0 + n.1 * c.1 - d };
        // The centre at r from sides i and j.
        let both = |i: usize, j: usize, r: f64| -> P { let ((a, c), (b, d)) = (line(i), line(j)); let det = a.0 * b.1 - a.1 * b.0; let (e, f) = (c + r, d + r); ((e * b.1 - a.1 * f) / det, (a.0 * f - e * b.0) / det) };
        let (name, plugs): (&str, Vec<(P, f64)>) = match kind {
            0 => { let c = (g.r(-0.2, 0.2), g.r(-0.2, 0.2)); let r = (0..4).map(|i| dist(c, i)).fold(9.0, f64::min); ("one side", vec![(c, r)]) }
            1 => { let r = g.r(0.3, 0.6); ("two sides", vec![(both(0, 1, r), r)]) }
            2 => { let (r, s) = (g.r(0.25, 0.4), g.r(0.25, 0.4)); let c = (g.r(-0.1, 0.1), g.r(-0.1, 0.1)); let t = g.r(0.0, 6.3); ("two plugs", vec![(c, r), ((c.0 + (r + s) * t.cos(), c.1 + (r + s) * t.sin()), s)]) }
            3 => ("four sides", vec![((0.0, 0.0), 1.2)]),
            4 => { let r = g.r(0.3, 0.5); let c = both(0, 1, r); let (n, _) = line(0); let s = r; let d = (n.1, -n.0); let k = 2.0 * r; ("two and a side", vec![(c, r), ((c.0 + d.0 * k * 1.0, c.1 + d.1 * k), s)]) }
            _ => { let r = g.r(0.3, 0.6); ("clear", vec![((g.r(-0.1, 0.1), g.r(-0.1, 0.1)), r)]) }
        };
        if plugs.iter().any(|&(c, r)| (0..4).any(|i| dist(c, i) < r - 1e-6)) { continue; }
        let sq = |h: f64| vec![(-h, -h), (h, -h), (h, h), (-h, h)];
        let prism = |p: &[P], z: P| at(fin(fx::prism_z::<f64>(p, z.0, z.1, tol()).body));
        let frame = go(|| topo::subtract(&prism(&sq(2.5), (1.0, 2.0)), &prism(&hole, (0.5, 2.5)), tol()), f64::NAN).1.unwrap();
        let mut hat = go(|| topo::union(&frame, &prism(&sq(2.5), (2.0, 3.0)), tol()), f64::NAN).1;
        let mut why = String::new();
        for &(c, r) in &plugs { let turn = g.n(5) + 2; if std::env::var("LOUD").is_ok() { eprintln!("arcs {turn}"); } let rod = at(fin(sweep::test_support::cylinder_of_arcs_at(turn, r + press, Point2::new(c.0, c.1), 1.0, 1.0, tol()))); if let Some(h) = &hat { let (s, b) = go(|| topo::union(h, &rod, tol()), f64::NAN); why = s; hat = b; } }
        let name = name.to_string();
        let mut say = |op, s: String| { if std::env::var("EACH").is_ok() { println!("{seed} {name} {op} {s}"); } tally.entry((name.clone(), op, s)).or_insert((0, seed)).0 += 1; };
        let Some(hat) = hat else { say("lump", why); continue };
        let lump = 25.0 * 2.0 - area(&hole) + plugs.iter().map(|&(_, r)| std::f64::consts::PI * (r + press) * (r + press)).sum::<f64>();
        let low = prism(&sq(3.0), (0.0, 1.0));
        let knife = prism(&[(-9.0, -9.0), (0.13, -9.0), (0.13, 9.0), (-9.0, 9.0)], (-1.0, 0.5));
        for (op, r) in [("stands", go(|| topo::union(&hat, &low, tol()), lump + 36.0)), ("stands'", go(|| topo::union(&low, &hat, tol()), lump + 36.0))] {
            say(op, r.0);
            if let Some(b) = r.1 { say("then cut", go(|| topo::subtract(&b, &knife, tol()), lump + 36.0 - 3.13 * 6.0 * 0.5).0); }
        }
    }
    for ((k, o, s), (n, f)) in &tally { println!("{n:5} {k:14} {o:9} {s} (first {f})"); }
}
trait Turn { fn rotation_about_axis_checked(th: f64, off: P) -> RigidMotion<f64>; }
impl Turn for RigidMotion<f64> {
    fn rotation_about_axis_checked(th: f64, off: P) -> RigidMotion<f64> {
        let turn = Affine3::rotation_about_axis(Point3::new(off.0, off.1, 0.0), Vec3::unit_z(), th);
        geom_core::test_support::rigid(&turn, tol())
    }
}
