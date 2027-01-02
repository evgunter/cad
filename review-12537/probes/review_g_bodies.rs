//! Reviewer probe: two equally wide rods on meeting axes, all four operations, then a third body and a plane through a node.
#![allow(
    clippy::all,
    clippy::pedantic,
    clippy::disallowed_methods,
    missing_docs
)]
use geom_core::{Affine3, Arc2, Point2, Point3, RigidMotion, Tol, Vec3};
use profile::{Profile, RawLoop, Segment, SketchPlane};
use std::collections::BTreeMap;
use std::f64::consts::{PI, TAU};
use std::panic::{AssertUnwindSafe, catch_unwind};
use sweep::{Extrusion, extrude};
use topo::test_support::resolution;
use topo::{AtRestBody, BooleanResult};
pub struct Rng(pub u64);
impl Rng {
    pub fn next(&mut self) -> f64 {
        self.0 = self.0.wrapping_add(0x9E3779B97F4A7C15);
        let mut z = self.0;
        z = (z ^ (z >> 30)).wrapping_mul(0xBF58476D1CE4E5B9);
        z = (z ^ (z >> 27)).wrapping_mul(0x94D049BB133111EB);
        ((z ^ (z >> 31)) >> 11) as f64 / (1u64 << 53) as f64
    }
    pub fn r(&mut self, a: f64, b: f64) -> f64 {
        a + (b - a) * self.next()
    }
    pub fn pick(&mut self, v: &[f64]) -> f64 {
        v[(self.next() * v.len() as f64) as usize]
    }
    pub fn unit(&mut self) -> Vec3<f64> {
        loop {
            let v = Vec3::new(self.r(-1.0, 1.0), self.r(-1.0, 1.0), self.r(-1.0, 1.0));
            if (0.1..1.0).contains(&v.norm()) {
                return v.normalize();
            }
        }
    }
}
pub fn env<T: std::str::FromStr>(k: &str, d: T) -> T {
    std::env::var(k)
        .ok()
        .and_then(|s| s.parse().ok())
        .unwrap_or(d)
}
/// A disc of radius r in the plane (x, y) at o, swept along v; `two` arcs or one; sq: a square of half side r instead.
#[derive(Clone, Copy, Debug)]
pub struct Rod {
    pub o: Point3<f64>,
    pub x: Vec3<f64>,
    pub y: Vec3<f64>,
    pub v: Vec3<f64>,
    pub r: f64,
    pub two: bool,
    pub sq: bool,
}
impl Rod {
    fn nv(&self) -> f64 {
        self.x.cross(self.y).dot(self.v)
    }
    fn vol(&self) -> f64 {
        (if self.sq { 4.0 } else { PI }) * self.r * self.r * self.nv()
    }
    pub fn vol_(&self) -> f64 {
        self.vol()
    }
    fn mid(&self) -> Point3<f64> {
        self.o + self.v * 0.5
    }
    /// the part of p + t d inside, t in [lo, hi]
    fn clip(&self, p: Point3<f64>, d: Vec3<f64>, [mut lo, mut hi]: [f64; 2]) -> [f64; 2] {
        let n = self.x.cross(self.y);
        let nv = self.nv();
        let q = p - self.o;
        let none = [0.0, 0.0];
        let (h0, h1) = (q.dot(n) / nv, d.dot(n) / nv);
        let (a0, a1) = (q - self.v * h0, d - self.v * h1);
        let (ax, ay, bx, by) = (
            a0.dot(self.x),
            a0.dot(self.y),
            a1.dot(self.x),
            a1.dot(self.y),
        );
        let mut slab = |c0: f64, c1: f64, l: f64, u: f64| {
            if c1.abs() > 1e-13 {
                let (s, t) = ((l - c0) / c1, (u - c0) / c1);
                lo = lo.max(s.min(t));
                hi = hi.min(s.max(t));
            } else if c0 < l || c0 > u {
                lo = 1.0;
                hi = 0.0
            }
        };
        slab(h0, h1, 0.0, 1.0);
        if self.sq {
            slab(ax, bx, -self.r, self.r);
            slab(ay, by, -self.r, self.r);
        } else {
            let (a, b, c) = (
                bx * bx + by * by,
                ax * bx + ay * by,
                ax * ax + ay * ay - self.r * self.r,
            );
            if a > 1e-26 {
                let q = b * b - a * c;
                if q <= 0.0 {
                    return none;
                }
                let s = q.sqrt();
                lo = lo.max((-b - s) / a);
                hi = hi.min((-b + s) / a);
            } else if c > 0.0 {
                return none;
            }
        }
        if hi > lo { [lo, hi] } else { none }
    }
    /// the volume of self and all of `o`
    pub fn meet(&self, o: &[&Rod], n: usize) -> f64 {
        assert!(!self.sq);
        let mut sum = 0.0;
        for i in 0..n {
            let al = PI * (i as f64 + 0.5) / n as f64;
            let (s, c) = al.sin_cos();
            for j in 0..n {
                let be = PI * (j as f64 + 0.5) / n as f64;
                let (sb, cb) = be.sin_cos();
                let p = self.o + self.x * (self.r * c) + self.y * (self.r * s * cb);
                let mut w = [0.0, 1.0];
                for r in o {
                    w = r.clip(p, self.v, w);
                    if w[1] <= w[0] {
                        break;
                    }
                }
                sum += (w[1] - w[0]) * s * s * sb;
            }
        }
        sum * (PI / n as f64).powi(2) * self.r * self.r * self.nv()
    }
    pub fn body(&self, tol: Tol) -> AtRestBody<f64> {
        let z = self.x.cross(self.y);
        let r = self.r;
        let p = Point2::new;
        let ring = if self.sq {
            RawLoop::new([
                (p(-r, -r), Segment::Line),
                (p(r, -r), Segment::Line),
                (p(r, r), Segment::Line),
                (p(-r, r), Segment::Line),
            ])
        } else if self.two {
            let a = |s: f64| {
                Segment::Arc(Arc2 {
                    centre: p(0.0, 0.0),
                    radius: r,
                    sweep: s,
                })
            };
            RawLoop::new([(p(r, 0.0), a(PI)), (p(-r, 0.0), a(PI))])
        } else {
            RawLoop::new([(
                p(r, 0.0),
                Segment::Arc(Arc2 {
                    centre: p(0.0, 0.0),
                    radius: r,
                    sweep: TAU,
                }),
            )])
        };
        let disc = Profile::new(SketchPlane::xy(), vec![ring])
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
pub fn say(e: &impl std::fmt::Debug, n: usize) -> String {
    format!("{e:?}").chars().take(n).collect()
}
fn volume(b: &AtRestBody<f64>, tol: Tol) -> Option<(f64, f64)> {
    volume_to(b, tol, 1e-6)
}
fn volume_to(b: &AtRestBody<f64>, tol: Tol, q0: f64) -> Option<(f64, f64)> {
    [q0, 1e-4, 1e-2]
        .into_iter()
        .find_map(|q| {
            topo::mass_properties(b, tol, resolution(q))
                .ok()
                .and_then(|x| x.met().ok())
        })
        .map(|m| (m.volume, m.volume_pad))
}
struct Tally(BTreeMap<String, usize>);
impl Tally {
    fn one(
        &mut self,
        kind: &str,
        what: &str,
        want: f64,
        own: f64,
        made: std::thread::Result<Result<Option<AtRestBody<f64>>, String>>,
        tol: Tol,
    ) -> Option<AtRestBody<f64>> {
        let t = std::time::Instant::now();
        let (k, out) = match made {
            Err(_) => {
                println!("PANIC {what}");
                ("PANIC".to_string(), None)
            }
            Ok(Err(e)) => {
                println!("REFUSED {what}: {e}");
                (
                    format!(
                        "refused {}",
                        e.split("source")
                            .next()
                            .unwrap()
                            .chars()
                            .take(90)
                            .collect::<String>()
                    ),
                    None,
                )
            }
            Ok(Ok(None)) => {
                if want.abs() > 5.0 * own + 1e-9 {
                    println!("EMPTY {what} want {want}");
                    ("EMPTY WRONG".into(), None)
                } else {
                    ("ok empty".into(), None)
                }
            }
            Ok(Ok(Some(b))) => match volume_to(
                &b,
                tol,
                if what.starts_with("third") {
                    1e-4
                } else {
                    1e-6
                },
            ) {
                Some((v, pad)) => {
                    let d = (v - want).abs();
                    if d > pad + 5.0 * own + 1e-9 + 30.0 * tol.eps() {
                        println!(
                            "WRONG {what}: got {v} want {want} d {d:e} pad {pad:e} own {own:e}"
                        );
                        ("WRONG".into(), Some(b))
                    } else {
                        ("ok".into(), Some(b))
                    }
                }
                None => {
                    println!("UNMEASURED {what}");
                    ("unmeasured".into(), Some(b))
                }
            },
        };
        if t.elapsed().as_secs() > 3 {
            println!("SLOW measure {what} {:?}", t.elapsed())
        }
        *self.0.entry(format!("{kind} {k}")).or_default() += 1;
        out
    }
}
fn boolean(
    op: &str,
    a: &AtRestBody<f64>,
    b: &AtRestBody<f64>,
    tol: Tol,
    check: &mut Vec<String>,
) -> std::thread::Result<Result<Option<AtRestBody<f64>>, String>> {
    let t = std::time::Instant::now();
    let r = catch_unwind(AssertUnwindSafe(|| match op {
        "meet" => topo::intersect(a, b, tol),
        "union" => topo::union(a, b, tol),
        "cut" => topo::subtract(a, b, tol),
        _ => topo::subtract(b, a, tol),
    }));
    if t.elapsed().as_secs() > 3 {
        println!("SLOW op {op} {:?}", t.elapsed())
    }
    r.map(|r| match r {
        Err(e) => Err(format!(
            "{}: {}",
            say(&e, 200),
            e.to_string().chars().take(200).collect::<String>()
        )),
        Ok(BooleanResult::Body(q)) => {
            if env("RB_VAL", 0) == 1
                && let Err(e) = topo::validate_pseudomanifold(&q.body, &q.contacts(), tol)
            {
                check.push(say(&e, 200))
            }
            Ok(Some(q.body.clone()))
        }
        Ok(_) => Ok(None),
    })
}
pub fn span(g: &mut Rng, z: Vec3<f64>) -> (Vec3<f64>, Vec3<f64>) {
    let x = z.cross(g.unit()).normalize();
    (x, z.cross(x))
}
/// The disc turned about its centre so that its seam is at the node side.
pub fn seam_at(r: &mut Rod, n: Vec3<f64>, turn: f64) {
    let (u, w) = (
        (r.x * n.dot(r.x) + r.y * n.dot(r.y)).normalize(),
        r.x.cross(r.y),
    );
    let v = w.cross(u);
    let (s, c) = turn.sin_cos();
    r.x = u * c + v * s;
    r.y = w.cross(r.x);
}
fn half(r: &Rod, n: Vec3<f64>) -> f64 {
    r.r * n.dot(r.x).hypot(n.dot(r.y))
}
#[test]
fn pairs() {
    let tol = Tol::witness();
    let (n, seed, quad): (usize, u64, usize) =
        (env("RB_N", 40), env("RB_SEED", 1), env("RB_QUAD", 600));
    let t0 = std::time::Instant::now();
    let (only, round, after): (i64, u32, u32) =
        (env("RB_ONLY", -1), env("RB_ROUND", 0), env("RB_AFTER", 1));
    let size: f64 = env("RB_SIZE", 1.0);
    let far: f64 = env("RB_FAR", 0.0);
    let mut t = Tally(BTreeMap::new());
    for i in 0..n {
        if only >= 0 && only != i as i64 || i % env("RB_OF", 1usize) != env("RB_PART", 0usize) {
            continue;
        }
        let mut g = Rng(seed * 1_000_003 + i as u64 * 7919);
        let c = Point3::origin() + g.unit() * far;
        let drawn = g.next() < 0.6 && round == 0;
        let (mut a, mut b);
        if drawn {
            let z = g.unit();
            let (x, y) = span(&mut g, z);
            let up = g.next() < 0.4;
            let lean = |g: &mut Rng, m: f64| {
                let t = g.r(0.0, TAU);
                z + (x * t.cos() + y * t.sin()) * m
            };
            let (l1, l2) = (lean(&mut g, 0.0), {
                let m = g.pick(&[0.1, 0.5, 1.0, 3.0]);
                lean(&mut g, m)
            });
            let l1 = if up {
                l1
            } else {
                let m = g.pick(&[0.2, 0.5, 2.0]);
                lean(&mut g, m)
            };
            let mut rod = |g: &mut Rng, l: Vec3<f64>| {
                let (lo, hi) = (g.r(0.5, 2.5), g.r(0.5, 2.5));
                Rod {
                    o: c - l * (lo * size),
                    x,
                    y,
                    v: l * ((lo + hi) * size),
                    r: size,
                    two: g.next() < 0.5,
                    sq: false,
                }
            };
            a = rod(&mut g, l1);
            b = rod(&mut g, l2);
        } else {
            let a1 = g.unit();
            let n = a1.cross(g.unit()).normalize();
            let ang = g.pick(&[0.1, 0.4, 0.9, PI / 2.0, 2.4]);
            let a2 = (a1 * ang.cos() + n.cross(a1) * ang.sin()).normalize();
            let mut rod = |g: &mut Rng, ax: Vec3<f64>, q: f64| {
                let side = span(g, ax).0;
                let co = 1.0 / q;
                let z = ax * co + side * (1.0 - co * co).sqrt();
                let (x, y) = span(g, z);
                let mut r = Rod {
                    o: c,
                    x,
                    y,
                    v: ax,
                    r: 1.0,
                    two: g.next() < 0.5,
                    sq: false,
                };
                r.r = size / half(&r, n);
                let reach = r.r + size / ang.sin().abs().max(0.3);
                let (lo, hi) = (reach * g.r(0.6, 1.8), reach * g.r(0.6, 1.8));
                r.v = ax * (lo + hi);
                r.o = c - ax * lo;
                r
            };
            let (q1, q2) = if round == 1 {
                g.next();
                g.next();
                (1.0, 1.0)
            } else {
                (g.pick(&[1.0, 1.0, 1.5, 4.0]), g.pick(&[1.05, 1.5, 4.0]))
            };
            a = rod(&mut g, a1, q1);
            b = rod(&mut g, a2, q2);
        }
        if env("RB_SHORT", 0) == 1 {
            let u = a.v.normalize();
            let end = g.r(-0.6, 0.9) * size;
            let hi = (a.o + a.v - c).dot(u);
            a.o = c + u * end;
            a.v = u * (hi - end).max(0.6 * size);
        }
        let nn = a.v.cross(b.v);
        let sin = nn.norm() / (a.v.norm() * b.v.norm());
        if sin < 0.02 {
            continue;
        }
        let nn = nn.normalize();
        let h = half(&a, nn);
        // seams: at random, one at a node, both at a node
        let seams = (g.next() * 4.0) as u32;
        let (ta, tb) = (g.r(0.0, TAU), g.r(0.0, TAU));
        let far_node = |g: &mut Rng| if g.next() < 0.5 { 0.0 } else { PI };
        let (na, nb) = (far_node(&mut g), far_node(&mut g));
        seam_at(&mut a, nn, if seams == 1 || seams >= 3 { na } else { ta });
        seam_at(&mut b, nn, if seams >= 2 { nb } else { tb });
        // the node: on the wall a where its normal is nn: the disc's point farthest along nn, moved along a's axis to meet b's
        let top = |r: &Rod| {
            let u = r.x * nn.dot(r.x) + r.y * nn.dot(r.y);
            r.o + u.normalize() * r.r
        };
        let (pa, pb) = (top(&a), top(&b));
        let node = {
            let d = pb - pa;
            let k = a.v.cross(b.v);
            pa + a.v * (d.cross(b.v).dot(k) / k.dot(k))
        };
        let kind = if drawn {
            "drawn"
        } else if round == 1 {
            "round"
        } else {
            "general"
        };
        let bore = g.next() < 0.35;
        println!("at {i} {:.0}s", t0.elapsed().as_secs_f64());
        let what0 = format!(
            "{i} {kind} seams {seams} bore {bore} sin {sin:.3} k {:.2} {:.2}",
            a.r / h,
            b.r / h
        );
        if only >= 0 {
            println!("{what0}\n {a:?}\n {b:?} node {node:?}")
        }
        let built = catch_unwind(AssertUnwindSafe(|| (a.body(tol), b.body(tol))));
        let Ok((ba, bb)) = built else {
            println!("BUILD PANIC {what0}");
            continue;
        };
        let (m1, m2) = (a.meet(&[&b], quad), a.meet(&[&b], quad * 2 / 3));
        let own = (m1 - m2).abs().max(1e-7 * m1);
        let (va, vb) = (a.vol(), b.vol());
        // the bore: a slab about a, longer than... a square rod along a's own sweep, a's disc through it
        let (first, vf, mf) = if bore {
            let mut s = a;
            s.sq = true;
            s.r = 6.0 * a.r + 3.0 * size;
            match topo::subtract(
                &s.body(tol),
                &{
                    let mut l = a;
                    l.o = a.o - a.v * 0.25;
                    l.v = a.v * 1.5;
                    l.body(tol)
                },
                tol,
            ) {
                Ok(BooleanResult::Body(q)) => {
                    // b within the slab
                    let whole = {
                        let mut w = 0.0;
                        let nq = quad;
                        for i in 0..nq {
                            let al = PI * (i as f64 + 0.5) / nq as f64;
                            let (sn, cs) = al.sin_cos();
                            for j in 0..nq {
                                let be = PI * (j as f64 + 0.5) / nq as f64;
                                let (sb, cb) = be.sin_cos();
                                let p = b.o + b.x * (b.r * cs) + b.y * (b.r * sn * cb);
                                let c = s.clip(p, b.v, [0.0, 1.0]);
                                w += (c[1] - c[0]) * sn * sn * sb;
                            }
                        }
                        w * (PI / nq as f64).powi(2) * b.r * b.r * b.nv()
                    };
                    (q.body.clone(), s.vol() - va, whole - m1)
                }
                o => {
                    println!(
                        "NO SLAB {what0} {}",
                        o.map(|_| "empty".to_string())
                            .unwrap_or_else(|e| say(&e, 100))
                    );
                    continue;
                }
            }
        } else {
            (ba, va, m1)
        };
        let own = if bore {
            own * 3.0 + 1e-6 * mf.abs()
        } else {
            own
        };
        for (op, want) in [
            ("meet", mf),
            ("union", vf + vb - mf),
            ("cut", vf - mf),
            ("rcut", vb - mf),
        ] {
            if !env("RB_OPS", String::from("meet union cut rcut"))
                .split(' ')
                .any(|o| o == op)
            {
                continue;
            }
            let mut inv = vec![];
            let made = boolean(op, &first, &bb, tol, &mut inv);
            let what = format!("{op} {what0}");
            if !inv.is_empty() {
                println!("INVALID {what} {inv:?}");
                *t.0.entry(format!("{kind} INVALID")).or_default() += 1
            }
            let got = t.one(
                &format!("{kind}{}", if bore { " bore" } else { "" }),
                &what,
                want,
                own,
                made,
                tol,
            );
            let Some(r) = got else { continue };
            if env("RB_MESH", 0) == 1 {
                match catch_unwind(AssertUnwindSafe(|| {
                    mesh::tessellate(&r, 5e-3, tol)
                        .map_err(|e| say(&e, 160))
                        .and_then(|m| {
                            mesh::validate::check_mesh(&m)
                                .map_err(|e| say(&e, 160))
                                .map(|_| ())
                        })
                })) {
                    Ok(Ok(())) => *t.0.entry(format!("{kind} mesh ok")).or_default() += 1,
                    x => {
                        println!("MESH {what} {}", say(&x, 200));
                        *t.0.entry(format!("{kind} MESH BAD")).or_default() += 1
                    }
                }
            }
            if after == 0 || bore {
                continue;
            }
            if after == 2 {
                *t.0.entry(format!("{kind} {op} gives {} solids", r.solids().count()))
                    .or_default() += 1;
            }
            // a third body through the node: a small rod whose wall or middle holds it, and a plane through it
            let three = |c: &Rod, q: usize| {
                if c.sq {
                    (a.meet(&[c], q), b.meet(&[c], q), a.meet(&[&b, c], q))
                } else {
                    (c.meet(&[&a], q), c.meet(&[&b], q), c.meet(&[&a, &b], q))
                }
            };
            let combos = |c: &Rod| {
                let q = if c.sq { 2 * quad } else { quad / 2 };
                let (ac, bc, abc) = three(c, q);
                let m = match op {
                    "meet" => abc,
                    "union" => ac + bc - abc,
                    "cut" => ac - abc,
                    _ => bc - abc,
                };
                let q = q * 2 / 3;
                let (ac, bc, abc) = three(c, q);
                let m2 = match op {
                    "meet" => abc,
                    "union" => ac + bc - abc,
                    "cut" => ac - abc,
                    _ => bc - abc,
                };
                (m, (m - m2).abs().max(1e-7 * c.vol()))
            };
            let ax = (nn + g.unit() * 0.6).normalize();
            let (x, y) = span(&mut g, ax);
            let rr = 0.3 * size;
            let l = 0.8 * size;
            let c3 = Rod {
                o: node + a.v.normalize() * env("RB_OFF", 0.0) - ax * l
                    + (x * 0.37 + y * 0.21) * rr,
                x,
                y,
                v: ax * (2.0 * l),
                r: rr,
                two: false,
                sq: env("RB_BOX", 0) == 1,
            };
            let (m, o3) = combos(&c3);
            let c3b = c3.body(tol);
            for (op3, want3) in [("meet", m), ("cut", want - m)] {
                let mut inv = vec![];
                let made = boolean(op3, &r, &c3b, tol, &mut inv);
                if let Ok(Err(_)) = &made {
                    if only >= 0 {
                        let e = topo::intersect(&r, &c3b, tol)
                            .err()
                            .map(|e| format!("{e:?}"))
                            .unwrap_or_default();
                        println!("  ERR {e}");
                        for (k, _) in r.faces() {
                            if e.contains(&format!("{k:?}")) {
                                println!("  {k:?} {:?}", r.face_surface(k))
                            }
                        }
                        for (k, ed) in r.edges() {
                            if e.contains(&format!("{k:?}")) {
                                println!("  {k:?} {ed:?} {:?}", r.get_curve_geom(ed.curve))
                            }
                        }
                    }
                }
                if !inv.is_empty() {
                    println!("INVALID3 {op3} {what} {inv:?}")
                }
                t.one(
                    &format!("{kind} third {op3}"),
                    &format!("third {op3} after {what}"),
                    want3,
                    own + o3,
                    made,
                    tol,
                );
            }
            let pn = {
                let k = g.unit();
                (k - nn * k.dot(nn) + nn * g.pick(&[0.0, 0.3, -1.0])).normalize()
            };
            let (u, _) = span(&mut g, pn);
            let plane = topo::splitting::SplitPlane {
                origin: node,
                normal: geom_core::UnitVec3::along(pn),
            };
            // the half above by quadrature over a big square prism
            let big = 40.0 * size;
            let hs = {
                let (x, y) = (u, pn.cross(u));
                Rod {
                    o: node,
                    x,
                    y,
                    v: pn * big,
                    r: big,
                    two: false,
                    sq: true,
                }
            };
            let sum = |q: usize| {
                let ab = a.meet(&[&b, &hs], q);
                match op {
                    "meet" => ab,
                    "union" => a.meet(&[&hs], q) + b.meet(&[&hs], q) - ab,
                    "cut" => a.meet(&[&hs], q) - ab,
                    _ => b.meet(&[&hs], q) - ab,
                }
            };
            let (s1, s2) = (sum(quad), sum(quad * 2 / 3));
            let os = (s1 - s2).abs().max(1e-6 * want.abs());
            match catch_unwind(AssertUnwindSafe(|| topo::splitting::split(&r, &plane, tol))) {
                Err(_) => {
                    println!("PANIC split {what}");
                    *t.0.entry(format!("{kind} split PANIC")).or_default() += 1
                }
                Ok(Err(e)) => {
                    println!("REFUSED split {what}: {}", say(&e, 260));
                    *t.0.entry(format!("{kind} split refused {}", say(&e, 70)))
                        .or_default() += 1
                }
                Ok(Ok(s)) => {
                    for (nm, side, w) in [("above", &s.above, s1), ("below", &s.below, want - s1)] {
                        let v = side
                            .body()
                            .map_or(Some((0.0, 0.0)), |b| volume_to(b, tol, 1e-4));
                        let k = match v {
                            None => "unmeasured",
                            Some((v, p)) => {
                                if (v - w).abs() > p + 5.0 * (os + own) + 1e-9 + 30.0 * tol.eps() {
                                    println!("WRONG split {nm} {what} got {v} want {w} own {os:e}");
                                    "WRONG"
                                } else {
                                    "ok"
                                }
                            }
                        };
                        *t.0.entry(format!("{kind} split {k}")).or_default() += 1;
                    }
                }
            }
        }
    }
    for (k, v) in &t.0 {
        println!("  {v:5} {k}");
    }
}
