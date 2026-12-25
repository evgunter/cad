//! `on_the_run` asked directly, its root known: runs that leave their end's side and return.
use super::*;
use geom_core::{Tol, Vec3};
struct R(u64);
impl R { fn f(&mut self, a: f64, b: f64) -> f64 {
    self.0 = self.0.wrapping_mul(6364136223846793005).wrapping_add(1442695040888963407);
    let x = (self.0 ^ (self.0 >> 31)).wrapping_mul(0x9E37_79B9_7F4A_7C15);
    a + (b - a) * ((x >> 11) as f64 / (1u64 << 53) as f64) } }
fn bezier(c: &[f64], n: usize) -> Vec<f64> {
    let bin = |n: usize, k: usize| (0..k).fold(1.0, |a, i| a * (n - i) as f64 / (i + 1) as f64);
    (0..=n).map(|i| (0..=i.min(c.len() - 1)).map(|k| bin(i, k) / bin(n, k) * c[k]).sum()).collect()
}
fn mul(a: &[f64], b: &[f64]) -> Vec<f64> { let mut o = vec![0.0; a.len() + b.len() - 1]; for (i, x) in a.iter().enumerate() { for (j, y) in b.iter().enumerate() { o[i + j] += x * y; } } o }
#[test]
fn rv5_run() {
    let tol = Tol::witness();
    let band = Band::linear(tol).unwrap();
    let z = band.zero();
    let n = std::env::var("RV_N").map_or(6000, |s| s.parse::<usize>().unwrap());
    let mut r = R(7 * 15485863);
    let poses: Vec<[f64; 9]> = (0..n).map(|_| core::array::from_fn(|_| r.f(0.0, 1.0))).collect();
    let body = crate::test_support_fixtures::brick::<f64>((-0.5, 0.5), (0.0, 1.0), (0.0, 1.0), tol);
    let top = crate::test_support_fixtures::face_facing(&body, 1.0);
    let plane = body.face(top).unwrap().surface().unwrap().clone();
    let next = std::sync::atomic::AtomicUsize::new(0);
    std::thread::scope(|sc| for _ in 0..4 { sc.spawn(|| loop {
        let i = next.fetch_add(1, std::sync::atomic::Ordering::Relaxed);
        let Some(p) = poses.get(i) else { break };
        let sign = if p[0] < 0.5 { 1.0 } else { -1.0 };
        let kind = ["once", "twice", "thrice", "touch", "graze", "near", "shallow"][i % 7];
        let amp = if kind == "near" { 0.5 * 12f64.powf(p[1]) } else { 1.5 * 60f64.powf(p[1]) };
        let a = if kind == "near" { 12.0 + 400.0 * p[2] } else { 60.0 * 500f64.powf(p[2]) };
        let (h, y0) = ((0.1 + 0.6 * p[4]) * if p[7] < 0.5 { 1.0 } else { -1.0 }, 0.45 * (2.0 * p[5] - 1.0));
        let zeros: Vec<f64> = match kind {
            "once" | "near" => vec![1.0],
            "twice" => vec![1.0, 1.3 + 2.0 * p[3]],
            "thrice" => vec![1.0, 1.3 + p[3], 2.6 + 2.0 * p[3]],
            "touch" | "graze" => vec![1.0, 1.0],
            _ => vec![-1.0 - 3.0 * p[3]],
        };
        let root = a * zeros.iter().fold(0.8, |m: f64, q| m.max(*q)) * (1.05 + 1.5 * p[6]);
        let long = 2.0 * root;
        let k = long / a;
        let mut y = vec![0.0, 1.0];
        for q in &zeros { y = mul(&y, &[-q, 1.0]); }
        let peak = (1..200).map(|j| { let s = f64::from(j) / 200.0; y.iter().rev().fold(0.0, |v, c| v * s + c).abs() }).fold(0.0, f64::max);
        let mut y: Vec<f64> = y.iter().enumerate().map(|(j, c)| sign * amp / peak * c * k.powi(j as i32)).collect();
        if kind == "graze" { y[1] += sign * (0.2 + 14.0 * p[3]) * k; }
        let (d, ys) = (4, bezier(&y, 4));
        if ys.iter().map(|c| c.abs()).fold(0.0, f64::max) * z > 0.4 || long * z > 0.4 { continue; }
        let at = |t: f64| y0 + y.iter().rev().fold(0.0, |v, c| v * t + c);
        let mut ctl: Vec<_> = (0..=d).map(|j| { let t = j as f64 / d as f64; Point3::origin() + Vec3::new(long * t * z, (y0 + ys[j]) * z, 1.0 + h * (1.0 - 2.0 * t) * z) }).collect();
        let back = p[8] < 0.5;
        if back { ctl.reverse(); }
        let kv = geom_core::spline::KnotVector::clamped([vec![0.0; d + 1], vec![1.0; d + 1]].concat(), d).unwrap();
        let c = geom::Curve3::Nurbs(std::sync::Arc::new(geom::NurbsCurve3::new(kv, ctl, vec![1.0; d + 1]).unwrap()));
        let span = Span::new(&c, (0.0, 1.0));
        let (end, run) = if back { (SpanEnd::Stop, (0.5, 1.0)) } else { (SpanEnd::Start, (0.0, 0.5)) };
        let got = on_the_run(&body, (super::super::Operand::B, top), &plane, &span, (end, run), band);
        // Truth: crossings and touches of the side before the root, after the run has been 10.5 clear of it; and,
        // `apart`, one more than 12 from the end though it was never clear.
        let (mut out, mut met) = (false, f64::NAN);
        for j in 0..100_000 { let t = 0.5 * f64::from(j) / 1e5; let v = at(t).abs(); if v > 10.5 { out = true; } if out && v < 0.9 { met = t * long; break; } }
        let said = match &got {
            Ok(OnTheTrim::At(t, ..)) => { let t = if back { 1.0 - t } else { *t }; if at(t).abs() < 1.1 && t * long > 0.9 * met.min(1e300) - 30.0 { "met".into() } else { format!("MET-ELSEWHERE at {:.0}", t * long) } }
            Ok(OnTheTrim::Apart) => "APART".into(),
            Ok(OnTheTrim::Unread(w)) => format!("refused {}", format!("{w:?}").chars().take(8).collect::<String>()),
            Ok(OnTheTrim::Unstored(_)) => "unstored".into(),
            Err(_) => "refused err".into(),
        };
        println!("RUN {i} {kind} returns={} {said} | amp={amp:.1} a={a:.0} met={met:.0} root={root:.0} h={h:.2} y0={y0:.2} back={back} p3={:.2}", met.is_finite() && met < root - 12.0, p[3]);
    }); });
}
