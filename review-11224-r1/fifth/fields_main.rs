use geom_core::{Band, Point3, Vec3};
fn main() {
        use geom_core::spline::KnotVector;
        let var = |k: &str, d: f64| std::env::var(k).ok().and_then(|v| v.parse::<f64>().ok()).unwrap_or(d);
        let (kind, eps, from, to) = (var("KIND", 0.0) as usize, var("EPS", 1e-6), var("S0", 0.0) as u64, var("S1", 10.0) as u64);
        for seed in from..to {
            let mut z = seed.wrapping_mul(0x9E37_79B9_7F4A_7C15) ^ 0x5555_1234;
            let mut next = || { z ^= z << 13; z ^= z >> 7; z ^= z << 17; (z >> 11) as f64 / (1u64 << 53) as f64 };
            for _ in 0..5 { next(); }
            let mut c = [[0.0f64; 8]; 8]; // c[i][j] x^i y^j
            let a = 10f64.powf(-3.0 * next()); let sh = var("AMP", 1.0);
            match kind {
                0 => { // an odd graph
                    c[0][1] = 1.0;
                    for k in [1, 3, 5, 7] { c[k][0] = 0.5 * (next() - 0.5) * 2.0 * sh; }
                }
                1 => { // a graph with no symmetry
                    c[0][1] = 1.0;
                    for k in 0..8 { c[k][0] = 0.4 * (next() - 0.5) * 2.0; }
                }
                2 => { // two branches, a hyperbola's, close
                    let gap = eps * 10f64.powf(1.0 + 4.0 * next());
                    c[0][2] = 1.0; c[2][0] = -(0.2 + next()); c[0][0] = -0.25 * gap * gap; c[1][1] = 0.3 * (next() - 0.5);
                }
                3 => { // near a cusp: y² = x³ + d
                    let d = 10f64.powf(-1.0 - 7.0 * next());
                    c[0][2] = 1.0; c[3][0] = -(0.5 + next()); c[1][0] = 0.3 * (next() - 0.5) * d.cbrt(); c[0][0] = d; 
                }
                _ => { // a random quartic
                    for i in 0..5 { for j in 0..(5 - i) { c[i][j] = 2.0 * next() - 1.0; } }
                    c[0][0] *= 0.1;
                }
            }
            let g = |x: f64, y: f64| (0..8).map(|i| (0..8).map(|j| c[i][j] * x.powi(i as i32) * y.powi(j as i32)).sum::<f64>()).sum::<f64>();
            let grad = |x: f64, y: f64| { let h = 1e-6; (((g(x + h, y) - g(x - h, y)) / (2.0 * h)).powi(2) + ((g(x, y + h) - g(x, y - h)) / (2.0 * h)).powi(2)).sqrt() };
            let deg = |f: &dyn Fn(usize) -> bool| (1..8).rev().find(|&k| f(k)).unwrap_or(1);
            let (p, q) = (deg(&|i| c[i].iter().any(|v| *v != 0.0)), deg(&|j| c.iter().any(|r| r[j] != 0.0)));
            let bin = |n: usize, k: usize| (0..k).fold(1.0, |b, i| b * (n - i) as f64 / (i + 1) as f64);
            // x = 2u − 1: x^k in u's Bernstein basis of degree n.
            let bern = |n: usize, k: usize, i: usize| -> f64 { (0..=k.min(i)).map(|m| bin(k, m) * 2f64.powi(m as i32) * (-1f64).powi((k - m) as i32) * bin(i, m) / bin(n, m)).sum() };
            let mut net = vec![];
            for i in 0..=p { for j in 0..=q {
                let h: f64 = (0..=p).map(|k| (0..=q).map(|l| c[k][l] * bern(p, k, i) * bern(q, l, j)).sum::<f64>()).sum();
                net.push(Point3::new(2.0 * i as f64 / p as f64 - 1.0, 2.0 * j as f64 / q as f64 - 1.0, a * h));
            } }
            let kv = |n: usize| KnotVector::clamped([vec![0.0; n + 1], vec![1.0; n + 1]].concat(), n).unwrap();
            let w = vec![1.0; net.len()];
            let wall = geom::NurbsSurface::new(kv(p), kv(q), net, w).unwrap();
            let plane = geom::Surface::Plane { frame: geom::Frame::new(Point3::origin(), Vec3::unit_z(), Vec3::unit_x()) };
            let dom = geom_brep::ssi::SsiDomain { center: Point3::origin(), half_extent: 3.0, extent: 1.0, floor_scale: 1.0 };
            let clock = std::time::Instant::now();
            match geom_brep::ssi::plane_nurbs_ssi(&plane, &wall, dom, Band::new(eps, 10.0 * eps).unwrap()) {
                Err(e) => println!("R1F {kind} {eps:e} {seed} a {a:.1e} refused {}", e.to_string().chars().take(140).collect::<String>().replace('\n', " ")),
                Ok(out) => {
                    let (mut off, mut spans, mut place) = (0.0f64, 0, (0.0, 0.0));
                    for b in &out.branches {
                        let net = b.net();
                        let (s, e) = b.params();
                        spans += { let mut k = net.knots_f64_interim().knots().to_vec(); k.dedup(); k.len() - 1 };
                        for k in 0..=4000 {
                            let p = net.eval(s + (e - s) * f64::from(k) / 4000.0);
                            let d = g(p.x, p.y).abs() / grad(p.x, p.y).max(1e-300);
                            if d > off { off = d; place = (p.x, p.y); }
                        }
                    }
                    println!("R1F {kind} {eps:e} {seed} a {a:.1e} ok {} branches {spans} spans off {:.4} eps at ({:.4}, {:.4}) in {:.3}", out.branches.len(), off / eps, place.0, place.1, clock.elapsed().as_secs_f64());
                }
            }
        }
    }
