//! Reviewer's harness for PR 11961: lofts of one outline scaled, cut by a tilted
//! plane, against section areas in closed form integrated over the height.
//! `review_cutvol seed n`; `RV_FINE=k` asks k times finer; `RV_SHAPE`, `RV_REP`.
#![allow(clippy::all, clippy::pedantic, clippy::unwrap_used, clippy::print_stdout, clippy::disallowed_methods)]
use core::f64::consts::{PI, TAU};
use geom_core::{Affine3, Arc2, Point2, Point3, Tol, Vec3};
use profile::test_support::bulge_loop;
use profile::{ProfileLoop, RawLoop, Segment};
use sweep::test_support::{brick, finished};
use sweep::{LoftMatch, loft_body};
struct Draw(u64);
impl Draw {
    fn unit(&mut self) -> f64 {
        self.0 = self.0.wrapping_add(0x9e37_79b9_7f4a_7c15);
        let mut z = self.0;
        z = (z ^ (z >> 30)).wrapping_mul(0xbf58_476d_1ce4_e5b9);
        z = (z ^ (z >> 27)).wrapping_mul(0x94d0_49bb_1331_11eb);
        ((z ^ (z >> 31)) >> 11) as f64 / (1u64 << 53) as f64
    }
    fn of(&mut self, lo: f64, hi: f64) -> f64 { lo + (hi - lo) * self.unit() }
    fn pick(&mut self, n: usize) -> usize { ((self.unit() * n as f64) as usize).min(n - 1) }
}
type P = (f64, f64);
/// A side: from `a` to `b`, of signed sweep `s` (0: straight).
#[derive(Clone, Copy)]
struct Side { a: P, b: P, s: f64 }
impl Side {
    /// Centre, radius, first angle.
    fn arc(&self) -> (P, f64, f64) {
        if self.a == self.b { return ((0.0, 0.0), self.a.0.hypot(self.a.1), self.a.1.atan2(self.a.0)) }
        let (dx, dy) = (self.b.0 - self.a.0, self.b.1 - self.a.1);
        let ch = dx.hypot(dy);
        let r = ch / (2.0 * (self.s.abs() / 2.0).sin());
        let rise = r * (self.s.abs() / 2.0).cos() * self.s.signum();
        let c = ((self.a.0 + self.b.0) / 2.0 - dy / ch * rise, (self.a.1 + self.b.1) / 2.0 + dx / ch * rise);
        (c, r, (self.a.1 - c.1).atan2(self.a.0 - c.0))
    }
    fn at(&self, t: f64) -> P {
        if self.s == 0.0 { return (self.a.0 + t * (self.b.0 - self.a.0), self.a.1 + t * (self.b.1 - self.a.1)) }
        let (c, r, t0) = self.arc();
        (c.0 + r * (t0 + t * self.s).cos(), c.1 + r * (t0 + t * self.s).sin())
    }
    /// The parameters at which `x = h`.
    fn meets(&self, h: f64) -> Vec<f64> {
        if self.s == 0.0 { let t = (h - self.a.0) / (self.b.0 - self.a.0); return if t > 0.0 && t < 1.0 { vec![t] } else { vec![] } }
        let (c, r, t0) = self.arc();
        let q = (h - c.0) / r;
        if q.abs() >= 1.0 { return vec![] }
        let mut out = vec![];
        for x in [q.acos(), -q.acos()] { for k in -3..=3 { let t = (x + TAU * k as f64 - t0) / self.s; if t > 0.0 && t < 1.0 { out.push(t) } } }
        out
    }
    /// `∫ (x − h) dy` over `[t, u]`.
    fn under(&self, h: f64, t: f64, u: f64) -> f64 {
        let (p, q) = (self.at(t), self.at(u));
        if self.s == 0.0 { return ((p.0 + q.0) / 2.0 - h) * (q.1 - p.1) }
        let (c, r, t0) = self.arc();
        let (x, y) = (t0 + t * self.s, t0 + u * self.s);
        (c.0 - h) * (q.1 - p.1) + r * r * ((y - x) / 2.0 + ((2.0 * y).sin() - (2.0 * x).sin()) / 4.0)
    }
}
/// The outline's area on `x < h`: `∮ (x − h) dy` over its parts there, to which
/// the line `x = h` itself adds nothing.
fn below(o: &[Side], h: f64) -> f64 {
    o.iter().map(|s| {
        let mut t = s.meets(h);
        t.extend([0.0, 1.0]);
        t.sort_by(f64::total_cmp);
        t.windows(2).filter(|w| s.at((w[0] + w[1]) / 2.0).0 < h).map(|w| s.under(h, w[0], w[1])).sum::<f64>()
    }).sum()
}
fn adaptive(f: &dyn Fn(f64) -> f64, a: f64, b: f64, was: f64, depth: usize) -> f64 {
    let m = (a + b) / 2.0;
    let (x, y) = (rule(f, a, m), rule(f, m, b));
    if (x + y - was).abs() < 1e-15 || depth > 45 { x + y } else { adaptive(f, a, m, x, depth + 1) + adaptive(f, m, b, y, depth + 1) }
}
fn rule(f: &dyn Fn(f64) -> f64, a: f64, b: f64) -> f64 {
    const R: [(f64, f64); 5] = [(0.148_874_338_981_631_22, 0.295_524_224_714_752_87), (0.433_395_394_129_247_2, 0.269_266_719_309_996_35), (0.679_409_568_299_024_4, 0.219_086_362_515_982_04), (0.865_063_366_688_984_5, 0.149_451_349_150_580_6), (0.973_906_528_517_171_7, 0.066_671_344_308_688_14)];
    let (c, h) = ((a + b) / 2.0, (b - a) / 2.0);
    R.iter().map(|&(x, w)| w * (f(c + h * x) + f(c - h * x))).sum::<f64>() * h
}
fn main() {
    let a: Vec<String> = std::env::args().skip(1).collect();
    let (from, n): (u64, u64) = (a[0].parse().unwrap(), a[1].parse().unwrap());
    let env = |k: &str| std::env::var(k).ok();
    let fine: f64 = env("RV_FINE").map_or(1.0, |x| x.parse().unwrap());
    let reps: usize = env("RV_REP").map_or(1, |x| x.parse().unwrap());
    let tol = Tol::witness();
    if env("RV_MANY").is_some() { return many(tol, fine) }
    if env("RV_LEVEL").is_some() { return level(tol) }
    for seed in from..from + n {
        let mut d = Draw(seed.wrapping_mul(0x5851_f42d_4c95_7f2d));
        let shape = env("RV_SHAPE").map_or(d.pick(6), |x| x.parse().unwrap());
        let start = d.of(-3.0, 3.0);
        let on = |r: f64, t: f64| (r * t.cos(), r * t.sin());
        let ring = |q: Vec<P>, s: Vec<f64>| -> Vec<Side> { (0..q.len()).map(|i| Side { a: q[i], b: q[(i + 1) % q.len()], s: s[i] }).collect() };
        // 0 to 2: circles of 1 to 3 arcs; 3: a D of a wide arc; 4: three uneven arcs bulged; 5: lines and arcs
        let (name, outline) = match shape {
            0 => ("circle1", vec![Side { a: on(1.0, start), b: on(1.0, start), s: TAU }]),
            1 | 2 => ("circle", { let k = shape + 1; ring((0..k).map(|i| on(1.0, start + TAU * i as f64 / k as f64)).collect(), vec![TAU / k as f64; k]) }),
            3 => ("wide", { let s = d.of(3.3, 4.4); ring(vec![on(1.0, start), on(1.0, start + s)], vec![s, 0.0]) }),
            4 => ("bulged", { let (x, y) = (d.of(1.6, 2.4), d.of(3.7, 4.6)); ring(vec![on(1.0, start), on(1.0, start + x), on(1.0, start + y)], vec![d.of(0.3, 2.9), d.of(0.3, 2.9), d.of(0.3, 2.9)]) }),
            _ => ("drawn", { let q: Vec<P> = (0..5).map(|i| on(d.of(0.8, 1.1), start + TAU * (i as f64 + d.of(-0.2, 0.2)) / 5.0)).collect(); ring(q, (0..5).map(|i| if i % 2 == 0 { d.of(0.2, 1.2) } else { 0.0 }).collect()) }),
        };
        // Radii even about the middle, so that the height is even in `v`.
        let three = d.pick(3) > 0;
        let (r0, r1) = (d.of(0.8, 1.2), d.of(0.7, 1.4));
        let (rs, zs, deg) = if three { (vec![r0, r1, r0], vec![0.0, 1.0, 2.0], 2) } else { (vec![r0, r1], vec![0.0, 2.0], 1) };
        let r = |z: f64| if three { r0 + (r1 - r0) * z * (2.0 - z) } else { r0 + (r1 - r0) * z / 2.0 };
        let loops: Vec<Vec<ProfileLoop<f64>>> = rs.iter().map(|&k| {
            let s = |p: P| Point2::new(k * p.0, k * p.1);
            vec![if shape == 0 {
                let arc = Arc2 { centre: Point2::new(0.0, 0.0), radius: k, sweep: TAU };
                <ProfileLoop<f64> as RawLoop<f64>>::new(vec![(s(outline[0].a), Segment::Arc(arc))])
            } else { bulge_loop(outline.iter().map(|o| (s(o.a), (o.s / 4.0).tan())).collect()) }]
        }).collect();
        let places = sweep::test_support::stacked_at(&zs);
        let what = format!("{seed} {name} {} deg {deg}", outline.len());
        let body = match loft_body::<f64>(&loops, &places, &LoftMatch::InOrder, deg, tol) { Ok(b) => b.body, Err(e) => { println!("CUT {what} LOFT ERR {:.90}", format!("{e:?}")); continue } };
        // Keep x cos phi + z sin phi < c.
        let (phi, c) = (if d.pick(4) == 0 { 0.0 } else { d.of(-1.2, 1.2) }, 0.0);
        let c = c + phi.sin() * d.of(0.5, 1.5) + phi.cos() * d.of(-0.5, 0.5);
        let slab = brick::<f64>((c, c + 9.0), (-9.0, 9.0), (-9.0, 9.0), tol);
        let m = Affine3::rotation_about_axis(Point3::origin(), Vec3::new(0.0, -1.0, 0.0), phi);
        let pose = if d.pick(2) == 0 { Affine3::identity() } else { let w = Vec3::new(d.of(-1.0, 1.0), d.of(-1.0, 1.0), d.of(-1.0, 1.0)); Affine3::translation(Vec3::new(d.of(-9.0, 9.0), d.of(-9.0, 9.0), d.of(-9.0, 9.0))) * Affine3::rotation_about_axis(Point3::origin(), w / w.norm(), d.of(-PI, PI)) };
        let rigid = |m: &Affine3<f64>| geom_core::test_support::rigid(m, tol);
        let slab = topo::transform_rigid(&slab, &rigid(&m)).unwrap();
        let (x, y) = (topo::transform_rigid(&body, &rigid(&pose)).unwrap(), topo::transform_rigid(&slab, &rigid(&pose)).unwrap());
        let (x, y) = (finished("loft", x, tol), finished("slab", y, tol));
        let area = |z: f64| { let r = r(z); r * r * below(&outline, (c - z * phi.sin()) / phi.cos() / r) };
        let want = adaptive(&area, 0.0, 2.0, rule(&area, 0.0, 2.0), 0);
        match topo::subtract(&x, &y, tol) {
            Ok(o) => {
                let Some(o) = o.body() else { println!("CUT {what} EMPTY want {want:.6}"); continue };
                let q = topo::test_support::resolution(1024.0 * tol.eps() / fine);
                let mut ms = vec![];
                let mut got = None;
                for _ in 0..reps { let t = std::time::Instant::now(); got = Some(topo::mass_properties(&o.body, tol, q)); ms.push(t.elapsed().as_secs_f64() * 1e3) }
                ms.sort_by(f64::total_cmp);
                match got.unwrap() {
                    Ok(p) => { let (v, pad) = (p.enclosure.volume, p.enclosure.volume_pad); println!("CUT {what} phi {phi:.3} want {want:.15} got {v:.15} pad {pad:.2e} miss {:.1e} {} stop {:?} {:.1}ms", v - want, if (v - want).abs() > pad + 2e-13 { "OUT" } else { "in" }, p.stop, ms[ms.len() / 2]) }
                    Err(e) => println!("CUT {what} MEASURE ERR {:.120}", format!("{e:?}")),
                }
            }
            Err(e) => println!("CUT {what} phi {phi:.3} BOOL ERR {:.120}", format!("{e:?}")),
        }
    }
}

/// Lofts of 4 to 6 sections, evenly spaced and even about their middle, whose
/// wall has a knot at mid height, cut level there, and a little off or aslant.
fn level(tol: Tol) {
    let turn = |q: &topo::AtRestBody<f64>, m: &Affine3<f64>| finished("turned", topo::transform_rigid(q, &geom_core::test_support::rigid(m, tol)).unwrap(), tol);
    for (rs, deg) in [(vec![1.0, 1.2, 1.2, 1.0], 2), (vec![1.0, 1.2, 1.3, 1.2, 1.0], 3), (vec![1.0, 1.2, 1.1, 1.1, 1.2, 1.0], 3), (vec![1.0, 1.2, 1.1, 1.1, 1.2, 1.0], 2)] {
        let top = (rs.len() - 1) as f64;
        let zs: Vec<f64> = (0..rs.len()).map(|i| i as f64).collect();
        let loops: Vec<Vec<ProfileLoop<f64>>> = rs.iter().map(|&k| vec![bulge_loop((0..3).map(|i| { let t = 0.4 + TAU * i as f64 / 3.0; (Point2::new(k * t.cos(), k * t.sin()), (TAU / 12.0).tan()) }).collect())]).collect();
        let body = loft_body::<f64>(&loops, &sweep::test_support::stacked_at(&zs), &LoftMatch::InOrder, deg, tol).unwrap().body;
        for (off, lean) in [(0.0, 0.0), (1e-12, 0.0), (1e-7, 0.0), (0.0, 1e-13), (0.0, 1e-9), (0.0, 1e-6), (0.0, 1e-3), (0.0, 0.1)] {
            for posed in [false, true] {
                let slab = brick::<f64>((-9.0, 9.0), (-9.0, 9.0), (0.0, 9.0), tol);
                let slab = turn(&finished("slab", slab, tol), &(Affine3::translation(Vec3::new(0.0, 0.0, top / 2.0 + off)) * Affine3::rotation_about_axis(Point3::origin(), Vec3::new(1.0, 0.0, 0.0), lean)));
                let pose = if posed { Affine3::translation(Vec3::new(3.1, -2.2, 0.7)) * Affine3::rotation_about_axis(Point3::origin(), Vec3::new(0.36, 0.48, 0.8), 1.1) } else { Affine3::identity() };
                let (x, y) = (turn(&finished("loft", body.clone().into_body(), tol), &pose), turn(&slab, &pose));
                let whole = topo::mass_properties(&x, tol, topo::test_support::pinned_resolution(tol)).unwrap().enclosure.volume;
                let said = match topo::subtract(&x, &y, tol) {
                    Ok(o) => { let o = o.body().unwrap(); let t = std::time::Instant::now(); let p = topo::mass_properties(&o.body, tol, topo::test_support::pinned_resolution(tol)).unwrap(); format!("V {:.12} pad {:.1e} half off {:.1e} {:?} {:.1}ms", p.enclosure.volume, p.enclosure.volume_pad, p.enclosure.volume - whole / 2.0, p.stop, t.elapsed().as_secs_f64() * 1e3) }
                    Err(e) => format!("ERR {:.100}", format!("{e:?}")),
                };
                println!("LEVEL sections {} deg {deg} off {off:e} lean {lean:e} posed {posed}: {said}", rs.len());
            }
        }
    }
}

/// Lofts of 4 to 16 sections (a wall of as many knots), cut along, across and
/// aslant, and drilled by a rod and cut by a ball, which leave loops in a wall: the
/// time of the volume, the middle of `RV_REP`.
fn many(tol: Tol, fine: f64) {
    let reps: usize = std::env::var("RV_REP").map_or(3, |x| x.parse().unwrap());
    let turn = |q: &topo::AtRestBody<f64>, m: &Affine3<f64>| finished("turned", topo::transform_rigid(q, &geom_core::test_support::rigid(m, tol)).unwrap(), tol);
    let line = Vec3::new(0.0, 1.0, 0.0);
    for n in [4usize, 8, 16] { for arcs in [2usize, 5] {
        let top = 2.0;
        let zs: Vec<f64> = (0..n).map(|i| top * i as f64 / (n - 1) as f64).collect();
        let loops: Vec<Vec<ProfileLoop<f64>>> = zs.iter().map(|z| { let k = 1.0 + 0.2 * (3.0 * z).sin(); vec![bulge_loop((0..arcs).map(|i| { let t = 0.4 + TAU * i as f64 / arcs as f64; (Point2::new(k * t.cos(), k * t.sin()), (TAU / arcs as f64 / 4.0).tan()) }).collect())] }).collect();
        let body = match loft_body::<f64>(&loops, &sweep::test_support::stacked_at(&zs), &LoftMatch::InOrder, 3, tol) { Ok(b) => b.body, Err(e) => { println!("MANY {n} {arcs} LOFT ERR {:.80}", format!("{e:?}")); continue } };
        let body = finished("loft", body.into_body(), tol);
        let half = |lean: f64, at: f64| turn(&finished("slab", brick::<f64>((at, 9.0), (-9.0, 9.0), (-9.0, 9.0), tol), tol), &(Affine3::translation(Vec3::new(0.0, 0.0, 1.0)) * Affine3::rotation_about_axis(Point3::origin(), line, lean)));
        let spun = |c: Vec<((f64, f64), f64)>, at: Vec3<f64>, lean: f64| turn(&finished("spun", sweep::test_support::revolved_about_y(c.into_iter().map(|(p, b)| (Point2::new(p.0, p.1), b)).collect(), sweep::Revolution::Full, tol), tol), &(Affine3::translation(at) * Affine3::rotation_about_axis(Point3::origin(), Vec3::new(0.0, 0.0, 1.0), lean)));
        // A rod along `x` into the wall, and a ball across it.
        let rod = spun(vec![((0.0, 0.0), 0.0), ((0.3, 0.0), 0.0), ((0.3, 3.0), 0.0), ((0.0, 3.0), 0.0)], Vec3::new(0.0, 0.1, 1.05), -PI / 2.0);
        let ball = spun(vec![((0.0, -0.5), 1.0), ((0.0, 0.5), 0.0)], Vec3::new(1.05, 0.2, 0.9), 0.0);
        for (what, tool) in [("along", half(0.0, 0.13)), ("across", half(1.45, 0.1)), ("aslant", half(0.7, 0.05)), ("rod", rod), ("ball", ball)] {
            if std::env::var("RV_ONLY").is_ok_and(|x| !x.contains(what)) { continue }
            match topo::subtract(&body, &tool, tol) {
                Ok(o) => {
                    let Some(o) = o.body() else { continue };
                    let q = topo::test_support::resolution(1024.0 * tol.eps() / fine);
                    let (mut ms, mut got) = (vec![], None);
                    for _ in 0..reps { let t = std::time::Instant::now(); got = Some(topo::mass_properties(&o.body, tol, q)); ms.push(t.elapsed().as_secs_f64() * 1e3) }
                    ms.sort_by(f64::total_cmp);
                    println!("MANY {n} {arcs} {what}: {} {:.1}ms", match got.unwrap() { Ok(p) => format!("V {:.12} pad {:.1e} {:?}", p.enclosure.volume, p.enclosure.volume_pad, p.stop), Err(e) => format!("MEASURE ERR {:.80}", format!("{e:?}")) }, ms[ms.len() / 2]);
                }
                Err(e) => println!("MANY {n} {arcs} {what}: ERR {:.110}", format!("{e:?}")),
            }
        }
    } }
}
