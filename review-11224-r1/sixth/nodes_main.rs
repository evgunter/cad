use geom::{Frame, NurbsSurface, Surface};
use geom_brep::{pair_section, ExtentBall, SectionRead, SsiLane};
use geom_core::{Tol, Band, Point3, Vec3, spline::KnotVector};
fn main() {
    let var = |k: &str, d: f64| std::env::var(k).ok().and_then(|v| v.parse::<f64>().ok()).unwrap_or(d);
    let (kind, eps, from, to) = (var("KIND", 5.0) as usize, var("EPS", 1e-6), var("S0", 0.0) as u64, var("S1", 10.0) as u64);
    let show = std::env::var("SHOW").is_ok();
    for seed in from..to {
        let mut z = seed.wrapping_mul(0x9E37_79B9_7F4A_7C15) ^ 0x5555_1234;
        let mut next = || { z ^= z << 13; z ^= z >> 7; z ^= z << 17; (z >> 11) as f64 / (1u64 << 53) as f64 };
        for _ in 0..5 { next(); }
        let band = Band::new(eps, 10.0 * eps).unwrap();
        let clock = std::time::Instant::now();
        let mut what = String::new();
        let mut node = Point3::origin();
        let (out, off): (_, Box<dyn Fn(Point3<f64>) -> f64>) = if kind < 8 {
            let a = 10f64.powf(-1.5 * next());
            // Branches y = p1(x) and y = p2(x) through the node; or y² = x² q(x).
            let mut poly = |k: usize| -> Vec<f64> {
                let s = 2.0 * next() - 1.0;
                match k {
                    5 => { let c = 10f64.powf(var("C", 0.3) + 0.9 * next() - 0.6); vec![0.0, s, c * (if next() < 0.5 { -1.0 } else { 1.0 })] }
                    6 => { let c = 10f64.powf(var("C", 0.3) * next()); vec![0.0, s, c * (next() - 0.5), c * c * (next() - 0.5), c * c * c * 0.3 * (next() - 0.5)] }
                    _ => vec![],
                }
            };
            let mut c = vec![[0.0f64; 3]; 13];
            if kind < 7 {
                let (p, q) = (poly(kind), poly(if next2(seed) { kind } else { 9 }));
                let q = if q.is_empty() { vec![0.0, -2.0 * p[1].signum()] } else { q };
                c[0][2] = 1.0;
                for (i, v) in p.iter().enumerate() { c[i][1] -= v; for (j, w) in q.iter().enumerate() { c[i + j][0] += v * w; } }
                for (i, v) in q.iter().enumerate() { c[i][1] -= v; }
                what = format!("p {p:.3?} q {q:.3?}");
            } else {
                // y² = s² x² (1 − x/m), a loop from the node to x = m and back.
                let (s, m) = (0.3 + 2.0 * next(), 10f64.powf(-1.6 * next()) * 0.6);
                c[0][2] = 1.0; c[2][0] = -s * s; c[3][0] = s * s / m;
                what = format!("loop slope {s:.3} to {m:.4}");
            }
            let n = (1..13).rev().find(|&k| c[k].iter().any(|v| *v != 0.0)).unwrap();
            what += &format!(" a {a:.2e}");
            let gg = c.clone();
            let g = move |x: f64, y: f64| gg.iter().enumerate().map(|(i, r)| x.powi(i as i32) * (r[0] + y * (r[1] + y * r[2]))).sum::<f64>();
            let bin = |n: usize, k: usize| (0..k).fold(1.0, |b, i| b * (n - i) as f64 / (i + 1) as f64);
            let bern = |n: usize, k: usize, i: usize| -> f64 { (0..=k.min(i)).map(|m| bin(k, m) * 2f64.powi(m as i32) * (-1f64).powi((k - m) as i32) * bin(i, m) / bin(n, m)).sum() };
            let mut net = vec![];
            for i in 0..=n { for j in 0..=2 {
                let h: f64 = (0..=n).map(|k| (0..=2).map(|l| c[k][l] * bern(n, k, i) * bern(2, l, j)).sum::<f64>()).sum();
                net.push(Point3::new(2.0 * i as f64 / n as f64 - 1.0, j as f64 - 1.0, a * h));
            } }
            let kv = |n: usize| KnotVector::clamped([vec![0.0; n + 1], vec![1.0; n + 1]].concat(), n).unwrap();
            let w = vec![1.0; net.len()];
            let wall = NurbsSurface::new(kv(n), kv(2), net, w).unwrap();
            let plane = Surface::Plane { frame: Frame::new(Point3::origin(), Vec3::unit_z(), Vec3::unit_x()) };
            (go(&plane, &Surface::Nurbs(std::sync::Arc::new(wall)), None, band), Box::new(move |p: Point3<f64>| {
                let h = 1e-6;
                let d = ((g(p.x + h, p.y) - g(p.x - h, p.y)) / (2.0 * h)).hypot((g(p.x, p.y + h) - g(p.x, p.y - h)) / (2.0 * h));
                g(p.x, p.y).abs() / d.max(1e-300)
            }))
        } else {
            // A rod touching a cone from inside, its axis turned by `turn` in the tangent plane; 9: the partner a larger rod.
            let tol = Tol::witness();
            let r = 10f64.powf(-1.7 * next()) * 0.5;
            let half = 0.15 + 0.9 * next();
            let turn = if seed % 2 == 0 { 0.0 } else { 1.2 * (next() - 0.5) };
            let down = 0.5 + 1.5 * next();
            let rad = |r| geom::Radius::fixture(r, tol);
            let apex = Point3::new(0.0, 2.0, 0.0);
            let along = Vec3::new(half.sin(), -half.cos(), 0.0);
            let normal = Vec3::new(half.cos(), half.sin(), 0.0);
            let (sn, cn) = (half.sin(), half.cos());
            let at = apex + along * (down / cn);
            let axis = Vec3::unit_z() * turn.cos() + along * turn.sin();
            let c = at - normal * r;
            what = format!("cone {half:.3} rod {r:.4} turn {turn:.3} down {down:.3}");
            let cone = Surface::Cone(geom::Cone::at_apex(Frame::new(apex, -Vec3::unit_y(), Vec3::unit_x()), geom::ConeSlope::fixture_half_angle(half)));
            let rod = Surface::Cylinder { frame: Frame::new(c, axis, normal), radius: rad(r) };
            let region = ExtentBall::fixture(at, if seed % 4 < 2 { 0.5 * down } else { 3.0 * r.min(0.3 * down) });
            let out = if seed % 5 < 3 { go(&cone, &rod, Some(region), band) } else { go(&rod, &cone, Some(region), band) };
            type S = Box<dyn Fn(Point3<f64>) -> f64>;
            let f1: S = Box::new(move |p| { let v = p - apex; v.x.hypot(v.z) * cn + v.y * sn });
            let f2: S = Box::new(move |p| { let v = p - c; (v - axis * v.dot(axis)).norm() - r });
            node = at;
            if show { println!("POSE half {half:?} r {r:?} turn {turn:?} down {down:?} seed%4 {} seed%5 {}", seed % 4, seed % 5); }
            (out, Box::new(move |p: Point3<f64>| {
                let h = 1e-6;
                let gr = |f: &S| { let e = |v: Vec3<f64>| (f(p + v * h) - f(p - v * h)) / (2.0 * h); Vec3::new(e(Vec3::unit_x()), e(Vec3::unit_y()), e(Vec3::unit_z())) };
                let (a, b, u, v) = (f1(p), f2(p), gr(&f1), gr(&f2));
                let k = u.cross(v);
                // The least step to both planes.
                ((v.cross(k) * a + k.cross(u) * b) * (1.0 / k.dot(k).max(1e-300))).norm()
            }))
        };
        match out {
            Err(e) => println!("R1F {kind} {eps:e} {seed} {what} refused {}", e.chars().take(150).collect::<String>().replace('\n', " ")),
            Ok(out) => {
                let mut worst = (0.0f64, 0, 0.0, Point3::origin());
                let mut all = vec![];
                for (i, b) in out.iter().enumerate() {
                    let (net, (s, e)) = (&b.0, b.1);
                    let mut top = (0.0f64, 0.0);
                    let mut read = |t: f64| {
                        let p = net.eval(s + (e - s) * t);
                        if (p - node).norm() < 30.0 * eps { return; }
                        let d = off(p);
                        if d > top.0 { top = (d, t); }
                        if d > worst.0 { worst = (d, i, t, p); }
                    };
                    for k in 0..=3000 { read(f64::from(k) / 3000.0); }
                    for k in 0..400 { let t = 10f64.powf(-5.0 * f64::from(k) / 400.0) * 0.5; read(t); read(1.0 - t); }
                    all.push(format!("{:.3}@{:.4}", top.0 / eps, top.1));
                }
                println!("R1F {kind} {eps:e} {seed} {what} ok {} branches off {:.4} eps b{} t {:.5} at ({:.5}, {:.5}, {:.5}) from node {:.3e} each {} in {:.2}", out.len(), worst.0 / eps, worst.1, worst.2, worst.3.x, worst.3.y, worst.3.z, (worst.3 - node).norm(), all.join(" "), clock.elapsed().as_secs_f64());
                if show { println!("{:?}", out.iter().map(|b| b.1).collect::<Vec<_>>()); }
            }
        }
    }
}
fn next2(seed: u64) -> bool { seed % 3 != 0 }

type Arcs = Vec<(geom::Curve3<f64>, (f64, f64))>;
fn go(a: &Surface<f64>, b: &Surface<f64>, region: Option<ExtentBall<f64>>, band: Band) -> Result<Arcs, String> {
    match pair_section(a, b, region, Some(SsiLane::marched()), band) {
        Err(e) => Err(format!("section {e}")),
        Ok(SectionRead::Built(s)) => match s.carry(Some(SsiLane::marched()), band) {
            Err(e) => Err(format!("carry {e:?}")),
            Ok(c) => { if c.nodes().is_empty() { return Err("no node".into()); } Ok(c.components().iter().filter(|c| matches!(c.carrier().curve(), geom::Curve3::Nurbs(_))).map(|c| (c.carrier().curve().clone(), c.span())).collect()) }
        },
        Ok(_) => Err("not built".into()),
    }
}
