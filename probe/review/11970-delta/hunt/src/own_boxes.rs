//! Claim 5: a side held at some members and off at others; a corner whose turn passes half a turn.
use crate::boxes::{build, shut, Pose};
use crate::common::*;
use crate::own::*;
use geom_core::Interval;
fn told(q: &Pose, lo: f64, hi: f64, r: &mut Rng) -> String {
    let Some((b, rec)) = build(q, Interval::from_bounds(lo, hi)) else { return "nobody".into() };
    if b.starts_with("PANIC") { return b }
    if !shut(&rec) { return format!("open({})", &b[..b.len().min(30)]) }
    for f in [0.0, 0.5, 1.0, r.f(), r.f()] { let at = lo + (hi - lo) * f;
        match build(q, at) { None => return format!("PARTS no body at {at:e}"), Some((m, g)) => {
            if m != b { return format!("PARTS-OUTCOME box {b} member {m} at {at:e}") }
            if g.verdicts != rec.verdicts || g.marks != rec.marks { let i = g.verdicts.iter().zip(&rec.verdicts).position(|(a, b)| a != b); return format!("PARTS-RECORD at {at:e} {:?}", i.map(|i| (g.verdicts[i].clone(), rec.verdicts[i].clone()))) } } } }
    format!("closes({b})")
}
pub fn lean(from: u64, count: u64) {
    let eps = tol().eps();
    for seed in from..from + count {
        let mut r = Rng::new(seed ^ 0xB0_0000_0003); let p = chained(&mut r); let n = p.len(); let h = r.pick(&[1.0, 0.1, 10.0]);
        let Some((i, k, nv, u, l)) = (0..2000).find_map(|_| { let i = r.n(n); let k = if r.f() < 0.5 { (i + 1) % n } else { (i + n - 1) % n }; let (a, b) = (p[i], p[k]); let l = (b.0 - a.0).hypot(b.1 - a.1); if l > 1.2 { return None }
            let u = ((b.0 - a.0) / l, (b.1 - a.1) / l); let q = 10f64.powf(r.r(-1.0, 1.3)) * r.pick(&[1.0, -1.0]) * eps;
            let hs: Vec<f64> = p.iter().enumerate().filter(|(j, _)| *j != i && *j != k).map(|(_, c)| ((c.0 - a.0) * -u.1 + (c.1 - a.1) * u.0) * q / eps).collect();
            let ts: Vec<f64> = p.iter().enumerate().filter(|(j, _)| *j != i && *j != k).map(|(_, c)| ((c.0 - a.0) * u.0 + (c.1 - a.1) * u.1) / l).collect();
            (hs.iter().zip(&ts).all(|(h, t)| [-0.9, 0.9].iter().all(|s| { let v = h + s * t; v.abs() < 0.95 || v.abs() > 10.5 })) && hs.iter().zip(&ts).any(|(h, t)| (h + 0.3 * t).abs() > 10.5)).then_some((i, k, [-u.1 * q, u.0 * q, 1.0], u, l)) }) else { continue }; let _ = k;
        let s = r.pick(&[1.0, -1.0]);
        let q = Pose { turned: None, l: p.iter().map(|&q| (q, 0.0)).collect(), z: (0.0, h), mv: None, o: [p[i].0, p[i].1, h], od: [0.0; 3], n: nv.map(|x| x * s), nd: [u.0 * eps / l * s, u.1 * eps / l * s, 0.0] };
        let said: Vec<String> = [(0.3, 0.3), (0.3, 0.3001), (0.2, 0.5), (-0.5, 0.5), (0.5, 0.95), (0.5, 2.0), (0.5, 12.0), (-12.0, 12.0)].iter().map(|&(a, b)| format!("[{a},{b}]:{}", told(&q, a, b, &mut r))).collect();
        println!("{seed} | {} | {:?} z {h} at {i} n {:?} nd {:?}", said.join(" ; "), p, q.n, q.nd);
    }
}
pub fn half(from: u64, count: u64) {
    let eps = tol().eps();
    for seed in from..from + count {
        let mut r = Rng::new(seed ^ 0xB0_0000_0007);
        // a corner in a straight line between its neighbours, one side short
        let (a, b) = (r.pick(&[0.1, 0.02, 1.0, 5.0]), r.pick(&[0.1, 1.0, 20.0])); let f = r.pick(&[0.0, r.0 as f64 % 3.0, 0.4]);
        let w = |x: f64, y: f64| (x * f.cos() - y * f.sin(), x * f.sin() + y * f.cos());
        let base = [(0.0, 0.0), (b, 0.0), (b + 3.0, 15.0), (-a - 2.0, 20.0), (-a, 0.0)]; let p: Vec<(f64, f64)> = base.iter().map(|q| w(q.0, q.1)).collect();
        let d = w(0.0, 1.0); let h = r.pick(&[1.0, 0.1]);
        let k = r.pick(&[0.0, 3.0, -3.0, 30.0, 1e6]) * eps; let t = r.pick(&[0.0, 0.3, -0.6]) * eps / a; let (g, u) = (w(0.0, k), w(-t, 0.0));
        let s = r.pick(&[1.0, -1.0]); let n = [(g.0 + u.0) * s, (g.1 + u.1) * s, s];
        let q = Pose { turned: None, l: p.iter().map(|&q| (q, 0.0)).collect(), z: (0.0, h), mv: Some((0, d.0, d.1)), o: [if r.f() < 0.5 { 0.0 } else { p[4].0 }, 0.0, h], od: [0.0; 3], n, nd: [0.0; 3] };
        let q = if q.o[0] == 0.0 { q } else { Pose { o: [p[4].0, p[4].1, h], ..q } };
        let said: Vec<String> = [0.0, 0.3 * eps, 5.0 * eps, 12.0 * eps, 50.0 * eps, 1e3 * eps, 1e-3, 1e-2].iter().map(|&w| format!("±{w:.1e}:{}", told(&q, -w, w, &mut r))).collect();
        let one: Vec<String> = [-1e-2, 1e-2].iter().map(|&w| format!("at{w}:{}", told(&q, w, w, &mut r))).collect();
        println!("{seed} a {a} b {b} | {} ; {}", said.join(" ; "), one.join(" ; "));
    }
}
