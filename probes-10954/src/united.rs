//! Rings and elbows united with things, shelled, against a volume of my own quadrature.
use geom_core::{Point3, Vec3, WorkAllowance};
use probes_10954::*;
use std::f64::consts::{FRAC_PI_2, PI};
use sweep::{Revolution, test_support::finished};

const R: f64 = 0.020;
#[derive(Clone, Copy)]
struct Rod { s: [f64; 3], d: [f64; 3], r: f64, len: f64 }

/// 32-point Gauss-Legendre on [0,1] by Newton.
fn gauss(n: usize) -> Vec<(f64, f64)> {
    (1..=n).map(|i| {
        let mut x = (PI * (i as f64 - 0.25) / (n as f64 + 0.5)).cos();
        let mut dp = 1.0;
        for _ in 0..100 {
            let (mut p0, mut p1) = (1.0, x);
            for k in 2..=n { let k = k as f64; let p2 = ((2.0 * k - 1.0) * x * p1 - (k - 1.0) * p0) / k; p0 = p1; p1 = p2; }
            dp = n as f64 * (x * p1 - p0) / (x * x - 1.0);
            x -= p1 / dp;
        }
        ((1.0 + x) / 2.0, 1.0 / ((1.0 - x * x) * dp * dp))
    }).collect()
}
/// Volume of torus(R, a about y) ∩ rod, by lines along the rod.
fn shared(a: f64, rod: Rod) -> f64 {
    let d = rod.d;
    let u = { let t = if d[0].abs() < 0.8 { [1.0, 0.0, 0.0] } else { [0.0, 1.0, 0.0] };
        let c = [d[1] * t[2] - d[2] * t[1], d[2] * t[0] - d[0] * t[2], d[0] * t[1] - d[1] * t[0]];
        let n = (c[0] * c[0] + c[1] * c[1] + c[2] * c[2]).sqrt(); c.map(|x| x / n) };
    let v = [d[1] * u[2] - d[2] * u[1], d[2] * u[0] - d[0] * u[2], d[0] * u[1] - d[1] * u[0]];
    let g = gauss(40);
    let na = 160;
    let mut sum = 0.0;
    for (x, w) in &g {
        let rho = rod.r * x;
        for i in 0..na {
            let (sn, cs) = (2.0 * PI * i as f64 / na as f64).sin_cos();
            let o: Vec<f64> = (0..3).map(|k| rod.s[k] + rho * (cs * u[k] + sn * v[k])).collect();
            let f = |t: f64| { let q = [o[0] + t * d[0], o[1] + t * d[1], o[2] + t * d[2]];
                ((q[0] * q[0] + q[2] * q[2]).sqrt() - R).powi(2) + q[1] * q[1] - a * a };
            let n = 400; let h = rod.len / n as f64;
            let mut inside = 0.0; let mut last = if f(0.0) < 0.0 { Some(0.0) } else { None };
            for k in 0..n {
                let (mut lo, mut hi) = (k as f64 * h, (k + 1) as f64 * h);
                let (sl, sh) = (f(lo) < 0.0, f(hi) < 0.0);
                if sl != sh {
                    for _ in 0..60 { let m = 0.5 * (lo + hi); if (f(m) < 0.0) == sl { lo = m } else { hi = m } }
                    match last { None => last = Some(lo), Some(b) => { inside += lo - b; last = None } }
                }
            }
            if let Some(b) = last { inside += rod.len - b }
            sum += inside * rho * w * rod.r * (2.0 * PI / na as f64);
        }
    }
    sum
}
fn rod_body(q: Rod, spin: f64) -> AtRestBody<f64> {
    let still = Vec3::new(0.0, 0.0, 0.0);
    let b = sweep::test_support::prism_at(vec![p(-q.r, 0.0, 1.0), p(q.r, 0.0, 1.0)], 0.0, q.len, tol());
    let b = placed(&b, Vec3::unit_z(), spin, still);
    let axis = Vec3::new(-q.d[1], q.d[0], 0.0);
    let by = q.d[2].acos();
    let shift = Vec3::new(q.s[0], q.s[1], q.s[2]);
    if axis.norm() < 1e-12 { placed(&b, Vec3::unit_z(), 0.0, shift) } else { placed(&b, axis, by, shift) }
}
fn ring(a: f64, r: Revolution<f64>) -> AtRestBody<f64> {
    finished("ring", rev(vec![p(R - a, 0.0, 1.0), p(R + a, 0.0, 1.0)], r).unwrap(), tol())
}
fn report(label: &str, body: &AtRestBody<f64>, t: f64, open: &[FaceKey], want: Option<f64>) -> Option<AtRestBody<f64>> {
    let at = std::time::Instant::now();
    match std::panic::catch_unwind(std::panic::AssertUnwindSafe(|| topo::shell_open(body, t, open, tol(), WorkAllowance::ONE))) {
        Err(_) => { println!("{label}: PANIC"); None }
        Ok(Err(e)) => { println!("{label}: REFUSED {:.260}", format!("{e:?}")); None }
        Ok(Ok(s)) => {
            let v = volume(&s.body);
            println!("{label}: OK valid={} vol {v:.12e} want {:?} rel {:.1e} mesh {} {:.1}s", topo::validate_geometric(&s.body, tol()).is_ok(),
                want, want.map_or(f64::NAN, |w| (v - w) / w), mesh::tessellate(&s.body, 1e-4, tol()).is_ok(), at.elapsed().as_secs_f64());
            for r in records(&s.body) { println!("    {r}") }
            Some(s.body)
        }
    }
}
fn unit(d: [f64; 3]) -> [f64; 3] { let n = d.iter().map(|x| x * x).sum::<f64>().sqrt(); d.map(|x| x / n) }
fn ring_rod(label: &str, q: Rod, t: f64, spin: f64, how: &str) {
    let a = 0.005;
    let u = match united(&ring(a, Revolution::Full), &rod_body(q, spin)) { Ok(u) => u, Err(e) => { println!("{label}: UNION {e}"); return } };
    let of = |t: f64, e: f64| {
        let k = Rod { s: [0, 1, 2].map(|i| q.s[i] + q.d[i] * e), d: q.d, r: q.r - t, len: q.len - 2.0 * e };
        2.0 * PI * PI * R * (a - t).powi(2) + PI * k.r * k.r * k.len - shared(a - t, k)
    };
    let ends: Vec<FaceKey> = u.faces().map(|(k, _)| k).filter(|k| matches!(u.face_surface(*k), Ok(geom::Surface::Plane { .. }))).collect();
    let u = match how { "step" => match stepped(&u) { Ok(b) => b, Err(e) => { println!("{label}: {e:.300}"); return } }, "turnstep" => {
        let b = placed(&u, Vec3::new(0.3, 0.5, -0.8), 0.9, Vec3::new(0.003, -0.007, 0.011));
        match stepped(&b) { Ok(b) => b, Err(e) => { println!("{label}: {e:.300}"); return } } }
        "turn" => placed(&u, Vec3::new(0.3, 0.5, -0.8), 0.9, Vec3::new(0.003, -0.007, 0.011)),
        "mirror" => { let r = geom_core::Reflection::across(Point3::new(0.001, 0.002, 0.003), Vec3::new(0.2, 1.0, 0.7), tol()).unwrap();
            finished("m", topo::mirror_body(&u, &r, tol()).unwrap(), tol()) }
        _ => u };
    println!("{label} at rest:"); for r in records(&u) { println!("    {r}") }
    println!("{label} union volume rel {:.1e}", (volume(&u) - of(0.0, 0.0)) / of(0.0, 0.0));
    let w = of(0.0, 0.0) - of(t, t);
    let out = report(&format!("{label} closed"), &u, t, &[], Some(w));
    if how == "" { let w = of(0.0, 0.0) - of(t, 0.0); report(&format!("{label} open"), &u, t, &ends, Some(w)); }
    if how == "" { if let Some(o) = out { report(&format!("{label} shelled again"), &o, t / 5.0, &[], None);
        println!("{label} out to STEP and back: {:?}", stepped(&o).map(|b| (volume(&b) - w) / w)); } }
}
/// A ring (or another turned body) with something latitudinal beside a rod.
fn other(label: &str, v: Vec<(geom_core::Point2<f64>, f64)>, q: Rod, t: f64) {
    let b = match rev(v, Revolution::Full) { Ok(b) => b, Err(e) => { println!("{label}: BUILD {e}"); return } };
    let u = match united(&finished("b", b, tol()), &rod_body(q, 0.7)) { Ok(u) => u, Err(e) => { println!("{label}: UNION {e}"); return } };
    println!("{label} at rest:"); for r in records(&u) { println!("    {r}") }
    report(&format!("{label} closed"), &u, t, &[], None);
}
fn main() {
    let which = std::env::args().nth(1).unwrap_or_default();
    let x = [1.0, 0.0, 0.0];
    let spin = std::env::args().nth(2).map_or(0.7, |a| a.parse().unwrap());
    let base = Rod { s: [0.005, 0.0, 0.0], d: x, r: 0.0025, len: 0.030 };
    match which.as_str() {
        "base" => ring_rod("base", base, 0.001, 0.7, ""),
        "off" => ring_rod("off centre+height", Rod { s: [0.005, 0.0011, 0.003], ..base }, 0.001, spin, ""),
        "tilt" => ring_rod("tilted", Rod { s: [0.012, -0.012, 0.001], d: unit([0.5, 1.0, 0.1]), r: 0.0025, len: 0.030 }, 0.001, spin, ""),
        "lean" => for lean in [0.0, 0.02, 0.1, 0.3, 0.5] { for z in [0.0, 0.001] {
            let d = unit([lean, 1.0, 0.0]);
            // Its axis meets the spine's circle's point (20 mm, 0, z).
            ring_rod(&format!("lean {lean} z {z}"), Rod { s: [R - 0.013 * d[0], -0.013 * d[1], z], d, r: 0.0025, len: 0.026 }, 0.001, spin, "turn");
        } },
        "thin" => ring_rod("thin", base, 0.00005, 0.7, ""),
        "thick" => ring_rod("thick", base, 0.0022, 0.7, ""),
        "step" => ring_rod("step", base, 0.001, 0.7, "step"),
        "turnstep" => ring_rod("turnstep", base, 0.001, 0.7, "turnstep"),
        "turn" => ring_rod("turn", base, 0.001, 0.7, "turn"),
        "mirror" => ring_rod("mirror", base, 0.001, 0.7, "mirror"),
        "washer" => other("washer-split-top", vec![p(0.005, 0.0, 0.0), p(0.020, 0.0, 0.0), p(0.020, 0.008, 0.0), p(0.012, 0.008, 0.0), p(0.005, 0.008, 0.0)],
            Rod { s: [0.010, 0.004, 0.0], d: x, r: 0.002, len: 0.02 }, 0.001),
        "tube" => other("tube-split-wall", vec![p(0.005, 0.0, 0.0), p(0.020, 0.0, 0.0), p(0.020, 0.007, 0.0), p(0.020, 0.009, 0.0), p(0.005, 0.009, 0.0)],
            Rod { s: [0.010, 0.0035, 0.0], d: x, r: 0.002, len: 0.02 }, 0.001),
        "ball" => { let q = |a: f64| (a / 4.0f64).tan(); let r: f64 = 0.01;
            other("ball-split", vec![p(0.0, -r, q(FRAC_PI_2 + 0.6)), p(r * 0.6f64.cos(), r * 0.6f64.sin(), q(FRAC_PI_2 - 0.6)), p(0.0, r, 0.0)],
            Rod { s: [0.0, 0.0, 0.0], d: x, r: 0.002, len: 0.02 }, 0.001) }
        "elbow" => for turn in [-1.4, 2.0, -4.0] {
            let e = ring(0.005, Revolution::Partial(turn));
            let mid: f64 = turn / 2.0;
            // about y by the right hand: x → −z
            let d = [mid.cos(), 0.0, -mid.sin()];
            let q = Rod { s: d.map(|c| 0.005 * c), d, r: 0.0025, len: 0.030 };
            let u = match united(&e, &rod_body(q, 0.3)) { Ok(u) => u, Err(e) => { println!("elbow {turn}: UNION {e}"); continue } };
            println!("elbow {turn} rest:"); for r in records(&u) { println!("    {r}") }
            report(&format!("elbow {turn}"), &u, 0.001, &[], None);
        },
        // Two crossing pipes, natively and read back from STEP: no torus anywhere.
        "tee" => {
            let big = rod_body(Rod { s: [0.0, 0.0, -0.03], d: [0.0, 0.0, 1.0], r: 0.010, len: 0.06 }, 0.0);
            let u = united(&big, &rod_body(Rod { s: [0.0; 3], d: x, r: 0.006, len: 0.03 }, 0.0)).unwrap();
            report("tee native", &u, 0.001, &[], None);
            let back = stepped(&u).unwrap();
            report("tee from STEP", &back, 0.001, &[], None);
        }
        // One lying rod read from STEP, an end moved.
        "cap" => for (how, b) in [("native", rod_body(base, 0.0)), ("from STEP", stepped(&rod_body(base, 0.0)).unwrap())] {
            let f = b.faces().map(|(k, _)| k).find(|k| matches!(b.face_surface(*k), Ok(geom::Surface::Plane { .. }))).unwrap();
            for r in records(&b) { println!("    {r}") }
            let mut m = b.clone().into_body();
            match topo::replace_face_offset(&mut m, f, 0.002, tol(), WorkAllowance::ONE) {
                Ok(_) => { let m = finished("moved", m, tol()); println!("lying rod {how}: end moved, vol {:.9e} want {:.9e}", volume(&m), PI * 0.0025f64.powi(2) * 0.032) }
                Err(e) => println!("lying rod {how}: REFUSED {}", e.render(geom_brep::recourse::Reading::Build)),
            }
        },
        _ => println!("which?"),
    }
}
