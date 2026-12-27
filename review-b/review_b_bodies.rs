//! Reviewer probe: leaned posts and drills, four operations against a quadrature of its own.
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
#[test]
fn bodies() {
    let tol = Tol::witness();
    let (n, seed, quad): (usize, u64, usize) =
        (env("RB_N", 40), env("RB_SEED", 1), env("RB_QUAD", 1200));
    let only: i64 = env("RB_ONLY", -1);
    let mut tally: BTreeMap<String, usize> = BTreeMap::new();
    for i in 0..n {
        if only >= 0 && only != i as i64 {
            continue;
        }
        if i % env("RB_OF", 1usize) != env("RB_PART", 0usize) {
            continue;
        }
        let mut g = Rng(seed * 1_000_003 + i as u64 * 7919);
        let ratios = [1.0, 1.05, 1.5, 3.0, 8.0];
        let (q1, q2) = (g.pick(&ratios[1..]), g.pick(&[1.0, 1.0, 1.0, 1.2, 2.0]));
        let q1 = if env("RB_SHORT", 0) == 1 {
            f64::min(q1, env("RB_QMAX", 3.0))
        } else {
            q1
        };
        let (q1, q2) = if env("RB_ROUND", 0) == 1 {
            (1.0, 1.0)
        } else {
            (q1, q2)
        };
        let a1 = g.unit();
        let nn = a1.cross(g.unit()).normalize();
        let th = g.r(0.35, PI - 0.35);
        let a2 = a1 * th.cos() + a1.cross(nn) * th.sin() * -1.0;
        // section long direction: along the common perpendicular, across it, or anywhere
        let lean = match (g.next() * 3.0) as u32 {
            0 => Some(nn),
            1 => Some(a1.cross(nn)),
            _ => None,
        };
        let mut post = rod(
            &mut g,
            a1,
            1.0,
            q1,
            9.0 * q1.max(2.0),
            Point3::origin(),
            lean,
        );
        let half = |w: &Rod, d: Vec3<f64>| {
            let a = w.v.normalize();
            let p = |u: Vec3<f64>| (u - a * (u.dot(a) / 1.0)).dot(d);
            let _ = p; // reach along d (square to a): points r(c x + s y) projected along a
            let (x, y) = (w.x - a * w.x.dot(a), w.y - a * w.y.dot(a));
            (x.dot(d)).hypot(y.dot(d)) * w.r
        };
        let h1 = half(&post, nn);
        let mode = if env("RB_MODE", 9) < 9 {
            g.next();
            env("RB_MODE", 9)
        } else {
            (g.next() * 8.0) as u32
        };
        let rel = if env("RB_REL", 0.0) > 0.0 {
            g.next();
            env("RB_REL", 0.0)
        } else {
            g.pick(&[0.15, 0.4, 0.8, 0.99, 1.02, 1.6, 2.5])
        };
        let long = match mode {
            0..=3 => 14.0,
            4 | 5 => g.r(0.5, 3.0),
            _ => g.r(3.0, 6.0),
        };
        let gap = match if env("RB_GAP", 9) < 9 {
            g.next();
            env("RB_GAP", 9)
        } else {
            (g.next() * 5.0) as u32
        } {
            0 => 0.0,
            1 => 1.0,
            2 => (1.0 - rel as f64).abs() + 0.02,
            3 => 0.98 * (1.0 + rel),
            _ => g.r(0.0, 1.0 + rel),
        } * h1;
        let shift = if mode < 4 { 0.0 } else { g.r(-1.0, 1.0) * 2.0 };
        let mut drill = rod(&mut g, a2, 1.0, q2, 1.0, Point3::origin(), None);
        let r2 = rel * h1 / half(&drill, nn);
        drill.r = r2;
        let long = if mode < 4 {
            2.0 * (3.0 * q1.max(1.0) + r2 * q2 * 3.0) / th.sin()
        } else {
            long
        };
        drill.v = a2 * long;
        drill.o =
            Point3::origin() + nn * gap - a2 * (0.5 * long) + a2 * shift + a1 * g.r(-0.3, 0.3);
        if g.next() < 0.5 {}
        if env("RB_SHORT", 0) == 1 {
            let l = 2.3 * (1.0 + r2 * q2) / th.sin();
            let c = post.o + post.v * 0.5;
            post.v = a1 * l;
            post.o = c - a1 * (0.5 * l);
            if mode < 4 {
                let c = drill.o + drill.v * 0.5;
                drill.v = a2 * l;
                drill.o = c - a2 * (0.5 * l);
            }
        }
        let _ = 0;
        let what = format!(
            "{i} mode {mode} ratio {q1} {q2} rel {rel} gap/h {:.3} th {th:.2} r2 {r2:.3} long {long:.2}",
            gap / h1
        );
        let (a, b) = match catch_unwind(AssertUnwindSafe(|| (post.body(tol), drill.body(tol)))) {
            Ok(x) => x,
            Err(_) => {
                println!("BUILD PANIC {what}");
                continue;
            }
        };
        let (m1, m2) = (drill.meet(&post, quad), post.meet(&drill, quad));
        let own_err = (m1 - m2).abs().max(1e-7 * m1);
        let (va, vb) = (post.vol(), drill.vol());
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
                "meet" => topo::intersect(&a, &b, tol),
                "union" => topo::union(&a, &b, tol),
                "cut" => topo::subtract(&a, &b, tol),
                _ => topo::subtract(&b, &a, tol),
            }));
            let secs = t.elapsed().as_secs_f64();
            let mut say = |k: String| *tally.entry(k).or_default() += 1;
            match made {
                Err(_) => {
                    say("PANIC".into());
                    println!("PANIC {op} {what}")
                }
                Ok(Err(e)) => {
                    let e = e.to_string();
                    say(format!(
                        "refused {}",
                        e.chars().take(170).collect::<String>()
                    ));
                    println!(
                        "REFUSED {op} {what} {secs:.0}s: {}",
                        e.chars().take(420).collect::<String>()
                    )
                }
                Ok(Ok(BooleanResult::Body(r))) => {
                    println!("done {op} {i} {secs:.0}s");
                    if let Err(e) = topo::validate_pseudomanifold(&r.body, &r.contacts(), tol) {
                        say("INVALID".into());
                        println!("INVALID {op} {what} {e:?}");
                    }
                    match topo::mass_properties(&r.body, tol, resolution(1e-6)).map(|x| x.met()) {
                        Ok(Ok(m)) => {
                            let d = (m.volume - want).abs();
                            if d > m.volume_pad + 4.0 * own_err + 1e-9 {
                                say("WRONG VOLUME".into());
                                println!(
                                    "WRONG {op} {what}: got {} want {want} d {d:e} pad {:e} own {own_err:e}",
                                    m.volume, m.volume_pad
                                )
                            } else {
                                say("ok".into());
                                if secs > env("RB_SLOW", 60.0) {
                                    println!("slow {secs:.0}s {op} {what}")
                                }
                            }
                        }
                        Ok(Err(_)) => match topo::mass_properties(&r.body, tol, resolution(1e-2))
                            .map(|x| x.met())
                        {
                            Ok(Ok(m)) => {
                                let d = (m.volume - want).abs();
                                if d > m.volume_pad + 4.0 * own_err + 1e-9 {
                                    say("WRONG VOLUME".into());
                                    println!(
                                        "WRONG {op} {what}: got {} want {want} d {d:e} pad {:e} own {own_err:e}",
                                        m.volume, m.volume_pad
                                    )
                                } else {
                                    say("ok, coarse".into());
                                    if m.volume_pad > 1e-3 * want {
                                        println!("pad {:e} of {want} {op} {what}", m.volume_pad)
                                    }
                                }
                            }
                            _ => {
                                say("measure unmet at 1e-2".into());
                                println!("UNMET {op} {what}")
                            }
                        },
                        Err(e) => {
                            say("measure refused".into());
                            println!("MEASURE {op} {what}: {e}")
                        }
                    }
                }
                Ok(Ok(_)) => {
                    if want.abs() > 4.0 * own_err + 1e-9 {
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

/// The seams turned about both axes over one pose: the meet of a drill that just breaks out.
#[test]
fn seams_turned() {
    let tol = Tol::witness();
    let (q, rel, gap, th, turns): (f64, f64, f64, f64, usize) = (
        env("RB_Q", 1.5),
        env("RB_R", 0.4),
        env("RB_E", 0.62),
        env("RB_TH", 1.47),
        env("RB_TURNS", 6),
    );
    for op in env("RB_OPS", String::from("meet")).split(' ') {
        for i in 0..turns {
            for j in 0..turns {
                let c = 1.0 / q;
                let sl = (1.0 - c * c).sqrt();
                // post along z, lean along x (which is the common perpendicular's axis when RB_ALONG = 1)
                let nn = Vec3::new(1.0, 0.0, 0.0);
                let a1 = Vec3::new(0.0, 0.0, 1.0);
                let a2 = Vec3::new(0.0, th.sin(), th.cos());
                let side = if env("RB_ALONG", 1) == 1 {
                    nn
                } else {
                    Vec3::new(0.0, 1.0, 0.0)
                };
                let turned = |z: Vec3<f64>, k: usize| {
                    let x0 = z.cross(Vec3::new(0.3, 0.5, 0.1)).normalize();
                    let y0 = z.cross(x0);
                    let a = TAU * (k as f64 + 0.37) / turns as f64;
                    let x = x0 * a.cos() + y0 * a.sin();
                    (x, z.cross(x))
                };
                let z1 = a1 * c + side * sl;
                let (x1, y1) = turned(z1, i);
                let h = if env("RB_ALONG", 1) == 1 { c } else { 1.0 };
                let r2 = rel * h;
                let l = 2.3 * (1.0 + r2) / th.sin();
                let (x2, y2) = turned(a2, j);
                let post = Rod {
                    o: Point3::origin() - a1 * (0.5 * l),
                    x: x1,
                    y: y1,
                    v: a1 * l,
                    r: 1.0,
                };
                let drill = Rod {
                    o: Point3::origin() + nn * (gap * h) - a2 * (0.5 * l),
                    x: x2,
                    y: y2,
                    v: a2 * l,
                    r: r2,
                };
                let (a, b) = (post.body(tol), drill.body(tol));
                let made = catch_unwind(AssertUnwindSafe(|| match op {
                    "meet" => topo::intersect(&a, &b, tol),
                    "union" => topo::union(&a, &b, tol),
                    "cut" => topo::subtract(&a, &b, tol),
                    _ => topo::subtract(&b, &a, tol),
                }));
                println!(
                    "{op} {i} {j} {}",
                    match made {
                        Err(_) => "PANIC".into(),
                        Ok(Err(e)) => e.to_string().chars().take(230).collect::<String>(),
                        Ok(Ok(_)) => "ok".into(),
                    }
                );
            }
        }
    }
}
