//! Reviewer probe: a ball, a frustum, a ring and a parallel post against a leaned post, four operations against a quadrature of its own.
#![allow(
    clippy::all,
    clippy::pedantic,
    clippy::disallowed_methods,
    missing_docs
)]
use geom_core::{Affine3, Arc2, Point2, Point3, RigidMotion, Tol, Vec2, Vec3};
use profile::{Profile, RawLoop, Segment, SketchPlane};
use std::collections::BTreeMap;
use std::f64::consts::{PI, TAU};
use std::panic::{AssertUnwindSafe, catch_unwind};
use sweep::{Extrusion, extrude};
use topo::test_support::resolution;
use topo::{AtRestBody, BooleanResult, ContactRecords};
struct Rng(u64);
impl Rng {
    fn next(&mut self) -> f64 {
        self.0 = self.0.wrapping_add(0x9E3779B97F4A7C15);
        let mut z = self.0;
        z = (z ^ (z >> 30)).wrapping_mul(0xBF58476D1CE4E5B9);
        z = (z ^ (z >> 27)).wrapping_mul(0x94D049BB133111EB);
        ((z ^ (z >> 31)) >> 11) as f64 / (1u64 << 53) as f64
    }
    fn r(&mut self, a: f64, b: f64) -> f64 {
        a + (b - a) * self.next()
    }
    fn pick(&mut self, v: &[f64]) -> f64 {
        v[(self.next() * v.len() as f64) as usize]
    }
    fn unit(&mut self) -> Vec3<f64> {
        loop {
            let v = Vec3::new(self.r(-1.0, 1.0), self.r(-1.0, 1.0), self.r(-1.0, 1.0));
            if (0.1..1.0).contains(&v.norm()) {
                return v.normalize();
            }
        }
    }
}
fn env<T: std::str::FromStr>(k: &str, d: T) -> T {
    std::env::var(k)
        .ok()
        .and_then(|s| s.parse().ok())
        .unwrap_or(d)
}
/// A disc of radius r in the plane (x, y) at o, swept along v (not square to it).
#[derive(Clone, Copy, Debug)]
struct Rod {
    o: Point3<f64>,
    x: Vec3<f64>,
    y: Vec3<f64>,
    v: Vec3<f64>,
    r: f64,
}
impl Rod {
    fn vol(&self) -> f64 {
        PI * self.r * self.r * self.x.cross(self.y).dot(self.v)
    }
    /// [t0, t1] of p + t d inside, t in [0,1]
    fn chord(&self, p: Point3<f64>, d: Vec3<f64>) -> f64 {
        let n = self.x.cross(self.y);
        let nv = n.dot(self.v);
        let q = p - self.o;
        let (h0, h1) = (q.dot(n) / nv, d.dot(n) / nv);
        let (a0, a1) = (q - self.v * h0, d - self.v * h1);
        let (ax, ay, bx, by) = (
            a0.dot(self.x),
            a0.dot(self.y),
            a1.dot(self.x),
            a1.dot(self.y),
        );
        let (mut lo, mut hi) = (0.0f64, 1.0f64);
        if h1.abs() > 1e-14 {
            let (s, t) = ((0.0 - h0) / h1, (1.0 - h0) / h1);
            lo = lo.max(s.min(t));
            hi = hi.min(s.max(t));
        } else if !(0.0..=1.0).contains(&h0) {
            return 0.0;
        }
        let (a, b, c) = (
            bx * bx + by * by,
            ax * bx + ay * by,
            ax * ax + ay * ay - self.r * self.r,
        );
        if a > 1e-28 {
            let q = b * b - a * c;
            if q <= 0.0 {
                return 0.0;
            }
            let s = q.sqrt();
            lo = lo.max((-b - s) / a);
            hi = hi.min((-b + s) / a);
        } else if c > 0.0 {
            return 0.0;
        }
        (hi - lo).max(0.0)
    }
    fn meet(&self, o: &Rod, n: usize) -> f64 {
        let nv = self.x.cross(self.y).dot(self.v);
        let mut sum = 0.0;
        for i in 0..n {
            let al = PI * (i as f64 + 0.5) / n as f64;
            let (s, c) = al.sin_cos();
            for j in 0..n {
                let be = PI * (j as f64 + 0.5) / n as f64;
                let (sb, cb) = be.sin_cos();
                let p = self.o + self.x * (self.r * c) + self.y * (self.r * s * cb);
                sum += o.chord(p, self.v) * s * s * sb;
            }
        }
        sum * (PI / n as f64).powi(2) * self.r * self.r * nv
    }
    fn body(&self, tol: Tol) -> AtRestBody<f64> {
        let z = self.x.cross(self.y);
        let disc = RawLoop::new([(
            Point2::new(self.r, 0.0),
            Segment::Arc(Arc2 {
                centre: Point2::new(0.0, 0.0),
                radius: self.r,
                sweep: TAU,
            }),
        )]);
        let disc = Profile::new(SketchPlane::xy(), vec![disc])
            .validate(tol)
            .unwrap();
        let b = extrude(
            &disc,
            Extrusion::Vector(Vec3::new(
                self.v.dot(self.x),
                self.v.dot(self.y),
                self.v.dot(z),
            )),
            tol,
        )
        .unwrap()
        .body
        .into_body();
        let b = sweep::test_support::finished("rod", b, tol);
        let m = Affine3::from_parts(
            geom_core::Mat3::from_cols(self.x, self.y, z),
            self.o - Point3::origin(),
        );
        let m: RigidMotion<f64> = geom_core::test_support::rigid(&m, tol);
        b.moved_by(&topo::Isometry::Proper(m), tol).unwrap()
    }
}
fn frame(z: Vec3<f64>, g: &mut Rng) -> (Vec3<f64>, Vec3<f64>) {
    let x = z.cross(g.unit()).normalize();
    (x, z.cross(x))
}
/// A rod with this axis direction, lean ratio, reach and centre.
fn rod(
    g: &mut Rng,
    axis: Vec3<f64>,
    r: f64,
    ratio: f64,
    long: f64,
    mid: Point3<f64>,
    lean: Option<Vec3<f64>>,
) -> Rod {
    let side = lean.unwrap_or_else(|| frame(axis, g).0);
    let c = 1.0 / ratio;
    let z = axis * c + side * (1.0 - c * c).sqrt();
    let (x, y) = frame(z, g);
    Rod {
        o: mid - axis * (0.5 * long),
        x,
        y,
        v: axis * long,
        r,
    }
}

/// Convex or not, a tool by its chord with a line p + t d, t in [0, 1]: the length inside.
#[derive(Clone, Copy, Debug)]
enum Tool {
    Ball(Point3<f64>, f64),
    Frustum {
        o: Point3<f64>,
        a: Vec3<f64>,
        z: [f64; 2],
        r: [f64; 2],
    },
    Ring {
        o: Point3<f64>,
        a: Vec3<f64>,
        r: [f64; 2],
    },
    Post(Rod),
}
fn quad(a: f64, b: f64, c: f64) -> Option<[f64; 2]> {
    let q = b * b - a * c;
    if q <= 0.0 || a.abs() < 1e-300 {
        None
    } else {
        let s = q.sqrt();
        let (x, y) = ((-b - s) / a, (-b + s) / a);
        Some([x.min(y), x.max(y)])
    }
}
impl Tool {
    fn chord(&self, p: Point3<f64>, d: Vec3<f64>) -> f64 {
        match *self {
            Tool::Ball(c, r) => {
                let q = p - c;
                quad(d.dot(d), q.dot(d), q.dot(q) - r * r)
                    .map_or(0.0, |[x, y]| (y.min(1.0) - x.max(0.0)).max(0.0))
            }
            Tool::Post(rod) => rod.chord(p, d),
            Tool::Frustum { o, a, z, r } => {
                let q = p - o;
                let (h, k) = (q.dot(a), d.dot(a));
                let (mut lo, mut hi) = (0.0f64, 1.0f64);
                if k.abs() > 1e-14 {
                    let (s, t) = ((z[0] - h) / k, (z[1] - h) / k);
                    lo = lo.max(s.min(t));
                    hi = hi.min(s.max(t));
                } else if h < z[0] || h > z[1] {
                    return 0.0;
                }
                if hi <= lo {
                    return 0.0;
                }
                let m = (r[1] - r[0]) / (z[1] - z[0]);
                let (r0, r1) = (r[0] + m * (h - z[0]), m * k);
                let (u, v) = (q - a * h, d - a * k);
                // |u + t v|^2 - (r0 + t r1)^2 < 0, r > 0 on [lo, hi]
                let (aa, bb, cc) = (v.dot(v) - r1 * r1, u.dot(v) - r0 * r1, u.dot(u) - r0 * r0);
                let inside = |t: f64| aa * t * t + 2.0 * bb * t + cc < 0.0;
                let mut cuts = vec![lo];
                if let Some(x) = quad(aa, bb, cc) {
                    for x in x {
                        if x > lo && x < hi {
                            cuts.push(x)
                        }
                    }
                }
                cuts.push(hi);
                cuts.windows(2)
                    .filter(|w| inside(0.5 * (w[0] + w[1])))
                    .map(|w| w[1] - w[0])
                    .sum()
            }
            Tool::Ring { o, a, r } => {
                let n = 400;
                let f = |t: f64| {
                    let q = p + d * t - o;
                    let z = q.dot(a);
                    let rr = (q - a * z).norm();
                    (rr - r[0]).hypot(z) - r[1]
                };
                let mut sum = 0.0;
                let mut prev = f(0.0);
                let h = 1.0 / n as f64;
                for i in 1..=n {
                    let c = f(i as f64 * h);
                    sum += match (prev < 0.0, c < 0.0) {
                        (true, true) => h,
                        (false, false) => 0.0,
                        (true, false) => h * prev / (prev - c),
                        (false, true) => h * c / (c - prev),
                    };
                    prev = c;
                }
                sum
            }
        }
    }
    fn vol(&self) -> f64 {
        match *self {
            Tool::Ball(_, r) => 4.0 / 3.0 * PI * r * r * r,
            Tool::Post(r) => r.vol(),
            Tool::Ring { r, .. } => 2.0 * PI * PI * r[0] * r[1] * r[1],
            Tool::Frustum { z, r, .. } => {
                PI * (z[1] - z[0]) * (r[0] * r[0] + r[0] * r[1] + r[1] * r[1]) / 3.0
            }
        }
    }
    fn body(&self, x: Vec3<f64>, tol: Tol) -> AtRestBody<f64> {
        let place = |b: AtRestBody<f64>, o: Point3<f64>, a: Vec3<f64>| {
            let m = Affine3::from_parts(
                geom_core::Mat3::from_cols(x, a, x.cross(a)),
                o - Point3::origin(),
            );
            let m: RigidMotion<f64> = geom_core::test_support::rigid(&m, tol);
            b.moved_by(&topo::Isometry::Proper(m), tol).unwrap()
        };
        let turned = |v: Vec<(f64, f64, f64)>| {
            let v = v
                .into_iter()
                .map(|(x, y, b)| (Point2::new(x, y), b))
                .collect();
            sweep::test_support::finished(
                "t",
                sweep::test_support::revolved_about_y(v, sweep::Revolution::Full, tol),
                tol,
            )
        };
        match *self {
            Tool::Ball(c, r) => place(
                sweep::test_support::finished(
                    "ball",
                    sweep::test_support::ball_poled_z(r, Vec3::new(0.0, 0.0, 0.0), tol),
                    tol,
                ),
                c,
                x.cross(Vec3::new(0.3, 0.2, 0.9)).normalize(),
            ),
            Tool::Post(r) => r.body(tol),
            Tool::Frustum { o, a, z, r } => place(
                turned(vec![
                    (0.0, z[0], 0.0),
                    (r[0], z[0], 0.0),
                    (r[1], z[1], 0.0),
                    (0.0, z[1], 0.0),
                ]),
                o,
                a,
            ),
            Tool::Ring { o, a, r } => place(
                turned(vec![(r[0] + r[1], 0.0, 1.0), (r[0] - r[1], 0.0, 1.0)]),
                o,
                a,
            ),
        }
    }
}
#[test]
fn tools() {
    let tol = Tol::witness();
    let (n, seed, quad): (usize, u64, usize) =
        (env("RB_N", 40), env("RB_SEED", 1), env("RB_QUAD", 1000));
    let only: i64 = env("RB_ONLY", -1);
    let kinds: String = env("RB_KIND", "bfrp".into());
    let mut tally: BTreeMap<String, usize> = BTreeMap::new();
    for i in 0..n {
        if only >= 0 && only != i as i64 || i % env("RB_OF", 1usize) != env("RB_PART", 0usize) {
            continue;
        }
        let mut g = Rng(seed * 1_000_003 + i as u64 * 7919);
        let q = if env("RB_ROUND", 0) == 1 {
            g.next();
            1.0
        } else {
            g.pick(&[1.05, 1.5, 3.0, 6.0])
        };
        let a = g.unit();
        let long = g.r(1.5, 3.0);
        let post = rod(&mut g, a, 1.0, q, long, Point3::origin(), None);
        let thin = 1.0 / q;
        // a point about the wall
        let al = g.r(0.0, TAU);
        let off = (post.x * al.cos() + post.y * al.sin()) * g.pick(&[0.0, 0.6, 1.0, 1.15]);
        let at = Point3::origin() + (off - a * off.dot(a)) + a * g.r(-0.3, 0.3) * long;
        let kind = kinds.as_bytes()[(g.next() * kinds.len() as f64) as usize] as char;
        let ax = if g.next() < 0.3 { a } else { g.unit() };
        let tool = match kind {
            'b' => Tool::Ball(at, g.pick(&[0.3 * thin, 0.9 * thin, 1.5 * thin, 0.6, 1.2])),
            'f' => {
                let l = g.r(0.5, 3.0);
                let r0 = g.r(0.1, 0.8);
                Tool::Frustum {
                    o: at,
                    a: ax,
                    z: [-0.5 * l, 0.5 * l],
                    r: [r0, r0 * g.pick(&[0.3, 0.7, 1.4])],
                }
            }
            'r' => {
                let m = g.r(0.4, 1.5);
                let o = at + ax.cross(g.unit()).normalize() * m;
                Tool::Ring {
                    o,
                    a: ax,
                    r: [m, m * g.pick(&[0.15, 0.3, 0.6])],
                }
            }
            _ => {
                let l = long * g.pick(&[0.5, 1.0, 1.4]);
                let q2 = g.pick(&[1.0, 1.2, 2.5]);
                let rr = g.r(0.2, 1.2);
                let c = at;
                let mut t = rod(&mut g, a, rr, q2, l, c, None);
                if g.next() < 0.3 {
                    t = post;
                    t.r = rr;
                    t.v = a * l;
                    t.o = c - a * (0.5 * l);
                }
                Tool::Post(t)
            }
        };
        let x = ax.cross(g.unit()).normalize();
        let what = format!("{i} {kind} ratio {q} {tool:?} post {:?}", post);
        let (pa, pb) = match catch_unwind(AssertUnwindSafe(|| (post.body(tol), tool.body(x, tol))))
        {
            Ok(x) => x,
            Err(_) => {
                println!("BUILD PANIC {what}");
                continue;
            }
        };
        let meet = |n: usize| {
            let nv = post.x.cross(post.y).dot(post.v);
            let mut sum = 0.0;
            for i in 0..n {
                let al = PI * (i as f64 + 0.5) / n as f64;
                let (s, c) = al.sin_cos();
                for j in 0..n {
                    let be = PI * (j as f64 + 0.5) / n as f64;
                    let (sb, cb) = be.sin_cos();
                    sum += tool.chord(
                        post.o + post.x * (post.r * c) + post.y * (post.r * s * cb),
                        post.v,
                    ) * s
                        * s
                        * sb;
                }
            }
            sum * (PI / n as f64).powi(2) * post.r * post.r * nv
        };
        let quad = if kind == 'r' { quad / 3 } else { quad };
        let (m1, m2) = (meet(quad), meet(quad * 2 / 3));
        let own = (m1 - m2).abs().max(1e-6 * m1) + if kind == 'r' { 2e-5 * m1 } else { 0.0 };
        let (va, vb) = (post.vol(), tool.vol());
        for (op, want) in [
            ("meet", m1),
            ("union", va + vb - m1),
            ("cut", va - m1),
            ("rcut", vb - m1),
        ] {
            if !env("RB_OPS", String::from("meet union cut rcut"))
                .split(' ')
                .any(|o| o == op)
            {
                continue;
            }
            let t = std::time::Instant::now();
            let made = catch_unwind(AssertUnwindSafe(|| match op {
                "meet" => topo::intersect(&pa, &pb, tol),
                "union" => topo::union(&pa, &pb, tol),
                "cut" => topo::subtract(&pa, &pb, tol),
                _ => topo::subtract(&pb, &pa, tol),
            }));
            let secs = t.elapsed().as_secs_f64();
            let mut say = |k: String| *tally.entry(format!("{kind} {k}")).or_default() += 1;
            match made {
                Err(_) => {
                    say("PANIC".into());
                    println!("PANIC {op} {what}")
                }
                Ok(Err(e)) => {
                    if only >= 0 {
                        println!("{e:?}")
                    }
                    let e = e.to_string();
                    say(format!(
                        "refused {}",
                        e.chars().take(150).collect::<String>()
                    ));
                    println!(
                        "REFUSED {op} {what} {secs:.0}s: {}",
                        e.chars().take(300).collect::<String>()
                    )
                }
                Ok(Ok(BooleanResult::Body(r))) => {
                    println!("done {op} {i} {secs:.0}s");
                    if let Err(e) = topo::validate_pseudomanifold(&r.body, &r.contacts(), tol) {
                        say("INVALID".into());
                        println!(
                            "INVALID {op} {what} {}",
                            format!("{e:?}").chars().take(400).collect::<String>()
                        );
                    }
                    let m = [1e-5, 1e-2].into_iter().find_map(|q| {
                        topo::mass_properties(&r.body, tol, resolution(q))
                            .ok()
                            .and_then(|x| x.met().ok())
                    });
                    match m {
                        Some(m) => {
                            let d = (m.volume - want).abs();
                            if d > m.volume_pad + 5.0 * own + 1e-9 {
                                say("WRONG VOLUME".into());
                                println!(
                                    "WRONG {op} {what}: got {} want {want} d {d:e} pad {:e} own {own:e}",
                                    m.volume, m.volume_pad
                                )
                            } else {
                                say("ok".into())
                            }
                        }
                        None => {
                            say("unmeasured".into());
                            println!("UNMEASURED {op} {what}")
                        }
                    }
                }
                Ok(Ok(_)) => {
                    if want.abs() > 5.0 * own + 1e-9 {
                        say("EMPTY WRONG".into());
                        println!("EMPTY {op} {what} want {want}")
                    } else {
                        say("empty ok".into())
                    }
                }
            }
        }
    }
    for (k, v) in &tally {
        println!("  {v:5} {k}");
    }
}
/// A ball let into a post's flank at half height, its seam turned round: elliptic (leaned) and round posts.
#[test]
fn ball_turned() {
    let tol = Tol::witness();
    let (r, out): (f64, f64) = (env("RB_R", 0.15), env("RB_OUT", 0.0));
    for lean in [0.0, 0.3, 1.0] {
        let v = Vec3::new(lean, 0.0, 2.0);
        let post = Rod {
            o: Point3::new(-0.5 * lean, 0.0, -1.0),
            x: Vec3::unit_x(),
            y: Vec3::unit_y(),
            v,
            r: 1.0,
        };
        let p = post.body(tol);
        for side in [1.9, 4.0] {
            for k in 0..6 {
                let c = Point3::new(
                    (1.0 + out) * f64::cos(side),
                    (1.0 + out) * f64::sin(side),
                    0.0,
                );
                let tool = Tool::Ball(c, r);
                let a = 0.2 + TAU * k as f64 / 6.0;
                let x =
                    (Vec3::unit_x() * a.cos() + Vec3::unit_y() * a.sin() + Vec3::unit_z() * 0.3)
                        .normalize();
                let b = tool.body(x, tol);
                for (op, made) in [
                    ("meet", topo::intersect(&p, &b, tol)),
                    ("cut", topo::subtract(&p, &b, tol)),
                ] {
                    println!(
                        "lean {lean} at {side} turn {k} {op}: {}",
                        match made {
                            Err(e) => format!(
                                "REFUSED {}",
                                format!("{e:?}: {e}").chars().take(260).collect::<String>()
                            ),
                            Ok(BooleanResult::Body(r)) => format!(
                                "ok {:?}",
                                topo::mass_properties(&r.body, tol, resolution(1e-4))
                                    .ok()
                                    .and_then(|x| x.met().ok())
                                    .map(|m| m.volume)
                            ),
                            Ok(_) => "empty".into(),
                        }
                    );
                }
            }
        }
    }
}
/// The area a circle of radius `r` shares with the unit one at distance `d`.
fn lens1(d: f64, r: f64) -> f64 {
    if r <= 0.0 || d >= 1.0 + r {
        return 0.0;
    }
    if d <= 1.0 - r {
        return PI * r * r;
    }
    let (a, b) = (
        ((d * d + r * r - 1.0) / (2.0 * d * r))
            .clamp(-1.0, 1.0)
            .acos(),
        ((d * d + 1.0 - r * r) / (2.0 * d)).clamp(-1.0, 1.0).acos(),
    );
    r * r * (a - a.sin() * a.cos()) + b - b.sin() * b.cos()
}
/// A ball let into a leaned post's flank and into a leaned bore's, four operations, against slices square to `z`.
#[test]
fn ball_let_in_mine() {
    let tol = Tol::witness();
    let eps = tol.eps();
    let (turns, seed): (usize, u64) = (env("RB_N", 6), env("RB_SEED", 1));
    let (lean_only, bore): (f64, u32) = (env("RB_LEAN", -1.0), env("RB_BORE", 0));
    let mut g = Rng(seed * 7919 + 5);
    let mut tally: BTreeMap<String, usize> = BTreeMap::new();
    let r: f64 = env("RB_R", 0.15);
    for lean in [0.0, 0.3, 1.0, 4.0, 12.0] {
        if lean_only >= 0.0 && lean != lean_only {
            continue;
        }
        let post = Rod {
            o: Point3::new(-0.5 * lean, 0.0, -1.0),
            x: Vec3::unit_x(),
            y: Vec3::unit_y(),
            v: Vec3::new(lean, 0.0, 2.0),
            r: 1.0,
        };
        let p = post.body(tol);
        let block = if bore == 1 {
            let rad = 3.0 + lean;
            let h = 0.9;
            let b = Rod {
                o: Point3::new(0.0, 0.0, -h),
                x: Vec3::unit_x(),
                y: Vec3::unit_y(),
                v: Vec3::new(0.0, 0.0, 2.0 * h),
                r: rad,
            };
            match topo::subtract(&b.body(tol), &p, tol) {
                Ok(BooleanResult::Body(q)) => {
                    Some((q.body, PI * rad * rad * 2.0 * h - PI * 2.0 * h))
                }
                other => {
                    println!("NO BLOCK lean {lean} {other:?}");
                    None
                }
            }
        } else {
            None
        };
        // off the seam by a hair, across it, and round it; mid height, all but at the end, and just off it
        for (angle, z, out) in [
            (0.152, 0.0, 0.0),
            (0.0, 0.0, 0.0),
            (4.0, 0.0, 0.0),
            (1.9, 0.1, 0.05),
            (3.0, 0.0, -0.1),
            (
                1.2,
                if bore == 1 {
                    0.9 - r - 1e-3
                } else {
                    1.0 - r - 1e-3
                },
                0.0,
            ),
            (
                2.5,
                if bore == 1 {
                    -0.9 + r + 1e-5
                } else {
                    -1.0 + r + 1e-5
                },
                0.0,
            ),
        ] {
            for turn in 0..turns {
                let x = if turn == 0 {
                    Vec3::unit_z()
                } else if turn == 1 {
                    post.v.normalize()
                } else {
                    g.unit()
                };
                let c = Point3::new(
                    0.5 * lean * z + (1.0 + out) * f64::cos(angle),
                    (1.0 + out) * f64::sin(angle),
                    z,
                );
                let n = 40_000;
                let shared = (0..n)
                    .map(|k| {
                        let t = PI * (k as f64 + 0.5) / n as f64;
                        let h = z - r * t.cos();
                        lens1((c.x - 0.5 * lean * h).hypot(c.y), r * t.sin()) * r * t.sin() * PI
                            / n as f64
                    })
                    .sum::<f64>();
                let whole = 4.0 / 3.0 * PI * r.powi(3);
                let (wall, wv, meet) = match &block {
                    Some((b, v)) => (b, *v, whole - shared),
                    None => (&p, 2.0 * PI, shared),
                };
                if bore == 1 && block.is_none() {
                    continue;
                }
                let ball = Tool::Ball(c, r).body(x, tol);
                for (op, want, made) in [
                    (
                        "meet",
                        meet,
                        catch_unwind(AssertUnwindSafe(|| topo::intersect(wall, &ball, tol))),
                    ),
                    (
                        "union",
                        wv + whole - meet,
                        catch_unwind(AssertUnwindSafe(|| topo::union(wall, &ball, tol))),
                    ),
                    (
                        "cut",
                        wv - meet,
                        catch_unwind(AssertUnwindSafe(|| topo::subtract(wall, &ball, tol))),
                    ),
                    (
                        "rcut",
                        whole - meet,
                        catch_unwind(AssertUnwindSafe(|| topo::subtract(&ball, wall, tol))),
                    ),
                ] {
                    let what = format!(
                        "{op} lean {lean} angle {angle} z {z} out {out} turn {turn} pole {:.3} {:.3} {:.3}",
                        x.x, x.y, x.z
                    );
                    let key = match made {
                        Err(_) => {
                            println!("PANIC {what}");
                            "PANIC".to_string()
                        }
                        Ok(Err(e)) => {
                            println!(
                                "REFUSED {what}: {}",
                                format!("{e:?}: {e}").chars().take(420).collect::<String>()
                            );
                            format!(
                                "refused {}",
                                format!("{e:?}")
                                    .split(|c: char| !c.is_alphanumeric())
                                    .next()
                                    .unwrap_or("")
                            )
                        }
                        Ok(Ok(BooleanResult::Body(q))) => {
                            let valid = topo::validate_pseudomanifold(&q.body, &q.contacts(), tol);
                            match topo::mass_properties(&q.body, tol, resolution(1e-6))
                                .ok()
                                .and_then(|m| m.met().ok())
                            {
                                Some(m) => {
                                    let d = (m.volume - want).abs();
                                    if valid.is_err() {
                                        println!("INVALID {what}");
                                        "INVALID".into()
                                    } else if d > m.volume_pad + 1e-9 + 30.0 * eps {
                                        println!(
                                            "WRONG {what}: got {} want {want} d {d:e} pad {:e}",
                                            m.volume, m.volume_pad
                                        );
                                        "WRONG".into()
                                    } else {
                                        "ok".into()
                                    }
                                }
                                None => {
                                    println!(
                                        "UNMEASURED {what} valid {:?} {:?}",
                                        valid.is_ok(),
                                        [1e-6, 1e-5, 1e-4, 1e-3].map(|r| topo::mass_properties(
                                            &q.body,
                                            tol,
                                            resolution(r)
                                        )
                                        .map(|m| m.met().map(|m| (m.volume - want, m.volume_pad)))
                                        .map_err(|e| format!("{e:?}")
                                            .chars()
                                            .take(200)
                                            .collect::<String>()))
                                    );
                                    "unmeasured".into()
                                }
                            }
                        }
                        Ok(Ok(_)) => {
                            println!("EMPTY {what} want {want}");
                            "EMPTY".into()
                        }
                    };
                    *tally.entry(format!("lean {lean} {key}")).or_default() += 1;
                }
            }
        }
    }
    for (k, v) in &tally {
        println!("  {v:6} {k}");
    }
}
/// Two rods along one axis that touch along a ruling, from outside or inside, four operations.
#[test]
fn touching_rods() {
    let tol = Tol::witness();
    let eps = tol.eps();
    let (n, seed, round): (usize, u64, u32) =
        (env("RB_N", 60), env("RB_SEED", 1), env("RB_ROUND", 0));
    let mut tally: BTreeMap<String, usize> = BTreeMap::new();
    for i in 0..n {
        let mut g = Rng(seed * 7919 + i as u64 * 104_729);
        if env("RB_ONLY", -1i64) >= 0 && env("RB_ONLY", -1i64) != i as i64 {
            continue;
        }
        let axis = if g.next() < 0.3 {
            Vec3::unit_z()
        } else {
            g.unit()
        };
        let qs = [1.0, 1.0 + 1e-6, 1.01, 1.2, 2.0, 4.0];
        let mut q = [g.pick(&qs), g.pick(&qs)];
        if round == 1 {
            q = [1.0, 1.0]
        } else if q == [1.0, 1.0] {
            q[(g.next() * 2.0) as usize] = 1.5
        }
        let same = g.next() < 0.25 && round == 0;
        if same {
            q[1] = q[0]
        }
        let r = [g.r(0.5, 1.0), 0.0];
        let s1 = frame(axis, &mut g).0;
        let m1 = axis.cross(s1); // semi r/q along s1, r along m1
        let kind = if g.next() < 0.45 { "out" } else { "in" };
        let place = g.pick(&[0.0, 0.0, PI / 2.0, 0.6, 2.5]); // from the major end
        let k = g.pick(&[0.3, 0.6, 0.9, 0.97, 0.99, 0.999, 1.0 - 1e-5, 1.0]);
        let (a, b) = (r[0], r[0] / q[0]);
        let nrm = (m1 * (place.cos() / a) + s1 * (place.sin() / b)).normalize();
        let at = m1 * (a * place.cos()) + s1 * (b * place.sin());
        // the second: its major or minor end, or a point between, at the touch
        let t2 = if kind == "in" && place == 0.0 {
            0.0
        } else {
            g.pick(&[0.0, PI / 2.0, 0.8])
        };
        let (rs, t2, mode) = if kind == "out" {
            (g.r(0.2, 1.0), t2, "")
        } else if same {
            (r[0] * k, 0.0, "same")
        }
        // both sections one shape: scaled, set so that they touch at the same angle
        else {
            // inside for sure: every radius of curvature under the first's least
            let rho = b * b / a;
            (rho * k / q[1], t2, "fits")
        };
        let (want, t2) = if kind == "out" {
            (-nrm, t2)
        } else if mode == "same" {
            (nrm, place)
        } else {
            (nrm, t2)
        };
        let (nx, ny) = (t2.cos(), t2.sin() * q[1]);
        let l = nx.hypot(ny);
        let (nx, ny) = (nx / l, ny / l); // in (m2, s2)
        let turn = |x: Vec3<f64>| x.cross(axis); // s x axis... m = axis x s, so s = m x axis
        // want = m2 nx + s2 ny, s2 = m2 x axis => m2 = want nx - (want x axis) ny
        let m2 = want * nx - turn(want) * ny;
        let m2 = m2.normalize();
        let s2 = turn(m2);
        let rel = m2 * (rs * t2.cos()) + s2 * (rs / q[1] * t2.sin());
        let h = |r: f64, q: f64| r * (q * q - 1.0).sqrt();
        let (h1, h2) = (h(r[0], q[0]), h(rs, q[1]));
        let la = 2.0 + 2.0 * h1 + 2.0 * h2;
        let long = g.next() < 0.5;
        let lb = if long {
            la + 2.0 * h1 + 2.0 * h2 + 0.6
        } else {
            0.8
        };
        let mid = Point3::origin() + g.unit() * 0.5;
        let one = rod(&mut g, axis, r[0], q[0], la, mid, Some(s1));
        let two = rod(&mut g, axis, rs, q[1], lb, mid + at - rel, Some(s2));
        let (va, vb) = (PI * r[0] * r[0] / q[0] * la, PI * rs * rs / q[1] * lb);
        let meet = if kind == "out" {
            0.0
        } else if long {
            PI * rs * rs / q[1] * la
        } else {
            vb
        };
        // own check that they touch and no more
        let area = |t: f64| {
            let p = m2 * (rs * t.cos()) + s2 * (rs / q[1] * t.sin()) + at - rel;
            ((p.dot(m1) / a).powi(2) + (p.dot(s1) / b).powi(2)).sqrt() - 1.0
        };
        let bad = (0..2000)
            .map(|j| area(TAU * j as f64 / 2000.0))
            .map(|x| if kind == "out" { -x } else { x })
            .fold(f64::MIN, f64::max);
        let what = format!(
            "{i} {kind}{mode} k {k} long {long} place {place:.2}/{t2:.2} q {q:?} r {:.3} {rs:.3}",
            r[0]
        );
        if bad > 1e-7 {
            println!("SKIP {what} {bad:e}");
            continue;
        }
        let (pa, pb) = (one.body(tol), two.body(tol));
        for (op, want, made) in [
            (
                "meet",
                meet,
                catch_unwind(AssertUnwindSafe(|| topo::intersect(&pa, &pb, tol))),
            ),
            (
                "union",
                va + vb - meet,
                catch_unwind(AssertUnwindSafe(|| topo::union(&pa, &pb, tol))),
            ),
            (
                "cut",
                va - meet,
                catch_unwind(AssertUnwindSafe(|| topo::subtract(&pa, &pb, tol))),
            ),
            (
                "rcut",
                vb - meet,
                catch_unwind(AssertUnwindSafe(|| topo::subtract(&pb, &pa, tol))),
            ),
        ] {
            let key = match made {
                Err(_) => {
                    println!("PANIC {op} {what}");
                    "PANIC".to_string()
                }
                Ok(Err(e)) => {
                    println!(
                        "REFUSED {op} {what}: {}",
                        format!("{e:?}").chars().take(330).collect::<String>()
                    );
                    format!(
                        "refused {}",
                        format!("{e:?}")
                            .split(|c: char| !c.is_alphanumeric())
                            .next()
                            .unwrap_or("")
                    )
                }
                Ok(Ok(BooleanResult::Body(q))) => {
                    let valid = topo::validate_pseudomanifold(&q.body, &q.contacts(), tol);
                    match topo::mass_properties(&q.body, tol, resolution(1e-6))
                        .ok()
                        .and_then(|m| m.met().ok())
                    {
                        Some(m) => {
                            let d = (m.volume - want).abs();
                            if valid.is_err() {
                                println!("INVALID {op} {what} {:?}", valid.err());
                                "INVALID".into()
                            } else if d > m.volume_pad + 1e-9 + 30.0 * eps {
                                println!(
                                    "WRONG {op} {what}: got {} want {want} d {d:e} pad {:e}",
                                    m.volume, m.volume_pad
                                );
                                "WRONG".into()
                            } else {
                                "ok".into()
                            }
                        }
                        None => "unmeasured".into(),
                    }
                }
                Ok(Ok(_)) => {
                    if want.abs() < 1e-9 {
                        "ok empty".into()
                    } else {
                        println!("EMPTY {op} {what} want {want}");
                        "EMPTY".to_string()
                    }
                }
            };
            *tally.entry(format!("{kind}{mode} {key}")).or_default() += 1;
        }
    }
    for (k, v) in &tally {
        println!("  {v:6} {k}");
    }
}
