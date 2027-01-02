//! Reviewer probe: a cone's tip on every partner, against a CSG ray oracle.
//! args: family seed0 seed1 [ops]
#![allow(clippy::all, clippy::unwrap_used, clippy::expect_used, clippy::panic)]
use core::f64::consts::PI;
use geom_core::{Affine3, Band, Point2, Point3, Tol, Vec3};
use sweep::Revolution;
use sweep::test_support::{finished, prism, revolved_about_y};
use topo::{AtRestBody, Body, BooleanResult, SolidContainment, intersect, subtract, union};

fn tol() -> Tol {
    Tol::witness()
}
struct Rng(u64);
impl Rng {
    fn n(&mut self) -> u64 {
        self.0 = self.0.wrapping_add(0x9E3779B97F4A7C15);
        let mut z = self.0;
        z = (z ^ (z >> 30)).wrapping_mul(0xBF58476D1CE4E5B9);
        z = (z ^ (z >> 27)).wrapping_mul(0x94D049BB133111EB);
        z ^ (z >> 31)
    }
    fn u(&mut self) -> f64 {
        (self.n() >> 11) as f64 / (1u64 << 53) as f64
    }
    fn r(&mut self, a: f64, b: f64) -> f64 {
        a + (b - a) * self.u()
    }
    fn pick<T: Copy>(&mut self, s: &[T]) -> T {
        s[(self.n() % s.len() as u64) as usize]
    }
    fn dir(&mut self) -> Vec3<f64> {
        loop {
            let v = Vec3::new(self.r(-1., 1.), self.r(-1., 1.), self.r(-1., 1.));
            let n = v.norm();
            if n > 0.1 && n < 1.0 {
                return v / n;
            }
        }
    }
}
#[derive(Clone)]
enum L {
    Ball(f64),
    /// about z, z in 0..h
    Rod(f64, f64),
    /// apex origin, about y, material below, height h, tan a, window
    Cone(f64, f64, f64),
    Box(Point3<f64>, Point3<f64>),
    Torus(f64, f64),
}
#[derive(Clone)]
enum S {
    Leaf(L, Affine3<f64>),
    And(Box<S>, Box<S>),
    Or(Box<S>, Box<S>),
    Less(Box<S>, Box<S>),
}
fn quad(a: f64, b: f64, c: f64, out: &mut Vec<f64>) {
    if a.abs() < 1e-14 {
        if b.abs() > 1e-14 {
            out.push(-c / b);
        }
        return;
    }
    let d = b * b - 4.0 * a * c;
    if d >= 0.0 {
        let q = d.sqrt();
        out.push((-b - q) / (2.0 * a));
        out.push((-b + q) / (2.0 * a));
    }
}
impl L {
    fn m(&self, p: Point3<f64>) -> f64 {
        match *self {
            L::Ball(r) => r - (p - Point3::origin()).norm(),
            L::Rod(r, h) => (r - p.x.hypot(p.y)).min(p.z).min(h - p.z),
            L::Cone(h, t, w) => {
                let c = t.atan().cos();
                let base = (c * (-p.y * t - p.x.hypot(p.z))).min(p.y + h);
                if w >= 2.0 * PI {
                    base
                } else {
                    let (s, co) = w.sin_cos();
                    let (a, b) = (-p.z, s * p.x + co * p.z);
                    base.min(if w > PI { a.max(b) } else { a.min(b) })
                }
            }
            L::Box(lo, hi) => (p.x - lo.x)
                .min(hi.x - p.x)
                .min(p.y - lo.y)
                .min(hi.y - p.y)
                .min(p.z - lo.z)
                .min(hi.z - p.z),
            L::Torus(rr, r) => r - (p.x.hypot(p.z) - rr).hypot(p.y),
        }
    }
    fn cuts(&self, o: Point3<f64>, d: Vec3<f64>, out: &mut Vec<f64>) {
        let mut pl = |a: f64, b: f64| {
            if b.abs() > 1e-14 {
                out.push(-a / b)
            }
        };
        match *self {
            L::Ball(r) => {
                let w = o - Point3::origin();
                quad(d.dot(d), 2.0 * w.dot(d), w.dot(w) - r * r, out)
            }
            L::Rod(r, h) => {
                pl(o.z, d.z);
                pl(o.z - h, d.z);
                quad(
                    d.x * d.x + d.y * d.y,
                    2.0 * (o.x * d.x + o.y * d.y),
                    o.x * o.x + o.y * o.y - r * r,
                    out,
                )
            }
            L::Cone(h, t, w) => {
                pl(o.y + h, d.y);
                if w < 2.0 * PI {
                    let (s, c) = w.sin_cos();
                    pl(o.z, d.z);
                    pl(s * o.x + c * o.z, s * d.x + c * d.z);
                }
                let t2 = t * t;
                quad(
                    d.x * d.x + d.z * d.z - t2 * d.y * d.y,
                    2.0 * (o.x * d.x + o.z * d.z - t2 * o.y * d.y),
                    o.x * o.x + o.z * o.z - t2 * o.y * o.y,
                    out,
                )
            }
            L::Box(lo, hi) => {
                pl(o.x - lo.x, d.x);
                pl(o.x - hi.x, d.x);
                pl(o.y - lo.y, d.y);
                pl(o.y - hi.y, d.y);
                pl(o.z - lo.z, d.z);
                pl(o.z - hi.z, d.z);
            }
            L::Torus(..) => {
                let mut t = -4.0;
                while t < 4.0 {
                    out.push(t);
                    t += 0.004;
                }
            }
        }
    }
    fn body(&self) -> Body<f64> {
        match *self {
            L::Ball(r) => revolved_about_y(
                vec![(Point2::new(0.0, -r), 1.0), (Point2::new(0.0, r), 0.0)],
                Revolution::Full,
                tol(),
            ),
            L::Rod(r, h) => prism(
                vec![(Point2::new(-r, 0.0), 1.0), (Point2::new(r, 0.0), 1.0)],
                h,
                tol(),
            ),
            L::Cone(h, t, w) => revolved_about_y(
                vec![
                    (Point2::new(0.0, -h), 0.0),
                    (Point2::new(h * t, -h), 0.0),
                    (Point2::new(0.0, 0.0), 0.0),
                ],
                if w >= 2.0 * PI {
                    Revolution::Full
                } else {
                    Revolution::Partial(w)
                },
                tol(),
            ),
            L::Box(lo, hi) => {
                topo::test_support::brick((lo.x, hi.x), (lo.y, hi.y), (lo.z, hi.z), tol())
            }
            L::Torus(rr, r) => revolved_about_y(
                vec![
                    (Point2::new(rr - r, 0.0), 1.0),
                    (Point2::new(rr + r, 0.0), 1.0),
                ],
                Revolution::Full,
                tol(),
            ),
        }
    }
}
impl S {
    /// inverse-mapped leaves
    fn m(&self, p: Point3<f64>) -> f64 {
        match self {
            S::Leaf(l, inv) => l.m(inv.transform_point(p)),
            S::And(a, b) => a.m(p).min(b.m(p)),
            S::Or(a, b) => a.m(p).max(b.m(p)),
            S::Less(a, b) => a.m(p).min(-b.m(p)),
        }
    }
    fn cuts(&self, o: Point3<f64>, d: Vec3<f64>, out: &mut Vec<f64>) {
        match self {
            S::Leaf(l, inv) => l.cuts(inv.transform_point(o), inv.transform_vec(d), out),
            S::And(a, b) | S::Or(a, b) | S::Less(a, b) => {
                a.cuts(o, d, out);
                b.cuts(o, d, out)
            }
        }
    }
    fn vol(&self, c: Point3<f64>, half: f64, n: usize) -> f64 {
        let (u, v, w) = frame(Vec3::new(0.31, 0.77, 0.52).normalize());
        let mut sum = 0.0;
        let h = 2.0 * half / n as f64;
        let mut ts = Vec::new();
        for i in 0..n {
            for j in 0..n {
                let o = c + u * (-half + (i as f64 + 0.5) * h) + v * (-half + (j as f64 + 0.5) * h);
                ts.clear();
                self.cuts(o, w, &mut ts);
                ts.sort_by(|a, b| a.partial_cmp(b).unwrap());
                for k in 1..ts.len() {
                    let l = ts[k] - ts[k - 1];
                    if l > 1e-13 && self.m(o + w * (0.5 * (ts[k] + ts[k - 1]))) > 0.0 {
                        sum += l;
                    }
                }
            }
        }
        sum * h * h
    }
}
fn frame(w: Vec3<f64>) -> (Vec3<f64>, Vec3<f64>, Vec3<f64>) {
    let a = if w.x.abs() < 0.7 {
        Vec3::unit_x()
    } else {
        Vec3::unit_y()
    };
    let u = w.cross(a).normalize();
    (u, w.cross(u), w)
}
/// rotation about the origin taking a to b, then spun about b
fn turn(a: Vec3<f64>, b: Vec3<f64>, spin: f64) -> Affine3<f64> {
    let c = a.cross(b);
    let ang = c.norm().atan2(a.dot(b));
    let ax = if c.norm() < 1e-12 {
        frame(a).0
    } else {
        c.normalize()
    };
    Affine3::rotation_about_axis(Point3::origin(), b, spin)
        * Affine3::rotation_about_axis(Point3::origin(), ax, ang)
}
fn tr(v: Vec3<f64>) -> Affine3<f64> {
    Affine3::translation(v)
}
type Solid = (AtRestBody<f64>, S);
fn leaf(l: L, m: Affine3<f64>) -> Solid {
    let b = finished("leaf", l.body(), tol());
    let b = topo::transform_rigid(&b, &geom_core::test_support::rigid(&m, tol())).unwrap();
    (finished("moved", b, tol()), S::Leaf(l, m.inverse()))
}
fn go(op: u8, a: &Solid, b: &Solid) -> (Result<BooleanResult<f64>, topo::BooleanError>, S) {
    let bx = |s: &S| Box::new(s.clone());
    match op {
        b'n' => (intersect(&a.0, &b.0, tol()), S::And(bx(&a.1), bx(&b.1))),
        b'u' => (union(&a.0, &b.0, tol()), S::Or(bx(&a.1), bx(&b.1))),
        _ => (subtract(&a.0, &b.0, tol()), S::Less(bx(&a.1), bx(&b.1))),
    }
}
fn build(op: u8, a: &Solid, b: &Solid) -> Option<Solid> {
    let (r, s) = go(op, a, b);
    Some((r.ok()?.body()?.body.clone(), s))
}
fn short(e: &dyn core::fmt::Debug) -> String {
    let s = format!("{e:?}");
    let mut o = String::new();
    let mut d = false;
    for c in s.chars() {
        if c.is_ascii_digit() {
            if !d {
                o.push('#');
            }
            d = true
        } else {
            d = false;
            o.push(c)
        }
    }
    o.chars()
        .take(std::env::var("LONG").map_or(230, |v| v.parse().unwrap()))
        .collect()
}
fn vol(b: &AtRestBody<f64>) -> f64 {
    topo::test_support::pinned_volume("probe", b, tol()).volume
}

/// checks a built body against its region; "" when right
fn check(
    b: Option<&AtRestBody<f64>>,
    s: &S,
    at: Point3<f64>,
    scale: f64,
    rng: &mut Rng,
) -> (f64, String) {
    let c = at + Vec3::new(0.0, 0.0, 0.0);
    let mut bad = String::new();
    let want = s.vol(c, 3.2 * scale, 260);
    let v = b.map_or(0.0, |b| {
        std::panic::catch_unwind(std::panic::AssertUnwindSafe(|| vol(b))).unwrap_or(f64::NAN)
    });
    if v.is_nan() {
        bad += " VOLPANIC";
    }
    if (v - want).abs() > 3e-3 * scale.powi(3) + 2e-3 * want {
        bad += &format!(" VOL {v} want {want}");
    }
    let Some(b) = b else { return (v, bad) };
    if let Err(e) = topo::validate_geometric(b, tol()) {
        bad += &format!(" TIER3 {}", short(&e.first()));
    }
    let band = Band::linear(tol()).unwrap();
    for k in 0..240 {
        let r = scale
            * if k % 2 == 0 {
                2.0 * rng.u()
            } else {
                10f64.powf(rng.r(-4.0, 0.3))
            };
        let p = at + rng.dir() * r;
        let m = s.m(p);
        if m.abs() < (1e-3 * r).max(1e3 * tol().eps()) {
            continue;
        }
        match topo::point_in_solid(b, p, band, tol()) {
            Ok(x) if (x == SolidContainment::In) == (m > 0.0) => {}
            Ok(x) => {
                bad += &format!(" POINT r {r:e} {x:?} m {m:e}");
                break;
            }
            Err(_) => {}
        }
    }
    (v, bad)
}

fn main() {
    let a: Vec<String> = std::env::args().collect();
    let fam = a[1].as_str();
    let (s0, s1): (u64, u64) = (a[2].parse().unwrap(), a[3].parse().unwrap());
    let eps = tol().eps();
    std::panic::set_hook(Box::new(|_| {}));
    for seed in s0..s1 {
        let r = std::panic::catch_unwind(|| one(fam, seed, eps));
        if let Err(e) = r {
            let m = e
                .downcast_ref::<String>()
                .cloned()
                .or(e.downcast_ref::<&str>().map(|s| s.to_string()))
                .unwrap_or_default();
            println!("{fam} {seed} SETUP | PANIC {}", short(&m));
        }
    }
}

fn one(fam: &str, seed: u64, eps: f64) {
    let mut g = Rng(seed.wrapping_mul(0x1234567) ^ 0xABCDEF);
    let alpha = g
        .pick(&[15.0, 30.0, 30.0, 45.0, 45.0, 60.0, 72.0f64])
        .to_radians();
    let t = alpha.tan();
    let h = 1.0f64.min(1.0 / t);
    let w = g.pick(&[2.0 * PI, 2.0 * PI, 2.0 * PI, 5.5, 4.0, 2.0, 1.0]);
    let scale = if fam == "small" {
        g.pick(&[1.0, 1e-1, 1e-2, 1e-3])
    } else {
        1.0
    };
    let off = eps
        * g.pick(&[
            0.0,
            0.0,
            0.0,
            0.5,
            -0.5,
            0.95,
            -0.95,
            1.0 - 6e-7,
            1.5,
            -1.5,
            3.0,
            -3.0,
            30.0,
            -30.0,
            1e3,
            -1e3,
        ]);
    let off = std::env::var("OFF").map_or(off, |v| v.parse::<f64>().unwrap() * eps);
    let world = if g.u() < 0.4 {
        Affine3::identity()
    } else {
        tr(Vec3::new(g.r(-2.0, 2.0), g.r(-2.0, 2.0), g.r(-2.0, 2.0)))
            * Affine3::rotation_about_axis(Point3::origin(), g.dir(), g.r(0.0, 6.0))
    };
    let apex = world.transform_point(Point3::origin());
    // the partner's inward normal at the tip, from the cone's outward axis +y
    let crit = PI / 2.0 - alpha;
    let tilt = match g.n() % 5 {
        0 => 0.0,
        1 => g.r(0.0, crit),
        2 => crit + g.pick(&[1.0, -1.0]) * 10f64.powf(g.r(-6.0, -1.0)),
        3 => PI - g.r(0.0, crit),
        _ => g.r(0.0, PI),
    };
    let az = g.r(0.0, 2.0 * PI);
    let m = Vec3::new(tilt.sin() * az.cos(), tilt.cos(), tilt.sin() * az.sin());
    // the coned operand
    let base = leaf(L::Cone(h * scale, t, w), world);
    let form = match fam {
        "pit" => 1,
        "glass" => 2,
        "horn" => 3,
        "two" => 4,
        _ => 0,
    };
    let c = match form {
        1 => {
            let b = leaf(
                L::Box(Point3::new(-1.7, -h, -1.7), Point3::new(1.7, 0.8, 1.7)),
                world,
            );
            build(b'd', &b, &base)
        }
        2 => {
            let u = leaf(
                L::Cone(h * g.r(0.3, 1.0), g.pick(&[t, t, 0.5 * t]), w),
                world * Affine3::rotation_about_axis(Point3::origin(), Vec3::unit_x(), PI),
            );
            build(b'u', &base, &u)
        }
        3 => {
            // a box whose edge or corner is the tip, joined on
            let lo = if g.u() < 0.5 {
                Point3::new(0.0, -h, 0.0)
            } else {
                Point3::new(0.0, -h, -0.9)
            };
            let b = leaf(
                L::Box(lo, Point3::new(0.9, g.pick(&[0.0, 0.0, 0.7]), 0.9)),
                world
                    * Affine3::rotation_about_axis(Point3::origin(), Vec3::unit_y(), g.r(0.0, 6.0)),
            );
            build(g.pick(&[b'u', b'd']), &base, &b)
        }
        _ => Some(base),
    };
    let Some(mut c) = c else {
        println!("{fam} {seed} SETUP | refused");
        return;
    };
    let r = g.r(0.3, 0.8) * scale;
    let kind = match fam {
        "plane" | "small" => 9,
        "torus" => 7,
        _ => g.n() % 6,
    };
    let contact = |x: Point3<f64>, n: Vec3<f64>, spin: f64| {
        world * tr(m * off) * turn(n, -m, spin) * tr(Point3::origin() - x)
    };
    let spin = g.pick(&[0.0, PI / 2.0, 1.0, g.0 as f64 % 6.0]);
    let th = g.pick(&[0.0, 0.0, 1.0, 2.0, g.0 as f64 % 6.0]);
    let mut name = String::new();
    let hs = match kind {
        0 | 1 => {
            let d = match g.n() % 4 {
                0 => Vec3::unit_x(),
                1 => Vec3::unit_y(),
                _ => g.dir(),
            };
            if kind == 0 {
                name += "ball";
                Some(leaf(L::Ball(r), contact(Point3::origin() + d * r, d, spin)))
            } else {
                name += "hollow";
                let mm = contact(Point3::origin() - d * r, d, spin);
                let b = leaf(
                    L::Box(Point3::new(-1.5, -1.5, -1.5), Point3::new(1.5, 1.5, 1.5)),
                    mm,
                );
                build(b'd', &b, &leaf(L::Ball(r), mm))
            }
        }
        2 | 3 => {
            let d = Vec3::new(th.cos(), th.sin(), 0.0);
            let z = g.pick(&[0.0, 0.7, 0.7, 1.0]);
            if kind == 2 {
                name += &format!("rod z{z} th{th:.1}");
                Some(leaf(
                    L::Rod(r, 1.6),
                    contact(Point3::new(d.x * r, d.y * r, z), d, spin),
                ))
            } else {
                name += &format!("bore z{z} th{th:.1}");
                let z = if z == 0.7 { 1.0 } else { 0.4 * z };
                let mm = contact(Point3::new(-d.x * r, -d.y * r, z), d, spin);
                let b = leaf(
                    L::Box(Point3::new(-1.5, -1.5, 0.0), Point3::new(1.5, 1.5, 1.6)),
                    mm,
                );
                build(
                    b'd',
                    &b,
                    &leaf(L::Rod(r, 2.6), mm * tr(Vec3::new(0.0, 0.0, -0.5))),
                )
            }
        }
        4 | 5 => {
            let t2 = g.pick(&[t, 0.4, 1.0, 1.7]);
            let hh = 1.0 / t2.max(0.7);
            let y = -hh * g.pick(&[0.5, 0.3]);
            let (e, a2) = (Vec3::new(th.cos(), 0.0, th.sin()), t2.atan());
            let x = Point3::new(0.0, y, 0.0) + e * (-y * t2);
            let n = e * a2.cos() + Vec3::unit_y() * a2.sin();
            if kind == 4 {
                name += "cone";
                Some(leaf(L::Cone(hh, t2, 2.0 * PI), contact(x, n, spin)))
            } else {
                name += "conebore";
                let mm = contact(x, -n, spin);
                let b = leaf(
                    L::Box(Point3::new(-1.7, -hh, -1.7), Point3::new(1.7, 0.6, 1.7)),
                    mm,
                );
                build(b'd', &b, &leaf(L::Cone(hh, t2, 2.0 * PI), mm))
            }
        }
        7 => {
            let n = Vec3::new(th.cos(), th.sin(), 0.0);
            name += "torus";
            Some(leaf(
                L::Torus(0.6, 0.25),
                contact(Point3::new(0.6, 0.0, 0.0) + n * 0.25, n, spin),
            ))
        }
        _ => {
            name += "box";
            let b = 1.6 * scale;
            let (x, z) = if g.u() < 0.6 {
                (0.3 * b, -0.2 * b)
            } else {
                (0.0, 0.1 * b)
            };
            Some(leaf(
                L::Box(
                    Point3::new(x - b, -2.0 * b, z - b),
                    Point3::new(x + b, 0.0, z + b),
                )
                .clone(),
                contact(Point3::origin(), Vec3::unit_y(), spin),
            ))
        }
    };
    let Some(hs) = hs else {
        println!("{fam} {seed} SETUP | partner refused");
        return;
    };
    if form == 4 {
        // a second tip on the same partner: the cone moved along the contact's own turn
        let c2 = leaf(
            L::Cone(h * 0.6, t, 2.0 * PI),
            world
                * tr(m * off)
                * Affine3::rotation_about_axis(
                    Point3::origin() + m * r,
                    frame(m).0,
                    g.pick(&[1.6, 2.2, 3.0]),
                )
                * tr(-m * off),
        );
        let Some(cc) = build(b'u', &c, &c2) else {
            println!("{fam} {seed} SETUP | two refused");
            return;
        };
        c = cc;
    }
    let tag = format!(
        "a{:.0} w{w:.1} {name} tilt {tilt:.6} crit{:+.1e} off {:.2}eps s{scale}",
        alpha.to_degrees(),
        tilt - crit,
        off / eps
    );
    if fam == "plane" || fam == "small" {
        let n = world.transform_vec(m);
        let plane = topo::test_support::split_plane(apex + n * off, n, tol());
        match std::panic::catch_unwind(std::panic::AssertUnwindSafe(|| {
            topo::splitting::split(&c.0, &plane, tol())
        })) {
            Err(_) => println!("{fam} {seed} split | PANIC {tag}"),
            Ok(Err(e)) => println!("{fam} {seed} split | {} ;; {tag}", short(&e)),
            Ok(Ok(sp)) => {
                // above = +n side
                let big = 1e3;
                let hl = |s: f64| {
                    S::Leaf(
                        L::Box(Point3::new(-big, -big, -big), Point3::new(big, 0.0, big)),
                        (world * tr(m * off) * turn(Vec3::unit_y(), m * -s, 0.0)).inverse(),
                    )
                };
                for (wd, b, s) in [
                    ("above", sp.above.body(), 1.0),
                    ("below", sp.below.body(), -1.0),
                ] {
                    let reg = S::And(Box::new(c.1.clone()), Box::new(hl(s)));
                    let (v, bad) = check(
                        b.map(|b| &**b).map(|_| b.unwrap()),
                        &reg,
                        apex,
                        scale,
                        &mut g,
                    );
                    println!(
                        "{fam} {seed} split-{wd} | OK{} ;; {v:.9} {tag}",
                        if bad.is_empty() {
                            String::new()
                        } else {
                            format!(" WRONG{bad}")
                        }
                    );
                }
            }
        }
    }
    let mut vs = [f64::NAN; 6];
    let mut third = None;
    for (i, (nm, op, sw)) in [
        ("c^h", b'n', false),
        ("h^c", b'n', true),
        ("c+h", b'u', false),
        ("h+c", b'u', true),
        ("c-h", b'd', false),
        ("h-c", b'd', true),
    ]
    .into_iter()
    .enumerate()
    {
        let (x, y) = if sw { (&hs, &c) } else { (&c, &hs) };
        match std::panic::catch_unwind(std::panic::AssertUnwindSafe(|| go(op, x, y))) {
            Err(_) => println!("{fam} {seed} {nm} | PANIC ;; {tag}"),
            Ok((Err(e), _)) => println!("{fam} {seed} {nm} | {} ;; {tag}", short(&e)),
            Ok((Ok(b), s)) => {
                let bb = b.body().map(|b| b.body.clone());
                let (v, bad) = check(bb.as_ref(), &s, apex, scale, &mut g);
                vs[i] = v;
                println!(
                    "{fam} {seed} {nm} | OK{} ;; {v:.9} {tag}",
                    if bad.is_empty() {
                        String::new()
                    } else {
                        format!(" WRONG{bad}")
                    }
                );
                if let Some(bb) = bb {
                    if third.is_none() || g.u() < 0.3 {
                        third = Some((bb, s, nm));
                    }
                }
            }
        }
    }
    let (va, vb) = (vol(&c.0), vol(&hs.0));
    let n = if vs[0].is_nan() { vs[1] } else { vs[0] };
    if !n.is_nan() {
        for (i, w) in [
            (0, n),
            (1, n),
            (2, va + vb - n),
            (3, va + vb - n),
            (4, va - n),
            (5, vb - n),
        ] {
            if !vs[i].is_nan() && (vs[i] - w).abs() > 1e-7 + 300.0 * eps {
                println!("{fam} {seed} SUM{i} | WRONG {} want {w} ;; {tag}", vs[i]);
            }
        }
    }
    // a further operation on a result, near the tip
    if let Some((bb, s, nm)) = third {
        let q = match g.n() % 3 {
            0 => leaf(
                L::Box(
                    Point3::new(-0.21, -0.17, -0.23),
                    Point3::new(0.19, 0.22, 0.26),
                ),
                world * turn(Vec3::unit_y(), g.dir(), 0.3),
            ),
            1 => {
                let b = 2.5;
                leaf(
                    L::Box(Point3::new(-b, 0.0, -b), Point3::new(b, 2.0 * b, b)),
                    world * turn(Vec3::unit_y(), g.dir(), 0.3),
                )
            }
            _ => leaf(
                L::Ball(0.33),
                world * tr(g.dir() * g.pick(&[0.05, 0.33, 0.33])),
            ),
        };
        let bs = (bb, s);
        for (o, op) in [("^", b'n'), ("-", b'd'), ("+", b'u')] {
            match std::panic::catch_unwind(std::panic::AssertUnwindSafe(|| go(op, &bs, &q))) {
                Err(_) => println!("{fam} {seed} ({nm}){o}q | PANIC ;; {tag}"),
                Ok((Err(e), _)) => println!("{fam} {seed} ({nm}){o}q | {} ;; {tag}", short(&e)),
                Ok((Ok(b), s)) => {
                    let (v, bad) = check(b.body().map(|b| &b.body), &s, apex, scale, &mut g);
                    println!(
                        "{fam} {seed} ({nm}){o}q | OK{} ;; {v:.9} {tag}",
                        if bad.is_empty() {
                            String::new()
                        } else {
                            format!(" WRONG{bad}")
                        }
                    );
                }
            }
        }
    }
}
