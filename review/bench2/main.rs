//! Review probes of PR 10788. Prints; asserts nothing. Judged by `review/judge.cpp`.
#![allow(clippy::all, clippy::pedantic, clippy::restriction, warnings)]
use core::f64::consts::TAU;
use geom::{Conic, Curve3, StoresFoot};
use geom_core::{Band, Dual64, Interval, Point3, Real, SpanLocate, Sym, Vec3};

use geom_brep::curve_pair::{Hit, MeetingKind, Span, meet};
fn ellipse(c: [f64;3], n: [f64;3], u: [f64;3], a: f64, b: f64) -> Curve3<f64> {
    let v = |p: [f64;3]| Vec3::new(p[0], p[1], p[2]);
    let (n, u) = (v(n).normalize(), v(u));
    let u = (u - n * u.dot(n)).normalize();
    Curve3::Ellipse(geom::Ellipse::new(geom::Frame::new(Point3::new(c[0], c[1], c[2]), n, u), geom_core::Size::fixture(a), geom_core::Size::fixture(b)))
}

pub struct G(pub u64);
impl G {
    pub fn u(&mut self) -> f64 {
        self.0 ^= self.0 >> 12;
        self.0 ^= self.0 << 25;
        self.0 ^= self.0 >> 27;
        (self.0.wrapping_mul(0x2545_F491_4F6C_DD1D) >> 11) as f64 / (1u64 << 53) as f64
    }
    pub fn r(&mut self, a: f64, b: f64) -> f64 {
        a + (b - a) * self.u()
    }
    pub fn lg(&mut self, a: f64, b: f64) -> f64 {
        (self.r(a.ln(), b.ln())).exp()
    }
    pub fn n(&mut self, n: u64) -> u64 {
        ((self.u() * n as f64) as u64).min(n - 1)
    }
}

#[derive(Clone, Copy, Debug)]
pub struct O {
    pub c: [f64; 2],
    pub u: [f64; 2],
    pub ab: (f64, f64),
    pub left: bool,
}
/// A rigid placement: a point and a frame.
#[derive(Clone, Copy, Debug)]
pub struct At3 {
    pub o: Vec3<f64>,
    pub x: Vec3<f64>,
    pub y: Vec3<f64>,
    pub z: Vec3<f64>,
}
pub fn plain3() -> At3 {
    At3 {
        o: Vec3::new(0.0, 0.0, 0.0),
        x: Vec3::new(1.0, 0.0, 0.0),
        y: Vec3::new(0.0, 1.0, 0.0),
        z: Vec3::new(0.0, 0.0, 1.0),
    }
}
impl O {
    pub fn curve(&self, w: &At3) -> Curve3<f64> {
        let c = w.o + w.x * self.c[0] + w.y * self.c[1];
        let u = w.x * self.u[0] + w.y * self.u[1];
        let z = if self.left { w.z } else { -w.z };
        let (a, b) = self.ab;
        let v = |p: Vec3<f64>| [p.x, p.y, p.z];
        if a == b {
            Curve3::circle(
                Point3::new(c.x, c.y, c.z),
                z.normalize(),
                geom_core::Size::fixture(a),
                (u - z * u.dot(z)).normalize(),
            )
        } else {
            ellipse(v(c), v(z), v(u), a, b)
        }
    }
}
/// `ab` with its point at `th` at `at`, outward normal `out`.
pub fn put(ab: (f64, f64), left: bool, th: f64, at: [f64; 2], out: [f64; 2]) -> O {
    let (a, b) = ab;
    let (s, c) = th.sin_cos();
    let (nx, ny) = (b * c, a * s);
    let l = nx.hypot(ny);
    let (nx, ny) = (nx / l, ny / l);
    let (cs, sn) = (nx * out[0] + ny * out[1], nx * out[1] - ny * out[0]);
    let (px, py) = (a * c, b * s);
    O {
        c: [at[0] - (cs * px - sn * py), at[1] - (sn * px + cs * py)],
        u: [cs, sn],
        ab,
        left,
    }
}
fn bend((a, b): (f64, f64), th: f64) -> f64 {
    let (s, c) = th.sin_cos();
    a * b / (a * s).hypot(b * c).powi(3)
}
/// The conic's own angle of a place, in its stored frame.
fn angle_of(c: &Curve3<f64>, q: Point3<f64>) -> f64 {
    let k = c.conic().unwrap();
    let (x, y) = k.unit_in_plane(q);
    y.atan2(x)
}

fn hex(v: &[f64]) -> String {
    v.iter().map(|x| format!("{:016x}", x.to_bits())).collect::<Vec<_>>().join(" ")
}
fn dump(c: &Curve3<f64>) -> String {
    let k = c.conic().unwrap();
    let (u, v) = k.plane_basis();
    let (a, b) = k.semi_axes();
    let o = k.point_at(0.0) - u * a;
    let o = match c {
        Curve3::Circle(c) => c.frame().origin(),
        Curve3::Ellipse(e) => e.frame().origin(),
        _ => o,
    };
    hex(&[o.x, o.y, o.z, u.x, u.y, u.z, v.x, v.y, v.z, a, b])
}

pub struct Out {
    /// everything but the arcs
    pub rest: String,
    pub touches: Vec<([[f64; 3]; 2], [Vec<f64>; 2])>,
    /// whether each is said to run outside the other
    pub outside: Vec<[bool; 2]>,
    pub refused: bool,
}
/// Reads the pair with each span a whole turn about `starts`.
pub fn go<T: StoresFoot>(
    curves: &[Curve3<f64>; 2],
    lift: impl geom_core::lift::Lift<f64, T> + Copy,
    mid: &impl Fn(T) -> f64,
    band: Band,
    runs: [(f64, f64); 2],
    swap: bool,
) -> Out {
    let sides: Vec<_> = (0..2)
        .map(|i| (curves[i].fixture_at(lift), (T::from_f64(runs[i].0), T::from_f64(runs[i].1))))
        .collect();
    let (x, y) = (Span::new(&sides[0].0, sides[0].1), Span::new(&sides[1].0, sides[1].1));
    let met = if swap { meet(&y, &x, band) } else { meet(&x, &y, band) };
    let points = match met {
        Ok(m) => m.points,
        Err(e) => return Out { rest: format!("{:?}", e.fault), touches: vec![], outside: vec![], refused: true },
    };
    let points: Vec<_> = points.into_iter().map(|m| if swap { m.swapped() } else { m }).collect();
    let on = |i: usize, h: Hit<T>| match h {
        Hit::On { t, .. } => mid(t),
        Hit::End(_) => mid(sides[i].1.0),
    };
    let mut rest = String::new();
    let places: Vec<_> = points.iter().map(|m| [on(0, m.on_a), on(1, m.on_b)]).collect();
    let mut touches = vec![];
    let mut outside = vec![];
    for (i, m) in points.iter().enumerate() {
        let kind = match m.kind {
            MeetingKind::Touch { parting: p } => {
                let [(a0, b0), (a1, b1)] = p.ends.map(|(a, b)| (mid(a), mid(b)));
                let (b0, b1) = if p.alike() { (b0, b1) } else { (b1, b0) };
                let o = |k: usize| places.iter().enumerate().filter(|(j, _)| *j != i).map(|(_, p)| p[k]).collect::<Vec<_>>();
                touches.push(([[a0, places[i][0], a1], [b0, places[i][1], b1]], [o(0), o(1)]));
                let n = Vec3::new(mid(p.normal.x), mid(p.normal.y), mid(p.normal.z));
                let out = |of: geom_brep::curve_pair::Flank, c: &Curve3<f64>| (of == geom_brep::curve_pair::Flank::Right) == (c.conic().unwrap().axis().dot(n) > 0.0);
                outside.push([out(p.of_second, &curves[1]), out(p.of_first, &curves[0])]);
                format!("Touch {:?} {:?} {:?}", p.of_first, p.of_second, p.normal)
            }
            ref k => format!("{k:?}"),
        };
        rest += &format!("[{kind} {:?} {:?} {:?}] ", m.on_a, m.on_b, m.point);
    }
    Out { rest, touches, outside, refused: false }
}

/// tag eps swap k OWN OTHER lo at hi n others..
pub fn say(tag: &str, eps: f64, swap: bool, k: usize, own: &Curve3<f64>, other: &Curve3<f64>, arc: [f64; 3], others: &[f64]) {
    println!("ARC {tag} {eps:e} {} {k} {} {} {} {} {}", swap as u8, dump(own), dump(other), hex(&arc), others.len(), hex(others));
}

pub fn draw(g: &mut G, fam: u64, eps: f64) -> Option<[O; 2]> {
    let e = 10.0 * eps;
    let ang = |g: &mut G| match g.n(4) {
        0 => g.n(4) as f64 * 0.25 * TAU,
        1 => g.n(4) as f64 * 0.25 * TAU + g.r(-1.0, 1.0) * g.lg(1e-6, 0.3),
        _ => g.r(0.0, TAU),
    };
    let asp = |g: &mut G, thin: f64| if g.n(4) == 0 { 1.0 } else { g.lg(thin, 0.999) };
    let (x, y): ((f64, f64), (f64, f64)) = match fam {
        // sizes 1e-4 .. 1e3, moderate and thin
        0 => {
            let (a, c) = (g.lg(1e-4, 1e3), g.lg(1e-4, 1e3));
            ((a, a * asp(g, 1e-2)), (c, c * asp(g, 1e-2)))
        }
        // like sizes
        1 => {
            let a = g.lg(1e-4, 1e3);
            let c = a * g.r(0.6, 1.6);
            ((a, a * asp(g, 0.05)), (c, c * asp(g, 0.05)))
        }
        // a small one from about the band up
        2 => {
            let (a, c) = (g.lg(1.05 * eps, 1e4 * eps), g.lg(1e-4, 1e2));
            ((a, (a * asp(g, 0.02)).max(1.05 * eps).min(a)), (c, c * asp(g, 0.01)))
        }
        // two small ones
        3 => {
            let (a, c) = (g.lg(1.05 * eps, 1e3 * eps), g.lg(1.05 * eps, 1e3 * eps));
            ((a, (a * asp(g, 0.05)).max(1.05 * eps).min(a)), (c, (c * asp(g, 0.05)).max(1.05 * eps).min(c)))
        }
        // very thin: a minor axis a few bands wide under a long major one
        4 => {
            let a = g.lg(1e3 * eps, 10.0);
            let b = g.lg(2.0 * eps, 300.0 * eps).min(0.9 * a);
            let c = g.lg(20.0 * eps, 10.0);
            ((a, b), (c, (c * asp(g, 1e-3)).max(2.0 * eps).min(c)))
        }
        // near one curve: a scaled copy, sizes within a few bands
        5 => {
            let a = g.lg(40.0 * eps, 1.0);
            let b = a * asp(g, 0.2);
            let s = |g: &mut G| g.r(-1.0, 1.0) * g.lg(0.5, 60.0) * eps;
            ((a, b), ((a + s(g)).max(3.0 * eps), (b + s(g)).max(3.0 * eps)))
        }
        // near equal curvature at the touch
        _ => {
            let a = g.lg(100.0 * eps, 10.0);
            ((a, a * asp(g, 0.05)), (1.0, asp(g, 0.05)))
        }
    };
    let (s, mut t) = (ang(g), ang(g));
    let mut y = y;
    if fam == 6 {
        let want = bend(x, s) * (1.0 + (if g.n(2) == 0 { -1.0 } else { 1.0 }) * g.lg(1e-6, 0.3));
        let f = bend(y, t) / want;
        y = (y.0 * f, y.1 * f);
    }
    if fam == 5 {
        t = s + g.r(-1.0, 1.0) * g.lg(1e-6, 0.5);
    }
    if !(y.0 > 0.0 && y.1 > 1.01 * eps && x.1 > 1.01 * eps && y.0 < 2e3) {
        return None;
    }
    let depth = if g.n(2) == 0 { 0.0 } else { g.r(-0.9, 0.9) } * eps;
    // inside where its bend is larger; both ways round
    let within = fam == 5 || fam == 6 || g.n(2) == 0;
    let (one, two) = (put(x, g.n(2) == 0, s, [0.0, 0.0], [0.0, 1.0]), put(y, g.n(2) == 0, t, [0.0, depth], [0.0, if within { 1.0 } else { -1.0 }]));
    Some(if g.n(2) == 0 { [one, two] } else { [two, one] })
}
pub fn place3(g: &mut G) -> At3 {
    if g.n(2) == 0 {
        return plain3();
    }
    let v = |g: &mut G| Vec3::new(g.r(-1.0, 1.0), g.r(-1.0, 1.0), g.r(-1.0, 1.0));
    let z = v(g).normalize();
    let w = v(g);
    let x = (w - z * w.dot(z)).normalize();
    let far = if g.n(2) == 0 { 0.0 } else { g.lg(1e-3, 1e3) };
    At3 { o: v(g).normalize() * far, x, y: z.cross(x), z }
}

fn count() -> usize {
    std::env::var("B5_N").ok().and_then(|s| s.parse().ok()).unwrap_or(2000)
}
fn runs_about(g: &mut G, curves: &[Curve3<f64>; 2], q: Point3<f64>) -> [(f64, f64); 2] {
    core::array::from_fn(|i| {
        let at = angle_of(&curves[i], q);
        (at - 0.5 * TAU, at + 0.5 * TAU)
    })
}

/// The sweep at `f64`: arcs for the judge, the rest for a comparison of trees.
fn b5_sweep() {
    for (ei, eps) in [1e-6, 1e-9, 1.37e-12].into_iter().enumerate() {
        let band = Band::new(eps, 10.0 * eps).unwrap();
        for fam in 0..7u64 {
            let mut g = G(seed() + 977 * fam + 31 * ei as u64);
            for i in 0..count() {
                let Some(o) = draw(&mut g, fam, eps) else { continue };
                let w = place3(&mut g);
                if std::env::var("B5_ONLY").is_ok_and(|s| !s.split(',').any(|s| s == format!("{fam}.{i}"))) { continue; }
                let curves = o.map(|o| o.curve(&w));
                let q = Point3::new(w.o.x, w.o.y, w.o.z);
                let runs = runs_about(&mut g, &curves, q);
                for swap in [false, true] {
                    let same = geom_core::lift::Stated(|x: f64| x);
                    let out = go(&curves, same, &|t| t, band, runs, swap);
                    println!("REST {fam} {ei} {i} {} {}", swap as u8, out.rest);
                    for ((arcs, others), side) in out.touches.iter().zip(&out.outside) {
                        for k in 0..2 {
                            say(&format!("f{fam}#{i}~{}", if side[k] { "O" } else { "I" }), eps, swap, k, &curves[k], &curves[1 - k], arcs[k], &others[k]);
                        }
                    }
                }
            }
        }
    }
}
/// A conic built at the scalar from its own numbers.
fn at<T: Real>(o: &O, f: &impl Fn(f64) -> T) -> Curve3<T> {
    let z = Vec3::new(f(0.0), f(0.0), f(if o.left { 1.0 } else { -1.0 }));
    let u = Vec3::new(f(o.u[0]), f(o.u[1]), f(0.0));
    let c = Point3::new(f(o.c[0]), f(o.c[1]), f(0.0));
    let (a, b) = o.ab;
    let size = |x: f64| geom_core::Size::fixture(x).lifted(&geom_core::lift::Stated(|x| f(x)));
    if a == b {
        Curve3::circle(c, z, size(a), u)
    } else {
        Curve3::Ellipse(geom::Ellipse::new(geom::Frame::new(c, z, u), size(a), size(b)))
    }
}
fn at_scalar<T: StoresFoot>(o: &[O; 2], f: &impl Fn(f64) -> T, band: Band, runs: [(f64, f64); 2]) -> Result<Vec<[[f64; 3]; 2]>, String> {
    let c = o.each_ref().map(|o| at(o, f));
    let s: Vec<_> = (0..2).map(|i| Span::new(&c[i], (f(runs[i].0), f(runs[i].1)))).collect();
    let m = |t: T| t.middle().unwrap_or(f64::NAN);
    let met = meet(&s[0], &s[1], band).map_err(|e| format!("{:?}", e.fault).chars().take(60).collect::<String>())?;
    Ok(met.points.iter().filter_map(|p| {
        let MeetingKind::Touch { parting: q } = p.kind else { return None };
        let [(a0, b0), (a1, b1)] = q.ends.map(|(a, b)| (m(a), m(b)));
        let (b0, b1) = if q.alike() { (b0, b1) } else { (b1, b0) };
        let on = |h: Hit<T>| match h { Hit::On { t, .. } => m(t), _ => f64::NAN };
        Some([[a0, on(p.on_a), a1], [b0, on(p.on_b), b1]])
    }).collect())
}
/// The same draws at the other scalars, at points: the arcs beside `f64`'s.
fn b5_scalars() {
    let mut worst = [0.0_f64; 3];
    let mut seen = [0usize; 3];
    let mut other = [0usize; 3];
    let mut time = [0.0_f64; 4];
    for eps in [1e-6, 1e-9] {
        let band = Band::new(eps, 10.0 * eps).unwrap();
        for fam in 0..7u64 {
            let mut g = G(0xABCD + fam);
            for i in 0..count() / 20 {
                let Some(o) = draw(&mut g, fam, eps) else { continue };
                let curves = o.map(|o| o.curve(&plain3()));
                let runs = runs_about(&mut g, &curves, Point3::new(0.0, 0.0, 0.0));
                let mut clock = |n: usize, t: std::time::Instant| time[n] += t.elapsed().as_secs_f64();
                let t = std::time::Instant::now();
                let base = at_scalar(&o, &|x| x, band, runs);
                clock(3, t);
                let t = std::time::Instant::now();
                let d = at_scalar(&o, &|x: f64| Dual64::new(x, (7.0 * x).sin()), band, runs);
                clock(0, t);
                let t = std::time::Instant::now();
                let iv = at_scalar(&o, &Interval::from_f64, band, runs);
                clock(1, t);
                let t = std::time::Instant::now();
                let sy = at_scalar(&o, &Sym::<Interval>::from_f64, band, runs);
                clock(2, t);
                for (n, got) in [&d, &iv, &sy].into_iter().enumerate() {
                    let (Ok(x), Ok(y)) = (&base, got) else {
                        if base.is_ok() != got.is_ok() { other[n] += 1; }
                        continue;
                    };
                    if x.len() != y.len() { other[n] += 1; continue; }
                    for (x, y) in x.iter().zip(y) {
                        seen[n] += 1;
                        for k in 0..2 { for j in 0..3 {
                            let off = (x[k][j] - y[k][j]).abs() / (x[k][2] - x[k][0]).abs();
                            if !(off < 1e-3) { println!("SCALAR {n} {eps:e} f{fam}#{i} k{k} j{j} {off:e} {:?} {:?} {:?}", x[k], y[k], o); }
                            worst[n] = worst[n].max(off);
                        } }
                    }
                }
            }
        }
    }
    println!("dual, interval, sym: worst {worst:?} seen {seen:?} answered otherwise {other:?} seconds (and f64) {time:?}");
}
/// The one-turn guard: near one curve, never `2e` apart or hardly. Run with `B5_SAY=1 B5_MUT=1`.
fn b5_near_one_curve() {
    for ratio in [2.4, 3.0, 5.0, 10.0, 30.0] {
        let eps = 1e-9;
        let e = ratio * eps;
        let band = Band::new(eps, e).unwrap();
        let mut g = G(0x7E57);
        for i in 0..count() * 4 {
            let a = g.lg(3.0 * e, 1e6 * e);
            let b = if g.n(3) == 0 { a } else { a * g.lg(0.2, 0.9999) };
            let (p, q) = (g.r(-2.5, 2.5) * e, g.r(-2.5, 2.5) * e);
            let y = (a + p, if g.n(3) == 0 { a + p } else { b + q });
            if y.0 < 1.5 * e || y.1 < 1.5 * e { continue; }
            let s = g.r(0.0, TAU);
            let t = s + g.r(-1.0, 1.0) * g.lg(1e-6, 1.0);
            let o = [put((a, b), true, s, [0.0, 0.0], [0.0, 1.0]), put(y, g.n(2) == 0, t, [0.0, 0.0], [0.0, 1.0])];
            let curves = o.map(|o| o.curve(&plain3()));
            let runs = runs_about(&mut g, &curves, Point3::new(0.0, 0.0, 0.0));
            let out = go(&curves, geom_core::lift::Stated(|x: f64| x), &|t| t, band, runs, g.n(2) == 0);
            println!("NEAR {ratio} {} {}", out.refused, out.touches.len());
            for ((arcs, others), side) in out.touches.iter().zip(&out.outside) { for k in 0..2 {
                if arcs[k][2] - arcs[k][0] > TAU * (1.0 + 1e-12) { println!("OVER ratio {ratio} {:e} {:?} others {:?}", arcs[k][2] - arcs[k][0] - TAU, o, others[k]); }
            } }
        }
    }
}
/// Boxes: a half-width on the centres and the semi-axes; each arc against members of the box.
fn b5_boxes() {
    let eps = 1e-9;
    for (zi, ratio) in [10.0, 3.0, 1.5].into_iter().enumerate() {
        let band = Band::new(eps, ratio * eps).unwrap();
        for fam in 0..7u64 {
            let mut g = G(seed() + 13 * fam + 7 * zi as u64);
            for i in 0..count() {
                let Some(mut o) = draw(&mut g, fam, eps) else { continue };
                let wide = g.lg(0.001, 0.45) * eps;
                let curves = o.map(|o| o.curve(&plain3()));
                let runs = runs_about(&mut g, &curves, Point3::new(0.0, 0.0, 0.0));
                // Only the numbers that are the shape's are widened, by their value.
                let which: Vec<f64> = o.iter().flat_map(|o| [o.c[0], o.c[1], o.ab.0, o.ab.1]).collect();
                let turned: Vec<f64> = o.iter().flat_map(|o| o.u).collect();
                let slack = if i % 2 == 0 { 0.0 } else { wide / o[0].ab.0.max(o[1].ab.0) };
                let used = which.clone();
                let lift = geom_core::lift::Stated(|x: f64| {
                    if used.contains(&x) && x != 0.0 && x != 1.0 { Interval::from_bounds(x - wide, x + wide) } else if slack > 0.0 && turned.contains(&x) && x != 0.0 && x.abs() != 1.0 { Interval::from_bounds(x - slack, x + slack) } else { Interval::from_f64(x) }
                });
                let out = go(&curves, &lift, &|t: Interval| t.middle().unwrap(), band, runs, false);
                if out.refused { println!("BOXREF {zi} f{fam} {:.0}", (wide / eps).log2()); }
                for ((arcs, others), side) in out.touches.iter().zip(&out.outside) {
                    for m in 0..6 {
                        let member = o.map(|o| {
                            let mut j = |x: f64, g: &mut G| if x == 0.0 || x == 1.0 { x } else { x + wide * if g.n(2) == 0 { -1.0 } else { 1.0 } };
                            let c = [j(o.c[0], &mut g), j(o.c[1], &mut g)];
                            let a = j(o.ab.0, &mut g);
                            let b = if o.ab.0 == o.ab.1 { a } else { j(o.ab.1, &mut g) };
                            let turn = slack * if g.n(2) == 0 { -1.0 } else { 1.0 };
                            O { c, ab: (a, b), u: [o.u[0] - turn * o.u[1], o.u[1] + turn * o.u[0]], left: o.left }.curve(&plain3())
                        });
                        for k in 0..2 {
                            say(&format!("box{ratio}:f{fam}#{i}.{m}w{:.3}~{}", wide / eps, if side[k] { "O" } else { "I" }), ratio * eps / 10.0, false, k, &member[k], &member[1 - k], arcs[k], &others[k]);
                        }
                    }
                }
            }
        }
    }
}
/// The one-turn guard: a conic flatter than the escalation, lying along a much larger one, is never
/// `2e` clear of it either way round. Run with `B5_MUT=1`.
fn b5_flat() {
    for eps in [1e-6, 1e-9] {
        let e = 10.0 * eps;
        let band = Band::new(eps, e).unwrap();
        let mut g = G(0xF1A7);
        for _ in 0..count() * 4 {
            let a = g.lg(8.0 * e, 1e4 * e);
            let b = g.r(0.3, 1.1) * e;
            let r = (a * a / e * g.lg(0.3, 1e3)).min(1e3).max(2.0 * a);
            let big = (r, if g.n(2) == 0 { r } else { r * g.r(0.3, 0.99) });
            let s = 0.25 * TAU + g.r(-1.0, 1.0) * g.lg(1e-6, 1.0);
            let o = [put((a, b), true, s, [0.0, 0.0], [0.0, 1.0]), put(big, g.n(2) == 0, g.r(0.0, TAU), [0.0, 0.0], [0.0, if g.n(2) == 0 { 1.0 } else { -1.0 }])];
            let curves = o.map(|o| o.curve(&plain3()));
            let runs = runs_about(&mut g, &curves, Point3::new(0.0, 0.0, 0.0));
            let out = go(&curves, geom_core::lift::Stated(|x: f64| x), &|t| t, band, runs, g.n(2) == 0);
            println!("FLAT {eps:e} {} {}", out.refused, out.touches.len());
            for ((arcs, others), side) in out.touches.iter().zip(&out.outside) { for k in 0..2 {
                let over = arcs[k][2] - arcs[k][0] - TAU;
                if over > -1e-9 { println!("WHOLE {eps:e} {over:e}"); }
                if over > 1e-9 { println!("OVER {eps:e} by {over:e} {:?} {:?} others {:?}", arcs[k], o, others[k]); }
            } }
        }
    }
}
/// A needle touched beside its tip, whose radius `b²/a` runs from far below the band to a few of it.
fn b5_tips() {
    for eps in [1e-6, 1e-9] {
        let band = Band::new(eps, 10.0 * eps).unwrap();
        for (ri, rho) in [1e-3, 1e-2, 0.03, 0.1, 0.3, 1.0, 3.0].into_iter().enumerate() {
            let mut g = G(0x71F5 + ri as u64);
            for i in 0..count() {
                let b = g.lg(2.0, 1000.0) * eps;
                let a = b * b / (rho * eps);
                if a > 20.0 || a < 3.0 * b { continue; }
                let c = g.lg(20.0 * eps, 1.0);
                let other = (c, if g.n(2) == 0 { c } else { (c * g.lg(0.02, 0.95)).max(2.0 * eps) });
                // within a few bands of the tip, measured across
                let s = g.r(-3.0, 3.0) * eps / b + if g.n(2) == 0 { 0.0 } else { 0.5 * TAU };
                let t = if g.n(2) == 0 { g.n(4) as f64 * 0.25 * TAU + g.r(-0.1, 0.1) } else { g.r(0.0, TAU) };
                let o = [put((a, b), true, s, [0.0, 0.0], [0.0, 1.0]), put(other, true, t, [0.0, 0.0], [0.0, -1.0])];
                let curves = o.map(|o| o.curve(&plain3()));
                let runs = runs_about(&mut g, &curves, Point3::new(0.0, 0.0, 0.0));
                let out = go(&curves, geom_core::lift::Stated(|x: f64| x), &|t| t, band, runs, g.n(2) == 0);
                for ((arcs, others), side) in out.touches.iter().zip(&out.outside) { for k in 0..2 { say(&format!("tip{rho}#{i}~{}", if side[k] { "O" } else { "I" }), eps, false, k, &curves[k], &curves[1 - k], arcs[k], &others[k]); } }
            }
        }
    }
}

fn seed() -> u64 { std::env::var("B5_SEED").ok().and_then(|s| s.parse().ok()).unwrap_or(0x9E37_79B9) }
fn main() {
    match std::env::args().nth(1).as_deref() {
        Some("sweep") => b5_sweep(), Some("scalars") => b5_scalars(), Some("near") => b5_near_one_curve(),
        Some("boxes") => b5_boxes(), Some("flat") => b5_flat(), Some("tips") => b5_tips(), Some("extra") => extra::run(), Some("tiny") => extra::tiny(), Some("lines") => extra::lines(), Some("atrest") => extra::atrest(), Some("chords") => extra::chords(), Some("boxes2") => extra::boxes2(), _ => panic!(),
    }
}
mod extra;
