use geom::{NurbsSurface, Surface};
use geom_brep::ssi::{self, SsiDomain};
use geom_core::{Band, Point3, Vec3, spline::KnotVector};
// arms <kind> <eps> <seed0> <seed1>: f = c * prod (x - r_i), roots within a scale g, the wall cut at x0.
fn wall(c: &[f64], x0: f64, x1: f64, turn: f64) -> (NurbsSurface<f64>, Surface<f64>, SsiDomain) {
    let p = c.len() - 1;
    let (m, w) = (x0, x1 - x0);
    let bin = |n: usize, k: usize| (0..k).fold(1.0, |b, i| b * (n - i) as f64 / (i + 1) as f64);
    let q: Vec<f64> = (0..=p).map(|j| (j..=p).map(|k| c[k] * bin(k, j) * m.powi((k - j) as i32)).sum::<f64>() * w.powi(j as i32)).collect();
    let b: Vec<f64> = (0..=p).map(|i| (0..=i).map(|j| bin(i, j) / bin(p, j) * q[j]).sum()).collect();
    let axis = Vec3::new(0.3, 0.5, 0.8) * (1.0 / 0.98f64.sqrt());
    let rot = |v: Vec3<f64>| { let (s, k) = turn.sin_cos(); v * k + axis.cross(v) * s + axis * (axis.dot(v) * (1.0 - k)) };
    let place = |x: f64, y: f64, z: f64| if turn == 0.0 { Point3::new(x, y, z) } else { Point3::new(1.7, -2.3, 0.9) + rot(Vec3::new(x, y, z)) };
    let ku = KnotVector::clamped([vec![0.0; p + 1], vec![1.0; p + 1]].concat(), p).unwrap();
    let kv = KnotVector::clamped(vec![0.0, 0.0, 1.0, 1.0], 1).unwrap();
    let mut net = vec![];
    for i in 0..=p { for j in 0..2 { net.push(place(x0 + w * i as f64 / p as f64, j as f64 - b[i], j as f64)); } }
    let wall = NurbsSurface::new(ku, kv, net, vec![1.0; 2 * (p + 1)]).unwrap();
    let r = |v: Vec3<f64>| if turn == 0.0 { v } else { rot(v) };
    let plane = Surface::Plane { frame: geom::Frame::new(place(0.0, 0.0, 0.5), r(Vec3::new(0.0, 1.0, 0.0)), r(Vec3::new(1.0, 0.0, 0.0))) };
    (wall, plane, SsiDomain { center: place(0.0, 0.0, 0.5), half_extent: 3.0, extent: 1.0, floor_scale: 1.0 })
}
fn main() {
    let a: Vec<String> = std::env::args().skip(1).collect();
    let (kind, eps): (usize, f64) = (a[0].parse().unwrap(), a[1].parse().unwrap());
    let mut tally = std::collections::BTreeMap::<String, usize>::new();
    for seed in a[2].parse::<u64>().unwrap()..a[3].parse().unwrap() {
        let mut z = seed.wrapping_mul(0x9E37_79B9_7F4A_7C15) ^ 0x5555_1234;
        let mut next = || { z ^= z << 13; z ^= z >> 7; z ^= z << 17; (z >> 11) as f64 / (1u64 << 53) as f64 };
        for _ in 0..5 { next(); }
        // kind 0: two roots; 1: four; 2: three; 3: none (a skim), 4: a double root lifted by rounding, turned
        let n = [2, 4, 3, 2, 2, 2, 2, 2, 2, 2][kind];
        let lead = if kind >= 5 { 10f64.powf(-1.5 + 3.0 * next()) } else { [8.0, 100.0, 30.0, 8.0, 8.0][kind] * (0.6 + next()) };
        // The scale whose dip is a share of eps.
        let g = (eps * 10f64.powf(-2.5 + 2.6 * next()) * 4.0 / lead).powf(1.0 / n as f64);
        let mut roots: Vec<f64> = (0..n).map(|_| g * (next() - 0.5) * 2.0).collect();
        roots.sort_by(f64::total_cmp);
        let lift = if kind == 3 { eps * next() * 0.9 } else { 0.0 };
        if kind == 3 || kind == 4 { let m = 0.5 * (roots[0] + roots[1]); roots = vec![m, m]; }
        let mut c = vec![lead];
        for r in &roots { let mut d = vec![0.0; c.len() + 1]; for (k, v) in c.iter().enumerate() { d[k + 1] += v; d[k] -= r * v; } c = d; }
        c[0] += lift;
        let f = |x: f64| lead * roots.iter().map(|r| x - r).product::<f64>() + lift;
        let turn = if kind == 4 || next() < 0.3 { 6.0 * next() } else { 0.0 };
        let x0 = if next() < 0.5 { -0.5 } else { roots[0] - g * 2.0 * next() * next() };
        let x0 = if kind >= 5 { let d = roots[1] - roots[0]; let h = eps * next() * 0.95; roots[0] - 0.5 * ((d * d + 4.0 * h / lead).sqrt() - d) } else { x0 };
        // 7, 8: the wall's side within eps of the first crossing (8 mirrored); 9: both sides cut within eps, one run throughout.
        let x0 = if kind == 7 || kind == 8 { roots[0] + eps * [0.0, 0.5, -0.5, 0.95, -0.95][(seed % 5) as usize] } else { x0 };
        let xhi = if kind == 9 { let d = roots[1] - roots[0]; let h = eps * next() * 0.95; roots[1] + 0.5 * ((d * d + 4.0 * h / lead).sqrt() - d) } else { 0.5 };
        let mir = kind == 6 || kind == 8;
        let (cc, lo, hi) = if mir { (c.iter().enumerate().map(|(k, v)| if k % 2 == 1 { -v } else { *v }).collect::<Vec<_>>(), -0.5, -x0) } else { (c.clone(), x0, xhi) };
        if std::env::var("POSE").is_ok() { println!("  POSE lead {lead:?} c {cc:?} x [{lo:?}, {hi:?}] turn {turn:?} least f {:.2e}", f(0.5 * (roots[0] + roots[1]))); }
        let (wall, plane, dom) = wall(&cc, lo, hi, turn);
        let band = Band::new(eps, 10.0 * eps).unwrap();
        // The gaps the locus leaves the wall over.
        let gaps: Vec<(f64, f64)> = if kind == 3 || kind == 4 { vec![] } else { roots.windows(2).filter(|w| f(0.5 * (w[0] + w[1])) < 0.0).map(|w| (w[0], w[1])).collect() };
        let key = match ssi::plane_nurbs_ssi(&plane, &wall, dom, band) {
            Err(e) => { let e = e.to_string(); if e.contains("joins two arcs") || e.contains("passes along a side of the wall between") { "refused joins-arms".to_owned() } else { format!("refused {}", e.chars().filter(|c| !c.is_ascii_digit()).take(70).collect::<String>()) } }
            Ok(out) => {
                let mut wrong = String::new();
                for br in &out.branches {
                    let pc = br.pcurve_b.as_ref().unwrap();
                    let x = |t: f64| { let q = lo + (hi - lo) * pc.eval(t).x; if mir { -q } else { q } };
                    let (s, e) = (x(br.params().0), x(br.params().1));
                    let (s, e, m) = (s.min(e), s.max(e), if s < e { "left" } else { "right" });
                    for w in &gaps {
                        let held = e.min(w.1) - s.max(w.0);
                        if held > 3.0 * eps && s < w.1 && e > w.0 {
                            let beyond = (s < w.0 - 3.0 * eps, e > w.1 + 3.0 * eps);
                            wrong += &format!(" [{s:+.3e}, {e:+.3e}] from {m} over gap ({:+.3e}, {:+.3e}) beyond {beyond:?} f(s) {:.1e};", w.0, w.1, f(s));
                        }
                    }
                }
                if wrong.is_empty() { { if std::env::var("BND").is_ok() { println!("  BND {seed} b {} {}", out.branches.len(), format!("{:?}", out.boundary).chars().take(260).collect::<String>()); } format!("ok {} branches", out.branches.len()) } } else { println!("  WRONG kind {kind} seed {seed} roots {roots:?} x0 {x0:+.3e} turn {turn:.2} n {}:{wrong}", out.branches.len()); "WRONG".to_owned() }
            }
        };
        if key.starts_with("refused joins") && std::env::var("SHOW").is_ok() { println!("  JOINS kind {kind} seed {seed} roots {roots:?} x0 {x0:+.3e} turn {turn:.2} lift {lift:.2e}"); }
        println!("SEED {kind} {eps:e} {seed} {}", key.replace(' ', "_"));
        *tally.entry(key).or_default() += 1;
    }
    for (k, n) in tally { println!("{n:5} {k}"); }
}
