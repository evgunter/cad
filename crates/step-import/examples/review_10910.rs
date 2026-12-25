//! Review probe for PR 10910: leaned bodies against their shear twins,
//! compared vertex by vertex and edge by edge, through chains of cuts.
#![allow(clippy::all, clippy::unwrap_used, clippy::expect_used, clippy::panic, missing_docs)]
use geom_core::{Interval, Point2, Point3, Tol, Vec3, Decide};
use profile::{Profile, SketchPlane, test_support::bulge_loop};
use sweep::test_support::shear::{HalfSpace, Shear, twins};
use topo::AtRestBody;
use topo::splitting::split;
use std::collections::BTreeMap;

struct Rng(u64);
impl Rng {
    fn u(&mut self) -> f64 { self.0 ^= self.0 << 13; self.0 ^= self.0 >> 7; self.0 ^= self.0 << 17; (self.0 >> 11) as f64 / (1u64 << 53) as f64 }
    fn r(&mut self, a: f64, b: f64) -> f64 { a + (b - a) * self.u() }
    fn n(&mut self, k: usize) -> usize { (self.u() * k as f64) as usize % k }
}
type L = Vec<(f64, f64, f64)>;
fn profile_of<T: Decide>(loops: &[L], tol: Tol) -> profile::ValidatedProfile<T> {
    let l = loops.iter().map(|lp| bulge_loop(lp.iter().map(|&(x, y, b)| (Point2::new(T::from_f64(x), T::from_f64(y)), T::from_f64(b))).collect())).collect();
    Profile::new(SketchPlane::xy(), l).validate(tol).unwrap()
}
fn shapes() -> Vec<(&'static str, Vec<L>)> {
    let q = std::f64::consts::SQRT_2 - 1.0;
    vec![
        ("disc", vec![vec![(1.0, 0.0, 1.0), (-1.0, 0.0, 1.0)]]),
        ("disc-turned", vec![vec![(0.6, 0.8, 1.0), (-0.6, -0.8, 1.0)]]),
        ("disc-3", vec![{ let p = |a: f64| (a.cos(), a.sin(), (1.0f64/6.0*std::f64::consts::PI).tan()); vec![p(0.3), p(0.3 + 2.0*std::f64::consts::PI/3.0), p(0.3 + 4.0*std::f64::consts::PI/3.0)] }]),
        ("obround", vec![vec![(-1.0, -0.5, 0.0), (1.0, -0.5, 1.0), (1.0, 0.5, 0.0), (-1.0, 0.5, 1.0)]]),
        ("ring", vec![vec![(1.0, 0.0, 1.0), (-1.0, 0.0, 1.0)], vec![(0.7, 0.1, 1.0), (-0.5, 0.1, 1.0)]]),
        ("concave", vec![vec![(0.0, 0.0, 0.0), (3.0, 0.0, 0.0), (3.0, 2.0, 0.0), (2.5, 2.0, -0.8), (0.5, 2.0, 0.0), (0.0, 2.0, 0.0)]]),
        ("lune", vec![vec![(1.0, 0.0, 1.0), (-1.0, 0.0, -0.4)]]),
        ("rounded-bored", vec![vec![(-1.0, -2.0, 0.0), (1.95, -2.0, q), (2.0, -1.95, 0.0), (2.0, 1.0, q), (1.0, 2.0, 0.0), (-1.95, 2.0, q), (-2.0, 1.95, 0.0), (-2.0, -1.0, q)], vec![(0.6, 0.1, 1.0), (-0.6, 0.1, 1.0)]]),
        ("wavy", vec![vec![(0.0, 0.0, 0.0), (4.0, 0.0, 0.0), (4.0, 2.0, 0.5), (3.0, 2.0, -0.5), (2.0, 2.0, 0.5), (1.0, 2.0, -0.5), (0.0, 2.0, 0.0)]]),
    ]
}
/// Compares `a` (leaned) with `b` (upright) under `s`. Returns the faults.
fn compare(a: &AtRestBody<f64>, b: &AtRestBody<f64>, s: &Shear, slack: f64, tol: Tol) -> Vec<String> {
    let mut out = vec![];
    let ca = (a.faces().count(), a.edges().count(), a.vertices().count());
    let cb = (b.faces().count(), b.edges().count(), b.vertices().count());
    if ca != cb { out.push(format!("COUNTS {ca:?} {cb:?}")); }
    let kinds = |x: &AtRestBody<f64>| { let mut m = BTreeMap::new(); for (f, d) in x.faces() { let k = format!("{:?}", x.face_surface(f).unwrap().kind()).replace("Elliptic", ""); *m.entry((k, d.rings.len())).or_insert(0) += 1; } m };
    if kinds(a) != kinds(b) { out.push(format!("KINDS {:?} {:?}", kinds(a), kinds(b))); }
    let vb: Vec<Point3<f64>> = b.vertex_points().map(|x| x.1).collect();
    for (_, p) in a.vertex_points() {
        let q = s.point(p);
        let d = vb.iter().map(|&r| (r - q).norm()).fold(f64::MAX, f64::min);
        if d > slack { out.push(format!("VERTEX off by {d:e}")); }
    }
    // Edge samples: each leaned edge maps onto some twin edge whole.
    let samples = |x: &AtRestBody<f64>, n: usize| -> Vec<(String, Vec<Point3<f64>>)> { x.edge_views().map(|e| { let c = e.certified().unwrap(); let (t0, t1) = c.params(); (format!("{:?}", c.carrier().kind()), (0..=n).map(|i| c.carrier().eval(t0 + (t1 - t0) * i as f64 / n as f64)).collect()) }).collect() };
    let dense = samples(b, 160);
    let seg = |p: Point3<f64>, a: Point3<f64>, b: Point3<f64>| { let d = b - a; let l = d.norm_squared(); let t = if l > 0.0 { ((p - a).dot(d) / l).clamp(0.0, 1.0) } else { 0.0 }; (p - (a + d * t)).norm() };
    let mut used = vec![0; dense.len()];
    for (k, pts) in samples(a, 7) {
        let best = dense.iter().enumerate().map(|(i, (_, d))| (i, pts.iter().map(|&p| { let p = s.point(p); d.windows(2).map(|w| seg(p, w[0], w[1])).fold(f64::MAX, f64::min) }).fold(0.0, f64::max))).fold((0, f64::MAX), |m, x| if x.1 < m.1 { x } else { m });
        let len: f64 = dense[best.0].1.windows(2).map(|w| (w[1] - w[0]).norm()).sum();
        if best.1 > slack + 2e-3 * len { out.push(format!("EDGE {k} off by {:e} (len {len:e})", best.1)); }
        used[best.0] += 1;
    }
    let (ma, mb) = (topo::mass_properties(a, tol, topo::test_support::pinned_resolution(tol)), topo::mass_properties(b, tol, topo::test_support::pinned_resolution(tol)));
    match (ma, mb) {
        (Ok(x), Ok(y)) => { let (va, vb) = (&x, &y); let (p, q) = (format!("{va:?}"), format!("{vb:?}")); let _ = (p, q);
            let (x, y) = (x.enclosure, y.enclosure);
            let _ = (x, y); }
        (x, y) => if x.is_ok() != y.is_ok() { out.push(format!("MASS {} {}", x.is_ok(), y.is_ok())) },
    }
    let v = |x: &AtRestBody<f64>| std::panic::catch_unwind(std::panic::AssertUnwindSafe(|| topo::test_support::pinned_volume("probe", x, tol)));
    if let (Ok(x), Ok(y)) = (v(a), v(b)) { if (x.volume - y.volume).abs() > x.volume_pad + y.volume_pad + slack * 100.0 { out.push(format!("VOLUME {} {}", x.volume, y.volume)); } }
    for (w, x) in [("leaned", a), ("upright", b)] { if let Err(e) = topo::validate_pseudomanifold(x, x.records(), tol) { out.push(format!("CENSUS {w} {}", short(&format!("{e:?}")))); } }
    out
}
fn short(s: &str) -> String { s.chars().take(230).collect() }
fn key(s: &str) -> String { let mut k = String::new(); let mut depth = 0; for c in s.chars() { match c { '0'..='9' | '.' | '-' => {} '{' => { depth += 1; if depth > 2 { break } k.push(c) } _ => k.push(c) } if k.len() > 90 { break } } k }

fn main() {
    let a: Vec<String> = std::env::args().collect();
    let (mode, seed, secs) = (a[1].as_str(), a[2].parse::<u64>().unwrap(), a[3].parse::<u64>().unwrap());
    let tol = Tol::witness();
    let until = std::time::Instant::now() + std::time::Duration::from_secs(secs);
    std::panic::set_hook(Box::new(|_| {}));
    let mut tally: BTreeMap<String, (usize, String)> = BTreeMap::new();
    let mut note = |k: String, w: String| { let e = tally.entry(k).or_insert((0, w)); e.0 += 1; };
    let mut rng = Rng(seed.wrapping_mul(0x9E3779B97F4A7C15) | 1);
    for _ in 0..8 { rng.u(); }
    match mode {
        "twin" => {
            let all = shapes();
            while std::time::Instant::now() < until {
                let (name, loops) = &all[rng.n(all.len())];
                let z = rng.r(0.5, 2.5);
                let m = z * [0.01, 0.3, 1.0, 3.0, 10.0, 20.0][rng.n(6)];
                let az = rng.r(0.0, 6.283);
                let v = [m * az.cos(), m * az.sin(), z];
                let s = Shear::uprighting(v);
                let t = std::panic::catch_unwind(|| twins::<f64>(&profile_of(loops, tol), v, tol));
                let Ok([l, u]) = t else { note("BUILD".into(), format!("{name} {v:?}")); continue };
                if name == &"ring" { if let Err(e) = topo::validate_pseudomanifold(&*l, l.records(), tol) { note("UNCUT leaned ring fails the census".into(), format!("{v:?} {}", short(&format!("{e:?}")))); } else { note("uncut ring passes the census".into(), String::new()); } }
                let mut parts: Vec<(AtRestBody<f64>, AtRestBody<f64>)> = vec![((*l).clone(), (*u).clone())];
                let mut trail = format!("{name} v={v:?}");
                for depth in 0..3 {
                    let k = rng.n(parts.len());
                    let (l, u) = parts.swap_remove(k);
                    let ps: Vec<Point3<f64>> = u.vertex_points().map(|x| x.1).collect();
                    // An upright plane through two or three points of the body, or off them.
                    let p = |rng: &mut Rng| { let (a, b, t) = (ps[rng.n(ps.len())], ps[rng.n(ps.len())], rng.u()); a + (b - a) * t };
                    let o = if rng.n(4) == 0 { ps[rng.n(ps.len())] } else { p(&mut rng) };
                    let n = match rng.n(6) {
                        0 => Vec3::new(0.0, 0.0, 1.0),
                        1 => { let a = rng.r(0.0, 6.283); Vec3::new(a.cos(), a.sin(), 0.0) }
                        2 => { let d = ps[rng.n(ps.len())] - o; let e = Vec3::new(rng.r(-1.0, 1.0), rng.r(-1.0, 1.0), rng.r(-1.0, 1.0)); let c = d.cross(e); if c.norm() < 1e-3 { Vec3::new(0.1, 0.0, 1.0) } else { c * (1.0 / c.norm()) } }
                        3 => Vec3::new(rng.r(-0.2, 0.2), rng.r(-0.2, 0.2), 1.0),
                        _ => Vec3::new(rng.r(-1.0, 1.0), rng.r(-1.0, 1.0), rng.r(-1.0, 1.0)),
                    };
                    // The leaned plane whose shear is this one: undo `Shear::plane`.
                    let (lx, ly) = (v[0] / v[2], v[1] / v[2]);
                    let back = HalfSpace { origin: Point3::new(o.x + lx * o.z, o.y + ly * o.z, o.z), normal: Vec3::new(n.x, n.y, n.z - n.x * lx - n.y * ly) };
                    trail += &format!(" | o={o:?} n={n:?}");
                    let up = s.plane(&back);
                    let run = |b: &AtRestBody<f64>, h: &HalfSpace| std::panic::catch_unwind(std::panic::AssertUnwindSafe(|| split(b, &h.split_plane(tol), tol)));
                    let (x, y) = (run(&l, &back), run(&u, &up));
                    let (x, y) = match (x, y) {
                        (Err(e), y) => { note(format!("PANIC leaned (upright {})", match y { Ok(Ok(_)) => "ok", Ok(Err(_)) => "err", Err(_) => "PANIC" }), format!("{trail} {:?}", e.downcast_ref::<String>().map(|s| short(s)))); break }
                        (_, Err(_)) => { note("PANIC upright only".into(), trail.clone()); break }
                        (Ok(x), Ok(y)) => (x, y),
                    };
                    match (x, y) {
                        (Ok(x), Ok(y)) => {
                            for (side, x, y) in [("above", &x.above, &y.above), ("below", &x.below, &y.below)] {
                                match (x.body(), y.body()) {
                                    (Some(x), Some(y)) => {
                                        let slack = tol.eps() * 200.0 * (1.0 + (m / z)) + 1e-9;
                                        let f = compare(x, y, &s, slack, tol);
                                        if f.is_empty() { note(format!("same (depth {depth})"), String::new()); parts.push((x.clone(), y.clone())); }
                                        else { note(format!("DIFFER {}", f[0].split(' ').next().unwrap()), format!("{trail} {side}: {f:?}")); }
                                    }
                                    (None, None) => note("both empty".into(), String::new()),
                                    _ => note("DIFFER EMPTY".into(), format!("{trail} {side}")),
                                }
                            }
                        }
                        (Err(x), Err(y)) => { let (x, y) = (key(&format!("{x:?}")), key(&format!("{y:?}"))); note(if x == y { "both refuse alike".into() } else { format!("both refuse: {x} / {y}") }, trail.clone()); break }
                        (Err(x), Ok(_)) => { let x = format!("{x:?}"); note(format!("LEANED REFUSES {}", key(&x)), format!("{trail} {}", short(&x))); break }
                        (Ok(_), Err(y)) => { let y = format!("{y:?}"); note(format!("upright refuses {}", key(&y)), format!("{trail} {}", short(&y))); break }
                    }
                    if parts.is_empty() { break }
                }
            }
        }
        "hole" => {
            use step_import::{ImportOptions, StepImport, import_step};
            let get = |f: &str| match import_step(&std::fs::read_to_string(format!("{}/tests/fixtures/elliptic-wall/{f}.stp", env!("CARGO_MANIFEST_DIR"))).unwrap(), &ImportOptions::default(), tol).unwrap() { StepImport::Solid { body, .. } => body, _ => panic!() };
            let pairs: Vec<(&str, AtRestBody<f64>, AtRestBody<f64>)> = ["pocketed_post", "bore", "plug_past", "slot", "void_tangent", "plug_flush"].iter().filter_map(|f| { let g = std::panic::catch_unwind(|| (get(&format!("{f}_oval")), get(&format!("{f}_round")))); match g { Ok((o, r)) => Some((*f, o, r)), Err(_) => { eprintln!("no import {f}"); None } } }).collect();
            for (f, o, r) in &pairs { let v = |b: &AtRestBody<f64>| topo::test_support::pinned_volume("x", b, tol).volume; eprintln!("{f} {} {} rings {:?}", v(o), v(r), o.faces().map(|(k, d)| (format!("{:?}", o.face_surface(k).unwrap().kind()), d.rings.len())).filter(|x| x.1 > 0).collect::<Vec<_>>()); }
            while std::time::Instant::now() < until {
                let (f, oval, round) = &pairs[if rng.n(3) > 0 { 0 } else { rng.n(pairs.len()) }];
                let ps: Vec<Point3<f64>> = oval.vertex_points().map(|x| x.1).collect();
                let (a, b, t) = (ps[rng.n(ps.len())], ps[rng.n(ps.len())], rng.u());
                let o = a + (b - a) * t;
                let n = match rng.n(5) { 0 => Vec3::new(0.0, 0.0, 1.0), 1 => { let a = rng.r(0.0, 6.283); Vec3::new(a.cos(), a.sin(), 0.0) } 2 => Vec3::new(rng.r(-0.3, 0.3), rng.r(-0.3, 0.3), 1.0), _ => Vec3::new(rng.r(-1.0, 1.0), rng.r(-1.0, 1.0), rng.r(-1.0, 1.0)) };
                // The oval is the round one stretched by 1.5 in x.
                let k = topo::test_support::pinned_volume("x", oval, tol).volume / topo::test_support::pinned_volume("x", round, tol).volume;
                let (h, g) = (HalfSpace { origin: o, normal: n }, HalfSpace { origin: Point3::new(o.x / 1.5, o.y, o.z), normal: Vec3::new(n.x * 1.5, n.y, n.z) });
                let run = |b: &AtRestBody<f64>, h: &HalfSpace| std::panic::catch_unwind(std::panic::AssertUnwindSafe(|| split(b, &h.split_plane(tol), tol)));
                let w = format!("{f} o={o:?} n={n:?}");
                match (run(oval, &h), run(round, &g)) {
                    (Err(_), _) => note(format!("{f} PANIC oval"), w),
                    (_, Err(_)) => note(format!("{f} PANIC round"), w),
                    (Ok(Ok(x)), Ok(Ok(y))) => {
                        let vol = |p: Option<&AtRestBody<f64>>| p.map_or((0.0, 0, 0), |b| (topo::test_support::pinned_volume("x", b, tol).volume, b.faces().count(), b.faces().map(|(_, d)| d.rings.len()).sum::<usize>()));
                        for (p, q) in [(x.above.body(), y.above.body()), (x.below.body(), y.below.body())] {
                            let (p, q) = (vol(p), vol(q));
                            if (p.0 - k * q.0).abs() > 1e-5 { note(format!("{f} WRONG VOLUME"), format!("{w} {p:?} {q:?} k={k}")) } else if (p.1, p.2) != (q.1, q.2) { note(format!("{f} WRONG TOPOLOGY"), format!("{w} {p:?} {q:?}")) } else { note(format!("{f} same"), String::new()) }
                        }
                    }
                    (Ok(Err(x)), Ok(Ok(_))) => note(format!("{f} oval refuses {}", key(&format!("{x:?}"))), w),
                    (Ok(Ok(_)), Ok(Err(y))) => note(format!("{f} round refuses {}", key(&format!("{y:?}"))), w),
                    (Ok(Err(x)), Ok(Err(y))) => note(format!("{f} both refuse {}", if key(&format!("{x:?}")) == key(&format!("{y:?}")) { "alike" } else { "apart" }), format!("{w} {x:?} // {y:?}").chars().take(500).collect()),
                }
            }
        }
        "round" => {
            // Planes about the round section of a leaned disc, off it by an angle.
            let disc = &shapes()[0].1;
            fn go<T: Decide + topo::AtRestPolicy>(loops: &[L], v: [f64; 3], n: [f64; 3], tol: Tol) -> (String, String) where T::Finished: Sized {
                let [l, u] = twins::<T>(&profile_of(loops, tol), v, tol);
                let h = HalfSpace::new(v.map(|c| 0.5 * c), n);
                let g = Shear::uprighting(v).plane(&h);
                let f = |b: &T::Finished, h: HalfSpace| match std::panic::catch_unwind(std::panic::AssertUnwindSafe(|| split(b, &h.split_plane::<T>(tol), tol).map(|_| ()))) { Ok(Ok(_)) => "ok".to_string(), Ok(Err(e)) => format!("{e:?}").chars().take(260).collect(), Err(_) => "PANIC".into() };
                (f(&l, h), f(&u, g))
            }
            let eps = tol.eps();
            for (what, v) in [("mid", [0.7, -0.4, 2.0]), ("shallow", [3.0, 1.0, 0.16])] {
                for base in [[0.0, 0.0, 1.0], { let l: f64 = 1.0; let _ = l; let (x, y, z) = (v[0], v[1], v[2]); let h = f64::hypot(x, y); let len = f64::hypot(h, z); let a = f64::atan2(h, z) * 2.0; let _ = len; [x / h * a.sin(), y / h * a.sin(), a.cos()] }] {
                    for m in [0.0, 0.3, 0.9, 1.1, 2.0, 5.0, 9.0, 11.0, 30.0, 300.0, 3e4] {
                        let n = [base[0] + m * eps, base[1], base[2]];
                        let (a, b) = go::<f64>(disc, v, n, tol);
                        let (c, d) = if m == 0.0 || secs > 30 { go::<Interval>(disc, v, n, tol) } else { ("-".into(), "-".into()) };
                        println!("{what} base={base:?} m={m}: f64 {a} / {b}; Interval {c} / {d}");
                    }
                }
            }
        }
        "scalars" => {
            // Any scalar: one cut each, typed or built; panics are counted.
            fn go<T: Decide + topo::AtRestPolicy>(rng: &mut Rng, tol: Tol, near: bool) -> (String, String) {
                let all = shapes();
                let (name, loops) = &all[rng.n(all.len())];
                let z = rng.r(0.5, 2.5);
                let m = z * [0.01, 0.3, 1.0, 3.0, 10.0][rng.n(5)];
                let az = rng.r(0.0, 6.283);
                let v = [m * az.cos(), m * az.sin(), z];
                let t = std::panic::catch_unwind(|| twins::<T>(&profile_of(loops, tol), v, tol));
                let Ok([l, u]) = t else { return ("BUILD".into(), format!("{name} {v:?}")) };
                let n = if near { let d = 10f64.powf(rng.r(-13.0, -1.0)); [d, 0.3 * d, 1.0] } else { match rng.n(4) { 0 => [0.0, 0.0, 1.0], 1 => { let a = rng.r(0.0, 6.283); [a.sin() * v[2], -a.cos() * v[2], a.cos() * v[1] - a.sin() * v[0]] } _ => [rng.r(-1.0, 1.0), rng.r(-1.0, 1.0), rng.r(-1.0, 1.0)] } };
                let (px, py) = (loops[0][0].0, loops[0][0].1);
                let h = HalfSpace::new([0.4 * v[0] + 0.3 * px, 0.4 * v[1] + 0.3 * py, 0.4 * v[2]], n);
                let g = Shear::uprighting(v).plane(&h);
                let f = |b: &T::Finished, h: HalfSpace| match std::panic::catch_unwind(std::panic::AssertUnwindSafe(|| split(b, &h.split_plane::<T>(tol), tol).map(|_| ()))) { Ok(Ok(_)) => "ok".to_string(), Ok(Err(e)) => key(&format!("{e:?}")), Err(e) => format!("PANIC {:?}", e.downcast_ref::<String>().map(|s| short(s))) };
                let (a, b) = (f(&l, h), f(&u, g));
                (format!("{a} / upright {}", if b == "ok" { "ok" } else { "refuses" }), format!("{name} v={v:?} n={n:?}"))
            }
            while std::time::Instant::now() < until {
                let near = rng.n(2) == 0;
                let tag = if near { "near-level" } else { "any" };
                let (k, w) = match a[4].as_str() {
                    "interval" => go::<Interval>(&mut rng, tol, near),
                    "dual" => go::<geom_core::Dual<f64>>(&mut rng, tol, near),
                    "f64" => go::<f64>(&mut rng, tol, near),
                    "symi" => geom_core::sym::with_session(geom_core::SymBudget::none(), || go::<geom_core::Sym<Interval>>(&mut rng, tol, near)).0,
                    _ => geom_core::sym::with_session(geom_core::SymBudget::none(), || go::<geom_core::Sym<f64>>(&mut rng, tol, near)).0,
                };
                note(format!("{tag}: {k}"), w);
            }
        }
        "level" => {
            let mut shapes = shapes(); shapes.push(("square of lines", vec![vec![(0.0, 0.0, 0.0), (1.0, 0.0, 0.0), (1.0, 1.0, 0.0), (0.0, 1.0, 0.0)]])); shapes.push(("L of lines", vec![vec![(0.0, 0.0, 0.0), (2.0, 0.0, 0.0), (2.0, 1.0, 0.0), (1.0, 1.0, 0.0), (1.0, 2.0, 0.0), (0.0, 2.0, 0.0)]])); let shapes = || shapes.clone();
            // Level cuts at Interval, each shape along modest leans, and its twin.
            for (name, loops) in &shapes() {
                for v in [[0.7, -0.4, 2.0], [-3.0, 2.0, -0.65], [0.01, 0.0, 2.0], [1.0, 1.0, 1.0], [10.0, 0.0, 1.0]] {
                    for t in [0.5, 0.4] {
                        let Ok([l, u]) = std::panic::catch_unwind(|| twins::<Interval>(&profile_of(loops, tol), v, tol)) else { println!("{name} {v:?} BUILD"); continue };
                        let h = HalfSpace::new(v.map(|c| t * c), [0.0, 0.0, 1.0]);
                        let g = Shear::uprighting(v).plane(&h);
                        let (a, b) = (split(&*l, &h.split_plane::<Interval>(tol), tol), split(&*u, &g.split_plane::<Interval>(tol), tol));
                        let w = |r: Result<_, topo::splitting::SplitError>| match r { Ok(_) => "ok".to_string(), Err(e) => format!("{} :: {}", short(&format!("{e:?}")), short(&e.to_string())) };
                        println!("{name} {v:?} t={t}: {} / upright {}", w(a.map(|_| ())), w(b.map(|_| ())).chars().take(40).collect::<String>());
                    }
                }
            }
        }
        "tangent" => {
            // A plane tangent to an arc's wall where the wall meets a step.
            let q = std::f64::consts::SQRT_2 - 1.0;
            let sh: Vec<(&str, Vec<L>, [f64; 2])> = vec![
                ("shoulder", vec![vec![(0.0, 0.0, 0.0), (2.0, 0.0, q), (1.0, 1.0, 0.0), (1.0, 2.0, 0.0), (0.0, 2.0, 0.0)]], [1.0, 1.0]),
                ("two shoulders", vec![vec![(-2.0, 0.0, 0.0), (2.0, 0.0, q), (1.0, 1.0, 0.0), (1.0, 2.0, 0.0), (-1.0, 2.0, 0.0), (-1.0, 1.0, q)]], [1.0, 1.0]),
                ("fillet", vec![vec![(0.0, 0.0, 0.0), (3.0, 0.0, 0.0), (3.0, 2.0, 0.0), (2.0, 2.0, q), (1.0, 1.0, 0.0), (0.0, 1.0, 0.0)]], [1.0, 1.0]),
                ("fillet, drawn in", vec![vec![(0.0, 0.0, 0.0), (3.0, 0.0, 0.0), (3.0, 2.0, 0.0), (2.0, 2.0, -q), (1.0, 1.0, 0.0), (0.0, 1.0, 0.0)]], [1.0, 1.0]),
                ("obround flat", vec![vec![(-1.0, -0.5, 0.0), (1.0, -0.5, 1.0), (1.0, 0.5, 0.0), (-1.0, 0.5, 1.0)]], [1.0, 0.5]),
                ("dome on a step", vec![vec![(0.0, 0.0, 0.0), (4.0, 0.0, 0.0), (4.0, 2.0, 0.0), (3.0, 2.0, 0.0), (3.0, 1.0, 1.0 * q), (2.0, 0.6, 0.0), (0.0, 1.0, 0.0)]], [3.0, 1.0]),
            ];
            for (name, loops, at) in &sh { for v in [[0.7, -0.4, 2.0], [-3.0, 2.0, 0.65], [0.0, 0.0, 1.0001]] { for k in [0.0, 0.3, -0.3, 3.0, -3.0, 100.0, -100.0, 1e4, -1e4] {
                let Ok([l, u]) = std::panic::catch_unwind(|| twins::<f64>(&profile_of(loops, tol), v, tol)) else { println!("{name} BUILD"); continue };
                // Along the lean and the sketch's x.
                let n = Vec3::new(0.0, v[2], -v[1]); let n = n * (1.0 / n.norm());
                let d = k * tol.eps();
                let h = HalfSpace { origin: Point3::new(at[0], at[1], 0.0) + n * d, normal: n };
                let s = Shear::uprighting(v); let g = s.plane(&h);
                let run = |b: &AtRestBody<f64>, h: &HalfSpace| std::panic::catch_unwind(std::panic::AssertUnwindSafe(|| split(b, &h.split_plane(tol), tol)));
                let r = match (run(&l, &h), run(&u, &g)) {
                    (Ok(Ok(x)), Ok(Ok(y))) => { let mut f = vec![]; for (x, y) in [(x.above.body(), y.above.body()), (x.below.body(), y.below.body())] { match (x, y) { (Some(x), Some(y)) => f.extend(compare(x, y, &s, tol.eps() * 200.0 + 1e-9, tol)), (None, None) => f.push("(empty)".into()), _ => f.push("DIFFER EMPTY".into()) } } format!("both build {f:?}") }
                    (x, y) => { let w = |r: std::thread::Result<Result<_, topo::splitting::SplitError>>| match r { Err(_) => "PANIC".to_string(), Ok(Ok(_)) => "ok".into(), Ok(Err(e)) => key(&format!("{e:?}")).chars().take(60).collect() }; format!("{} / upright {}", w(x.map(|r| r.map(|_| ()))), w(y.map(|r| r.map(|_| ())))) }
                };
                println!("{name} {v:?} {k} eps: {}", r.chars().take(300).collect::<String>());
            } } }
        }
        "cond" => {
            // A leaned disc and a round post standing on the same axis, each cut at the same small angle to it.
            use geom_core::UnitVec3; let _ = UnitVec3::<f64>::exact_x();
            while std::time::Instant::now() < until {
                let r = [1.0, 10.0, 20.0][rng.n(3)];
                let az = rng.r(0.0, 6.283);
                let v = [r * az.cos(), r * az.sin(), 1.0];
                let len = (r * r + 1.0).sqrt();
                let ax = Vec3::new(v[0] / len, v[1] / len, v[2] / len);
                let [l, _] = twins::<f64>(&profile_of(&shapes()[0].1, tol), v, tol);
                let motion = geom_core::RigidMotion::rotation(geom_core::UnitVec3::new(Vec3::new(-az.sin(), az.cos(), 0.0), geom_core::test_support::StandIn::Reading, geom_core::Band::linear(tol).unwrap()).unwrap(), r.atan()).unwrap();
                let lp = shapes()[0].1[0].iter().map(|&(x, y, b)| (Point2::new(x, y), b)).collect::<Vec<_>>();
                let pr = Profile::new(SketchPlane::from_frame(motion), vec![bulge_loop(lp)]).validate(tol).unwrap();
                let post = sweep::extrude(&pr, sweep::Extrusion::Distance { depth: len, side: sweep::ExtrudeSide::Along }, tol).unwrap();
                let post = topo::take::<f64>(&std::sync::Arc::new(post.body), tol).unwrap();
                let c = 10f64.powf(rng.r(-3.5, -1.0)) * if rng.n(2) == 0 { 1.0 } else { -1.0 };
                let e = Vec3::new(rng.r(-1.0, 1.0), rng.r(-1.0, 1.0), rng.r(-1.0, 1.0));
                let e = e - ax * e.dot(ax); let e = e * (1.0 / e.norm());
                let n = e * (1.0 - c * c).sqrt() + ax * c;
                let o = Point3::new(0.5 * v[0], 0.5 * v[1], 0.5);
                let h = HalfSpace { origin: o, normal: n };
                let f = |b: &AtRestBody<f64>| match std::panic::catch_unwind(std::panic::AssertUnwindSafe(|| split(b, &h.split_plane(tol), tol).map(|_| ()))) { Ok(Ok(_)) => "ok".to_string(), Ok(Err(e)) => { let t = format!("{e:?}"); if t.contains("ResidualExceeded") || t.contains("Unresolved") { let m = t.split("Value(").nth(1).and_then(|m| m.split(',').next()).and_then(|m| m.parse::<f64>().ok()).unwrap_or(f64::NAN); format!("{} miss~1e{}", t.chars().take(12).collect::<String>(), m.abs().log10().round()) } else { key(&t).chars().take(40).collect() } }, Err(_) => "PANIC".into() };
                note(format!("lean {r} c~1e{} leaned: {} | round on its axis: {}", c.abs().log10().floor(), f(&l), f(&post)), format!("v={v:?} n={n:?}"));
            }
        }
        _ => panic!("mode"),
    }
    let mut t: Vec<_> = tally.into_iter().collect();
    t.sort_by_key(|x| std::cmp::Reverse(x.1.0));
    for (k, (n, w)) in t { println!("{n:6} {k}\n         {}", w.chars().take(900).collect::<String>()); }
}
