//! A wall tangent to a cylinder along a shared rim, and a loop off it.
use geom::{Frame, NurbsSurface, Radius, Surface};
use geom_core::{Band, Point3, Tol, Vec3, spline::KnotVector};
type P = Vec<Vec<f64>>; // [deg_u][deg_v] power basis
fn mul(a: &P, b: &P) -> P {
    let mut o = vec![vec![0.0; a[0].len() + b[0].len() - 1]; a.len() + b.len() - 1];
    for (i, r) in a.iter().enumerate() { for (j, x) in r.iter().enumerate() {
        for (k, s) in b.iter().enumerate() { for (l, y) in s.iter().enumerate() { o[i + k][j + l] += x * y; } } } }
    o
}
fn add(a: &P, b: &P) -> P {
    let mut o = vec![vec![0.0; a[0].len().max(b[0].len())]; a.len().max(b.len())];
    for m in [a, b] { for (i, r) in m.iter().enumerate() { for (j, x) in r.iter().enumerate() { o[i][j] += x; } } }
    o
}
fn choose(n: usize, k: usize) -> f64 { (0..k).fold(1.0, |c, i| c * (n - i) as f64 / (i + 1) as f64) }
fn bern(a: &P, n: usize, m: usize) -> P {
    let g = |i: usize, j: usize| a.get(i).and_then(|r| r.get(j)).copied().unwrap_or(0.0);
    (0..=n).map(|i| (0..=m).map(|j| {
        let mut s = 0.0;
        for k in 0..=i { for l in 0..=j { s += choose(i, k) / choose(n, k) * choose(j, l) / choose(m, l) * g(k, l); } }
        s }).collect()).collect()
}
/// rho = 1 + k v^2 (a (u-1/2)^2 + (v-v0)^2 - r^2) (or no loop), z = zp(v).
fn wall(k: f64, a: f64, v0: f64, r: f64, z: &[f64], tilt: f64) -> Surface<f64> {
    let s2 = std::f64::consts::SQRT_2;
    let (wq, one) = (vec![vec![1.0], vec![s2 - 2.0], vec![2.0 - s2]], vec![vec![1.0]]);
    let c = vec![vec![1.0], vec![s2 - 2.0], vec![1.0 - s2]];
    let s = vec![vec![0.0], vec![s2], vec![1.0 - s2]];
    let q = add(&vec![vec![a * 0.25], vec![-a], vec![a]], &vec![vec![v0 * v0 - r * r, -2.0 * v0, 1.0]]);
    let rho = add(&one, &mul(&vec![vec![0.0, 0.0, k]], &q));
    let zz = vec![z.to_vec()];
    let (n, m) = (4, 4);
    let h: Vec<P> = [mul(&rho, &c), mul(&rho, &s), mul(&zz, &wq), wq.clone()].iter().map(|p| bern(p, n, m)).collect();
    let (st, ct) = tilt.sin_cos();
    let (mut pts, mut w) = (vec![], vec![]);
    for i in 0..=n { for j in 0..=m {
        let ww = h[3][i][j];
        let (x, y, z) = (h[0][i][j] / ww, h[1][i][j] / ww, h[2][i][j] / ww);
        pts.push(Point3::new(x, ct * y - st * z, st * y + ct * z)); w.push(ww);
    } }
    let kv = |p: usize| KnotVector::bezier(p, (0.0, 1.0)).unwrap();
    Surface::Nurbs(std::sync::Arc::new(NurbsSurface::new(kv(n), kv(m), pts, w).unwrap()))
}
fn gwall(rho: &P, zz: &P) -> Surface<f64> {
    let s2 = std::f64::consts::SQRT_2;
    let wq = vec![vec![1.0], vec![s2 - 2.0], vec![2.0 - s2]];
    let c = vec![vec![1.0], vec![s2 - 2.0], vec![1.0 - s2]];
    let s = vec![vec![0.0], vec![s2], vec![1.0 - s2]];
    let (n, m) = ((rho.len().max(zz.len())) + 1, (rho.iter().chain(zz).map(|r| r.len()).max().unwrap() - 1).max(1));
    let h: Vec<P> = [mul(rho, &c), mul(rho, &s), mul(zz, &wq), wq.clone()].iter().map(|p| bern(p, n, m)).collect();
    let (mut pts, mut w) = (vec![], vec![]);
    for i in 0..=n { for j in 0..=m {
        let ww = h[3][i][j];
        pts.push(Point3::new(h[0][i][j] / ww, h[1][i][j] / ww, h[2][i][j] / ww)); w.push(ww);
    } }
    let kv = |p: usize| KnotVector::bezier(p, (0.0, 1.0)).unwrap();
    Surface::Nurbs(std::sync::Arc::new(NurbsSurface::new(kv(n), kv(m), pts, w).unwrap()))
}
/// z = d + V s(u) v, rho = 1 + V v q, q = a (V v - vc)^2 + b (u-.48)^2 - c.
fn trap(e: f64, d: f64, loop_: bool) -> Surface<f64> {
    let g = e / 1e-6;                       // everything along v scales with eps
    let (vv, vc, hv, c) = (0.04 * g, 2.2e-4 * g, 1.5e-4 * g, 1.0);
    let (a, b) = (c / (hv * hv), c / 0.1225);
    let c = if loop_ { c } else { -c };
    let q: P = vec![vec![a * vc * vc + b * 0.16 - c, -2.0 * a * vc * vv, a * vv * vv], vec![-0.8 * b], vec![b]];
    let rho = add(&vec![vec![1.0]], &mul(&vec![vec![0.0, vv]], &q));
    let mut z = vec![vec![0.0, 0.0]; 11];
    z[0] = vec![d, 0.002 * vv]; z[10] = vec![0.0, -vv];
    gwall(&rho, &z)
}
fn main() {
    let band = Band::linear(Tol::witness()).unwrap();
    let e = band.zero();
    println!("eps {e:e}");
    let run = |name: &str, w: &Surface<f64>, span: (f64, f64), tilt: f64| {
        if let Ok(f) = std::env::var("FILTER") { if !f.split(';').any(|g| name.contains(g)) { return; } }
        let (st, ct) = tilt.sin_cos();
        let cyl = Surface::Cylinder { frame: Frame::new(Point3::new(0.0, 0.0, 0.0), Vec3::new(0.0, -st, ct), Vec3::new(1.0, 0.0, 0.0)),
            radius: Radius::fixture(1.0, Tol::witness()) };
        let t = std::time::Instant::now();
        let g = match geom_brep::loop_free_inside(&cyl, w, Some(span), band) { Ok(s) => s, Err(x) => format!("ERR {x:?}") };
        let t1 = t.elapsed().as_secs_f64();
        let t = std::time::Instant::now();
        let old = if std::env::var_os("OLD").is_none() { String::new() } else { match geom_brep::pair_section(&cyl, w, None, Some(geom_brep::SsiLane::<f64>::marched()), band) {
            Ok(geom_brep::SectionRead::Built(s)) => format!("{:?}", s.components()), Ok(_) => "elsewhere".into(), Err(x) => format!("{x:?}") } };
        println!("{name:<44} CLEARS={:<5} {t1:.3}s | {} {} | old {:.2}s {}", g.starts_with("LoopFree([])"), g.chars().take(70).collect::<String>(), g.rsplit(" ").next().unwrap_or(""), t.elapsed().as_secs_f64(), old.chars().take(90).collect::<String>());
    };
    let nums = |s: &str| s.split(' ').map(|x| x.parse().unwrap()).collect::<Vec<f64>>();
    // analysis/graze-loopfix's poses: `CASES=<file> LINE=<n>`.
    if let Ok(file) = std::env::var("CASES") {
        let line: usize = std::env::var("LINE").unwrap().parse().unwrap();
        let all = std::fs::read_to_string(file).unwrap();
        let f: Vec<&str> = all.lines().nth(line).unwrap().split('\t').collect();
        let p = nums(f[4]).chunks(3).map(|c| Point3::new(c[0], c[1], c[2])).collect();
        let w = Surface::Nurbs(std::sync::Arc::new(NurbsSurface::new(KnotVector::clamped(nums(f[2]), 5).unwrap(), KnotVector::clamped(nums(f[3]), 3).unwrap(), p, nums(f[5])).unwrap()));
        run(f[0], &w, (-1.0, 0.0), 0.0);
        return;
    }
    // The premise S': a circle standing `d` off a spline wall's inside.
    if std::env::var_os("SPRIME").is_some() {
        use geom_brep::curve_face::spline_face::{SpanCarrier, isolate, settle};
        let wall = gwall(&vec![vec![1.0]], &vec![vec![0.0, -0.5]]);
        let Surface::Nurbs(chart) = &wall else { return };
        let circle = |r: f64, z: f64| geom::Curve3::Circle(geom::Circle::new(Frame::new(Point3::new(0.0, 0.0, z), Vec3::new(0.0, 0.0, 1.0), Vec3::new(1.0, 0.0, 0.0)), geom_core::Size::fixture(r)));
        for d in [0.0, 0.5, 0.9, 2.0, 5.0, 9.0, 11.0, 20.0, 100.0] {
            for (what, c, span) in [
                ("circle alongside", circle(1.0 + d * e, -0.25), (0.3, 1.2)),
                ("circle past the row", circle(1.0, d * e), (0.3, 1.2)),
                ("line tangent at a point", { let (s, c) = 0.7f64.sin_cos(); let at = |q: f64| Point3::new((1.0 + d * e) * c - q * s, (1.0 + d * e) * s + q * c, -0.25); geom::Curve3::Line(geom::Line::chord(at(-0.3), at(0.4)).0) }, (0.0, 0.7)),
            ] {
                let t = std::time::Instant::now();
                let got = isolate(&SpanCarrier::of(&c), span, chart, band).and_then(|i| settle(&c, chart, &i, band));
                let got = match got { Ok(m) => format!("answers {} meetings", m.len()), Err(x) => format!("refuses {x:?}") };
                println!("{d:>5} eps, {what}: {} ({:.2}s)", got.chars().take(110).collect::<String>(), t.elapsed().as_secs_f64());
            }
        }
        return;
    }
    // A unit sphere's face holding its top, a wall whose row lies 0.9 eps under the
    // tangent plane and rises, dipping through the sphere in a loop.
    if std::env::var_os("SPHERE").is_some() {
        let (r, slope) = ((2.0 * 0.9 * e).sqrt(), 0.25 * 0.9 * e / (3.0 * (2.0 * 0.9 * e).sqrt()));
        let kv = |p: usize| KnotVector::bezier(p, (0.0, 1.0)).unwrap();
        let at = |x: f64, y: f64| Point3::new(x, y, 1.0 - 0.9 * e + slope * (y + 1.5 * r));
        let (y0, y1) = (-1.5 * r, 0.9);
        let wall = Surface::Nurbs(std::sync::Arc::new(NurbsSurface::new(kv(1), kv(1), vec![at(-0.7, y0), at(-0.7, y1), at(0.7, y0), at(0.7, y1)], vec![1.0; 4]).unwrap()));
        let ball = Surface::Sphere { frame: Frame::new(Point3::new(0.0, 0.0, 0.0), Vec3::new(0.0, 0.0, 1.0), Vec3::new(1.0, 0.0, 0.0)), radius: Radius::fixture(1.0, Tol::witness()) };
        println!("wall rises {:.0} eps over its length; the loop is about {r:e} in radius, about the top", slope * y1 / e);
        for (what, span) in [("top read as an end", Some((-5.0, 1.0))), ("top is no end", None)] {
            let t = std::time::Instant::now();
            println!("{what}: {} ({:.2}s)", format!("{:?}", geom_brep::loop_free_inside(&ball, &wall, span, band)).chars().take(160).collect::<String>(), t.elapsed().as_secs_f64());
        }
        return;
    }
    if std::env::var_os("R3").is_some() {
        for d in [-0.9, -0.5, 0.9] { run(&format!("trap, row {d} eps"), &trap(e, d * e, true), (-1.0, 0.0), 0.0); }
        // C's hook: up off the tangent rim, back below it at v = .2.
        for (what, v0, r) in [("hook, loop past the end", 0.05, 0.02), ("hook, loop past the end, wide", 0.1, 0.05), ("hook, loop inside", 0.3, 0.05), ("hook, loop straddles the end", 0.2, 0.05)] {
            run(what, &wall(1.0, 1.0, v0, r, &[0.0, 0.2, -1.0], 0.0), (-1.0, 0.0), 0.0);
        }
        run("into the face, loop inside", &wall(1.0, 1.0, 0.3, 0.1, &[0.0, -0.5], 0.0), (-1.0, 0.0), 0.0);
        run("into the face, small loop inside", &wall(1.0, 1.0, 0.02, 0.01, &[0.0, -0.5], 0.0), (-1.0, 0.0), 0.0);
        run("into the face as -v^2, loop inside", &wall(1.0, 1.0, 0.3, 0.1, &[0.0, 0.0, -0.5], 0.0), (-1.0, 0.0), 0.0);
        run("flange, v^2, loop off", &wall(1.0, 1.0, 0.3, 0.1, &[0.0, 0.0, 0.5], 0.0), (-1.0, 0.0), 0.0);
        // Falls so slowly that phi leaves the band inside the eps strip: no loop.
        let q: P = vec![vec![1.0, 0.0, 1.0]];
        run("falls slower than phi rises, no loop", &gwall(&q, &vec![vec![0.0, -1e-3 * e.sqrt()]]), (-1.0, 0.0), 0.0);
        run("rising, row -.9 eps", &wall(1.0, 1.0, 0.3, 0.1, &[-0.9 * e, 0.5], 0.0), (-1.0, 0.0), 0.0);
        return;
    }
    if std::env::var_os("R2").is_some() {
        let one: P = vec![vec![1.0]];
        for d in [-0.9, -0.5, 0.0, 0.9] { run(&format!("trap real loop, row {d} eps"), &trap(e, d * e, true), (-1.0, 0.0), 0.0); }
        run("trap shape, no loop, row 0", &trap(e, 0.0, false), (-1.0, 0.0), 0.0);
        run("flange z=v^2, loop off", &wall(1.0, 1.0, 0.3, 0.1, &[0.0, 0.0, 0.5], 0.0), (-1.0, 0.0), 0.0);
        run("flange z=-v^2, loop inside", &wall(1.0, 1.0, 0.3, 0.1, &[0.0, 0.0, -0.5], 0.0), (-1.0, 0.0), 0.0);
        run("cylinder carried on, z=.5v", &gwall(&one, &vec![vec![0.0, 0.5]]), (-1.0, 0.0), 0.0);
        run("cylinder folded in, z=-.5v", &gwall(&one, &vec![vec![0.0, -0.5]]), (-1.0, 0.0), 0.0);
        run("cylinder partly in, z=v(.6-u)", &gwall(&one, &vec![vec![0.0, 0.6], vec![0.0, -1.0]]), (-1.0, 0.0), 0.0);
        // touches the rim at one point (.48, 0), falls into the face past u = .6; no loop.
        let t: P = vec![vec![0.0, 0.2304, 1.0], vec![0.0, -0.96], vec![0.0, 1.0]];
        run("rim tangent at a point, wall turns in; no loop", &gwall(&add(&one, &t), &vec![vec![0.0, 0.6], vec![0.0, -1.0]]), (-1.0, 0.0), 0.0);
        for d in [-20.0, -5.0, -0.9, 0.9, 5.0] { run(&format!("rising wall, loop off, row {d} eps"), &wall(1.0, 1.0, 0.3, 0.1, &[d * e, 0.5], 0.0), (-1.0, 0.0), 0.0); }
        return;
    }
    let only = std::env::var("TILT").ok().and_then(|s| s.parse::<f64>().ok());
    for tilt in [0.0, 0.7] {
        if only.is_some_and(|o| o != tilt) { continue; }
        for (k, v0, r) in [(1.0, 0.3, 0.1), (1.0, 0.1, 0.03), (100.0, 0.02, 0.01), (1e4, 0.004, 0.002), (1e6, 0.001, 0.0005)] {
            // Down into the face: the loop is inside both.
            run(&format!("t{tilt} loop inside k{k:e} v0 {v0} r {r}"), &wall(k, 1.0, v0, r, &[0.0, -0.5], tilt), (-1.0, 0.0), tilt);
            // Up past the face: the loop is off it.
            run(&format!("t{tilt} loop off    k{k:e} v0 {v0} r {r}"), &wall(k, 1.0, v0, r, &[0.0, 0.5], tilt), (-1.0, 0.0), tilt);
        }
        // Up first, then folding back down through the rim's plane: loop at v0 = 0.6, z(0.6) < 0.
        run(&format!("t{tilt} fold: loop inside"), &wall(1.0, 1.0, 0.6, 0.1, &[0.0, 0.2, -0.5], tilt), (-1.0, 0.0), tilt);
        // The fold dips by d only at v = 1/2; the loop sits on the dip.
        for d in [0.5, 1.0, 2.0, 20.0, 1e3, 1e5] {
            let d = d * e;
            // z = v (1-v)^2 scaled? a parabola: z = 4h (v-1/2)^2 - d, zero near the rim only at v=0 if h = d.
            run(&format!("t{tilt} dip {d:e}"), &wall(1.0, 1.0, 0.5, 0.2, &[0.0, -4.0 * d, 4.0 * d], tilt), (-1.0, 0.0), tilt);
        }
        // The face's end m past the loop's top (loop z in [-0.2,-0.1]).
        for m in [-1e-2, 0.0, 0.5, 2.0, 20.0, 1e3, 1e6] {
            let m = if m < 0.0 { m } else { m * e };
            run(&format!("t{tilt} face ends {m:e} past the loop"), &wall(1.0, 1.0, 0.3, 0.1, &[0.0, -0.5], tilt), (-1.0, -0.1 + m), tilt);
        }
    }
}
