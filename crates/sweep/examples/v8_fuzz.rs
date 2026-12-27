//! Review probe (v8): random spheroids against bricks and half-spaces, every
//! op's volume against a closed form, `finish` at rest, refusals by kind.
//! `v8_fuzz <family> <seed> <n> [radii a,c]`
#![allow(
    clippy::unwrap_used,
    clippy::expect_used,
    clippy::panic,
    clippy::pedantic,
    dead_code
)]
use core::f64::consts::{FRAC_PI_2, PI, TAU};
use geom_core::{Affine3, Point3, Tol, Vec3};
use std::collections::BTreeMap;
use std::panic::{AssertUnwindSafe, catch_unwind};
use sweep::Revolution;
use sweep::test_support::{brick, finished, spheroid_zone};
use topo::AtRestBody;
include!("v8_oracle.inc");

fn tol() -> Tol {
    Tol::witness()
}
type B = AtRestBody<f64>;

#[derive(Clone, Copy)]
struct Pose {
    m: Affine3<f64>,
}
fn posed(b: &B, m: &Affine3<f64>) -> B {
    let rigid = geom_core::test_support::rigid(m, tol());
    finished("posed", topo::transform_rigid(b, &rigid).unwrap(), tol())
}
fn egg((a, c): (f64, f64)) -> B {
    finished(
        "egg",
        spheroid_zone::<f64>((a, c), (-FRAC_PI_2, FRAC_PI_2), Revolution::Full, tol()),
        tol(),
    )
}

/// A brick with sides about its own frame, `m` its placement in the
/// spheroid's frame (axis y).
#[derive(Clone)]
struct Block {
    s: [(f64, f64); 3],
    m: Affine3<f64>,
}
impl Block {
    fn body(&self) -> B {
        let b = finished(
            "block",
            brick::<f64>(self.s[0], self.s[1], self.s[2], tol()),
            tol(),
        );
        posed(&b, &self.m)
    }
    fn hs(&self, (a, c): (f64, f64)) -> Vec<Hs> {
        let mut out = Vec::new();
        for (i, e) in [Vec3::unit_x(), Vec3::unit_y(), Vec3::unit_z()]
            .into_iter()
            .enumerate()
        {
            for (sg, d) in [(1.0, self.s[i].1), (-1.0, -self.s[i].0)] {
                let n = self.m.transform_vec(e * sg);
                let p = self.m.transform_point(Point3::origin() + e * (sg * d));
                let h = n.dot(p - Point3::origin());
                let q = Vec3::new(n.x * a, n.y * c, n.z * a);
                let l = q.norm();
                out.push(Hs { n: q / l, h: h / l });
            }
        }
        out
    }
    fn vol(&self) -> f64 {
        self.s.iter().map(|(l, h)| h - l).product()
    }
}

fn short(e: &impl std::fmt::Debug) -> String {
    let s = format!("{e:?}");
    let mut o: String = s.chars().take(60).collect();
    for key in [
        "gap: ",
        "kind: ",
        "error: ",
        "predicate: ",
        "decision: ",
        "what: ",
        "check: ",
        "class: ",
        "why: ",
        "read: ",
    ] {
        if let Some(i) = s.find(key) {
            o.push_str(" | ");
            o.extend(s[i..].chars().take(70));
        }
    }
    o.replace('\n', " ")
}

#[derive(Default)]
struct Tally {
    built: usize,
    bad: usize,
    refused: BTreeMap<String, (usize, String)>,
    worst: f64,
}
impl Tally {
    /// The op's body where it built, checked.
    fn take(
        &mut self,
        what: &str,
        want: f64,
        parts: f64,
        run: impl FnOnce() -> Result<topo::BooleanResult<f64>, topo::BooleanError>,
    ) -> Option<Option<B>> {
        let got = catch_unwind(AssertUnwindSafe(run));
        let made = match got {
            Err(p) => {
                self.bad += 1;
                let m = p
                    .downcast_ref::<String>()
                    .cloned()
                    .or_else(|| p.downcast_ref::<&str>().map(|s| (*s).into()))
                    .unwrap_or_default();
                println!("PANIC {what}: {m}");
                return None;
            }
            Ok(Err(e)) => {
                let k = short(&e);
                let r = self.refused.entry(k.clone()).or_insert((0, what.into()));
                r.0 += 1;
                if std::env::var("V8_ALL").is_ok() {
                    println!("refused {what}: {k}");
                }
                if std::env::var("V8_FULL").is_ok() {
                    println!("FULL {what}: {e:?}");
                }
                return None;
            }
            Ok(Ok(r)) => r,
        };
        let Some(b) = made.body() else {
            if want.abs() > 1e-9 * parts {
                self.bad += 1;
                println!("WRONG {what}: empty, want {want:e} of {parts:e}");
            } else {
                self.built += 1;
            }
            return Some(None);
        };
        let done = catch_unwind(AssertUnwindSafe(|| {
            let made = topo::finish(topo::Built::of((*b.body).clone()), tol())
                .map_err(|e| format!("{e:?}"))?;
            let v =
                topo::mass_properties(&made, tol(), topo::test_support::pinned_resolution(tol()))
                    .map_err(|e| format!("mass {e:?}"))?
                    .enclosure;
            Ok::<_, String>((made, v.volume, v.volume_pad))
        }));
        match done {
            Err(_) => {
                self.bad += 1;
                println!("PANIC at rest {what}");
                None
            }
            Ok(Err(e)) => {
                self.bad += 1;
                println!(
                    "UNRESTED {what}: {}",
                    e.chars().take(400).collect::<String>()
                );
                None
            }
            Ok(Ok((made, v, pad))) => {
                let off = (v - want).abs();
                self.worst = self.worst.max((off - pad) / parts);
                if off > pad + 1e-11 * parts {
                    self.bad += 1;
                    println!(
                        "WRONG {what}: {v:e} pad {pad:e} want {want:e} off {off:e} parts {parts:e}"
                    );
                } else {
                    self.built += 1;
                }
                Some(Some(made))
            }
        }
    }
    fn print(&self, name: &str) {
        println!(
            "== {name}: built {} bad {} refused {} worst excess {:e}",
            self.built,
            self.bad,
            self.refused.values().map(|r| r.0).sum::<usize>(),
            self.worst
        );
        for (k, (n, eg)) in &self.refused {
            println!("   {n:5}  {k}\n          e.g. {eg}");
        }
    }
}

fn radii(g: &mut Rng) -> (f64, f64) {
    if let Some(s) = std::env::args().nth(4) {
        let v: Vec<f64> = s.split(',').map(|x| x.parse().unwrap()).collect();
        return (v[0], v[1]);
    }
    let fixed = [
        (1.0, 100.0),
        (100.0, 1.0),
        (0.01, 1.0),
        (1.0, 0.01),
        (1.0, 1.5),
        (1.5, 1.0),
        (1.0, 10.0),
        (10.0, 1.0),
    ];
    if g.u() < 0.5 {
        fixed[g.pick(8)]
    } else {
        let l = |g: &mut Rng| 10f64.powf(g.r(-1.0, 1.0));
        (l(g), l(g))
    }
}

/// A plane through the spheroid as a brick lying on its outer side: normal by
/// its image on the unit ball, at height `h` there.
fn half((a, c): (f64, f64), n: Vec3<f64>, h: f64, g: &mut Rng) -> Block {
    // image normal n (unit ball) -> body normal ∝ (n.x/a, n.y/c, n.z/a)
    let w = Vec3::new(n.x / a, n.y / c, n.z / a);
    let l = w.norm();
    let (nb, d) = (w / l, h / l);
    let far = 3.0 * a.max(c);
    let (u, v) = basis(nb);
    let t = g.r(0.0, TAU);
    let (x, z) = (u * t.cos() + v * t.sin(), v * t.cos() - u * t.sin());
    // brick axis y -> nb; x × y = z, so choose z = x × nb
    let _ = z;
    let z = x.cross(nb);
    Block {
        s: [(-far, far), (0.0, far), (-far, far)],
        m: Affine3::from_parts(geom_core::Mat3::from_cols(x, nb, z), nb * d),
    }
}

fn world(g: &mut Rng) -> Affine3<f64> {
    match g.pick(3) {
        0 => Affine3::identity(),
        1 => {
            Affine3::translation(g.dir() * g.r(0.0, 5.0))
                * Affine3::rotation_about_axis(Point3::origin(), g.dir(), g.r(0.1, 3.0))
        }
        _ => {
            Affine3::translation(g.dir() * 50.0)
                * Affine3::rotation_about_axis(Point3::origin(), g.dir(), g.r(0.1, 3.0))
        }
    }
}

/// The normal of a pose, some of them near the axis or near square to it.
fn normal(g: &mut Rng) -> Vec3<f64> {
    match g.pick(4) {
        0 => {
            let t = 10f64.powf(g.r(-7.0, -1.0));
            let p = g.r(0.0, TAU);
            let s = if g.u() < 0.5 { 1.0 } else { -1.0 };
            Vec3::new(t.sin() * p.cos(), s * t.cos(), t.sin() * p.sin())
        }
        1 => {
            let t = 10f64.powf(g.r(-4.0, -0.5));
            let p = g.r(0.0, TAU);
            Vec3::new(t.cos() * p.cos(), t.sin(), t.cos() * p.sin())
        }
        _ => g.dir(),
    }
}

fn geom_core_plane() -> profile::SketchPlane<f64> {
    profile::SketchPlane::xy()
}

fn main() {
    let fam = std::env::args().nth(1).unwrap();
    let seed: u64 = std::env::args().nth(2).unwrap().parse().unwrap();
    let n: u64 = std::env::args().nth(3).unwrap().parse().unwrap();
    if std::env::var("V8_LOUD").is_err() {
        std::panic::set_hook(Box::new(|_| {}));
    }
    let mut t = Tally::default();
    for i in seed..seed + n {
        let mut g = Rng(i.wrapping_mul(0x1234_5678_9ABC_DEF1));
        let r = radii(&mut g);
        let unit = r.0 * r.0 * r.1;
        let solid = 4.0 / 3.0 * PI * unit;
        let w = world(&mut g);
        let e = posed(&egg(r), &w);
        let place = |b: &Block| posed(&b.body(), &w);
        let shared = |bs: &[&Block]| {
            let hs: Vec<Hs> = bs.iter().flat_map(|b| b.hs(r)).collect();
            ball_volume(&hs) * unit
        };
        match fam.as_str() {
            // One oblique half-space.
            "half" => {
                let (nn, h) = (normal(&mut g), g.r(-0.95, 0.95));
                let b = half(r, nn, h, &mut g);
                let hb = place(&b);
                let v = shared(&[&b]);
                let at = format!("#{i} {r:?} n {nn:?} h {h}");
                t.take(&format!("{at} e-h"), solid - v, solid, || {
                    topo::subtract(&e, &hb, tol())
                });
                t.take(&format!("{at} e^h"), v, solid, || {
                    topo::intersect(&e, &hb, tol())
                });
            }
            // A turned brick about a random point of the wall or the body.
            "brick" | "tiny" => {
                let s = g.dir();
                let at_wall = Point3::new(s.x * r.0, s.y * r.1, s.z * r.0);
                let deep = if fam == "tiny" { 1.0 } else { g.r(0.0, 1.0) };
                let c = Point3::origin() + (at_wall - Point3::origin()) * deep;
                // sizes in the body's own scales along the brick's own axes
                let turn = if g.u() < 0.4 {
                    Affine3::rotation_about_axis(Point3::origin(), Vec3::unit_y(), g.r(0.0, TAU))
                } else {
                    Affine3::rotation_about_axis(Point3::origin(), g.dir(), g.r(0.0, 3.0))
                };
                let small = if fam == "tiny" {
                    10f64.powf(g.r(-3.0, -0.5))
                } else {
                    1.0
                };
                let half_of = |g: &mut Rng, e: Vec3<f64>| {
                    let d = turn.transform_vec(e);
                    let reach = 1.0 / Vec3::new(d.x / r.0, d.y / r.1, d.z / r.0).norm();
                    small * reach * 10f64.powf(g.r(-1.0, 0.4))
                };
                let hx = half_of(&mut g, Vec3::unit_x());
                let hy = half_of(&mut g, Vec3::unit_y());
                let hz = half_of(&mut g, Vec3::unit_z());
                let b = Block {
                    s: [(-hx, hx), (-hy, hy), (-hz, hz)],
                    m: Affine3::translation(c - Point3::origin()) * turn,
                };
                if std::env::var("V8_SHOW").is_ok() {
                    for ax in 0..3usize {
                        for (p, q) in [(0, 0), (0, 1), (1, 0), (1, 1)] {
                            let pick = |t: (f64, f64), k: i32| if k == 0 { t.0 } else { t.1 };
                            let at = |t: f64| {
                                let mut w = [0.0; 3];
                                let (y, z) = ((ax + 1) % 3, (ax + 2) % 3);
                                w[ax] = b.s[ax].0 + (b.s[ax].1 - b.s[ax].0) * t;
                                w[y] = pick(b.s[y], p);
                                w[z] = pick(b.s[z], q);
                                b.m.transform_point(Point3::new(w[0], w[1], w[2]))
                            };
                            let form = |t: f64| {
                                let p = at(t);
                                (p.x * p.x + p.z * p.z) / (r.0 * r.0) + p.y * p.y / (r.1 * r.1)
                                    - 1.0
                            };
                            let len = b.s[ax].1 - b.s[ax].0;
                            for j in 0..20000 {
                                let (l, h) = (f64::from(j) / 20000.0, f64::from(j + 1) / 20000.0);
                                if form(l) * form(h) < 0.0 {
                                    let x = at(l);
                                    let d = (at(1.0) - at(0.0)).normalize();
                                    let nn = Vec3::new(
                                        x.x / (r.0 * r.0),
                                        x.y / (r.1 * r.1),
                                        x.z / (r.0 * r.0),
                                    )
                                    .normalize();
                                    println!(
                                        "edge axis {ax} ({p},{q}) crosses at {:?}, sin angle to wall {:.3e}, arms {:.3e} {:.3e}",
                                        x,
                                        d.dot(nn),
                                        l * len,
                                        (1.0 - l) * len
                                    );
                                }
                            }
                        }
                    }
                }
                let bb = place(&b);
                let v = shared(&[&b]);
                let vb = b.vol();
                let parts = solid + vb;
                let at = format!("#{i} {r:?} brick ({hx:.3e} {hy:.3e} {hz:.3e}) at {c:?}");
                t.take(&format!("{at} u"), parts - v, parts, || {
                    topo::union(&e, &bb, tol())
                });
                t.take(&format!("{at} e-b"), solid - v, parts, || {
                    topo::subtract(&e, &bb, tol())
                });
                t.take(&format!("{at} b-e"), vb - v, parts, || {
                    topo::subtract(&bb, &e, tol())
                });
                t.take(&format!("{at} ^"), v, parts, || {
                    topo::intersect(&e, &bb, tol())
                });
            }
            // Three half-spaces in turn, each taken or kept.
            "chain" => {
                let mut body = e.clone();
                let mut have: Vec<Hs> = Vec::new();
                let mut trail = format!("#{i} {r:?}");
                for k in 0..4 {
                    let nn = if g.u() < 0.3 { normal(&mut g) } else { g.dir() };
                    let h = g.r(0.0, 0.8);
                    let b = half(r, nn, h, &mut g);
                    let hb = place(&b);
                    // The body side is −n: keep n·x <= h.
                    let mut hs = b.hs(r);
                    let f = hs[3]; // the −y face of the brick, outward −n
                    hs.clear();
                    let keep = Hs {
                        n: f.n * -1.0,
                        h: -f.h,
                    };
                    have.push(keep);
                    let want = ball_volume(&have) * unit;
                    trail = format!("{trail} [{k}: n {nn:?} h {h}]");
                    match t.take(&trail, want, solid, || topo::subtract(&body, &hb, tol())) {
                        Some(Some(b)) => body = b,
                        _ => break,
                    }
                }
            }
            // A half-space cut, then a brick across its rim, every op.
            "rim" => {
                let (nn, h) = (g.dir(), g.r(-0.5, 0.8));
                let b1 = half(r, nn, h, &mut g);
                let h1 = place(&b1);
                let v1 = shared(&[&b1]);
                let at = format!("#{i} {r:?} n {nn:?} h {h}");
                let Some(Some(cut)) = t.take(&format!("{at} first"), solid - v1, solid, || {
                    topo::subtract(&e, &h1, tol())
                }) else {
                    continue;
                };
                // a point of the rim
                let (u, v) = basis(nn);
                let p = g.r(0.0, TAU);
                let q = nn * h + (u * p.cos() + v * p.sin()) * (1.0 - h * h).sqrt();
                let c =
                    Vec3::new(q.x * r.0, q.y * r.1, q.z * r.0) + g.dir() * (0.05 * r.0.min(r.1));
                let turn = Affine3::rotation_about_axis(Point3::origin(), g.dir(), g.r(0.0, 3.0));
                let half_of = |g: &mut Rng, e: Vec3<f64>| {
                    let d = turn.transform_vec(e);
                    let reach = 1.0 / Vec3::new(d.x / r.0, d.y / r.1, d.z / r.0).norm();
                    reach * 10f64.powf(g.r(-0.8, 0.1))
                };
                let hx = half_of(&mut g, Vec3::unit_x());
                let hy = half_of(&mut g, Vec3::unit_y());
                let hz = half_of(&mut g, Vec3::unit_z());
                let b = Block {
                    s: [(-hx, hx), (-hy, hy), (-hz, hz)],
                    m: Affine3::translation(c) * turn,
                };
                let bb = place(&b);
                let vb = b.vol();
                let ve = solid - v1;
                let s = shared(&[&b]) - shared(&[&b, &b1]);
                let parts = solid + vb;
                let at = format!("{at} brick ({hx:.3e} {hy:.3e} {hz:.3e}) at {c:?}");
                t.take(&format!("{at} u"), ve + vb - s, parts, || {
                    topo::union(&cut, &bb, tol())
                });
                t.take(&format!("{at} e-b"), ve - s, parts, || {
                    topo::subtract(&cut, &bb, tol())
                });
                t.take(&format!("{at} b-e"), vb - s, parts, || {
                    topo::subtract(&bb, &cut, tol())
                });
                t.take(&format!("{at} ^"), s, parts, || {
                    topo::intersect(&cut, &bb, tol())
                });
            }
            // A brick with a corner, or an edge, k ε off the wall.
            "near" => {
                let s = if g.u() < 0.3 {
                    let z = g.r(0.0, 0.1f64).sqrt();
                    let f = g.r(0.0, TAU);
                    Vec3::new(z * f.cos(), (1.0 - z * z).sqrt(), z * f.sin())
                } else {
                    g.dir()
                };
                let on = Vec3::new(s.x * r.0, s.y * r.1, s.z * r.0);
                let nrm = Vec3::new(s.x / r.0, s.y / r.1, s.z / r.0).normalize();
                let k = [
                    0.0, 1.0, 2.0, 5.0, 9.0, 11.0, 20.0, 50.0, -1.0, -2.0, -5.0, -9.0, -11.0,
                    -20.0, -50.0,
                ][g.pick(15)];
                let corner = on + nrm * (k * tol().eps());
                let turn = Affine3::rotation_about_axis(Point3::origin(), g.dir(), g.r(0.0, 3.0));
                let size = r.0.min(r.1) * 10f64.powf(g.r(-1.0, 0.0));
                let edge = g.u() < 0.4;
                let sx = if edge {
                    (-size * 0.7, size)
                } else {
                    (0.0, size)
                };
                let b = Block {
                    s: [sx, (0.0, size), (0.0, size)],
                    m: Affine3::translation(corner) * turn,
                };
                let bb = place(&b);
                let v = shared(&[&b]);
                let vb = b.vol();
                let parts = solid + vb;
                let at = format!(
                    "#{i} {r:?} {} {k} eps size {size:.3e} at {s:?}",
                    if edge { "edge" } else { "corner" }
                );
                if std::env::var("V8_MC").is_ok() {
                    // The shared volume by points in the brick, no closed form.
                    let mut m = Rng(i.wrapping_add(77));
                    let n = 4_000_000u32;
                    let hits = (0..n)
                        .filter(|_| {
                            let q = Point3::new(
                                m.r(b.s[0].0, b.s[0].1),
                                m.r(b.s[1].0, b.s[1].1),
                                m.r(b.s[2].0, b.s[2].1),
                            );
                            let p = b.m.transform_point(q);
                            (p.x * p.x + p.z * p.z) / (r.0 * r.0) + p.y * p.y / (r.1 * r.1) < 1.0
                        })
                        .count();
                    println!(
                        "MC {at}: shared {:e} closed form {v:e} brick {vb:e}",
                        vb * hits as f64 / f64::from(n)
                    );
                }
                t.take(&format!("{at} u"), parts - v, parts, || {
                    topo::union(&e, &bb, tol())
                });
                t.take(&format!("{at} e-b"), solid - v, parts, || {
                    topo::subtract(&e, &bb, tol())
                });
                t.take(&format!("{at} b-e"), vb - v, parts, || {
                    topo::subtract(&bb, &e, tol())
                });
                t.take(&format!("{at} ^"), v, parts, || {
                    topo::intersect(&e, &bb, tol())
                });
            }
            // A plane that leans k ε over its section, near a parallel.
            "lean" => {
                let h = g.r(-0.98, 0.98);
                let rho = r.0 * (1.0 - h * h).sqrt();
                let k = 10f64.powf(g.r(-0.7, 3.0));
                let lean = k * tol().eps() / rho;
                let f = g.r(0.0, TAU);
                let nb = Vec3::new(lean.sin() * f.cos(), lean.cos(), lean.sin() * f.sin());
                let img = Vec3::new(nb.x * r.0, nb.y * r.1, nb.z * r.0);
                let l = img.norm();
                let nn = img / l;
                let hh = h * r.1 * nb.y / l;
                let b = half(r, nn, hh, &mut g);
                let hb = place(&b);
                let v = shared(&[&b]);
                let at = format!("#{i} {r:?} h {h} lean {k} eps over rim");
                t.take(&format!("{at} e-h"), solid - v, solid, || {
                    topo::subtract(&e, &hb, tol())
                });
                t.take(&format!("{at} e^h"), v, solid, || {
                    topo::intersect(&e, &hb, tol())
                });
            }
            // A round rod whose cap's plane cuts the body, its wall outside it,
            // through it or beside it.
            "disc" => {
                let (nn, h) = (normal(&mut g), g.r(-0.9, 0.9));
                let b = half(r, nn, h, &mut g);
                let far = r.0.max(r.1);
                let rad = far * [0.3, 0.9, 1.05, 1.5, 3.0][g.pick(5)];
                let disc = profile::Profile::new(
                    geom_core_plane(),
                    vec![
                        profile::circle(geom_core::Point2::new(0.0, 0.0), rad, tol())
                            .unwrap()
                            .into(),
                    ],
                )
                .validate(tol())
                .unwrap();
                let depth = sweep::Extrusion::straight(3.0 * far, sweep::ExtrudeSide::Along);
                let rod = finished(
                    "rod",
                    sweep::extrude(&disc, depth, tol())
                        .unwrap()
                        .body
                        .into_body(),
                    tol(),
                );
                // the profile's z to the block's y
                let up = Affine3::from_parts(
                    geom_core::Mat3::from_cols(Vec3::unit_z(), Vec3::unit_x(), Vec3::unit_y()),
                    Vec3::zero(),
                );
                let hb = posed(&posed(&rod, &(b.m * up)), &w);
                let v = shared(&[&b]);
                let vr = PI * rad * rad * 3.0 * far;
                let at = format!("#{i} {r:?} rod {rad} n {nn:?} h {h}");
                // The half-space's volume holds only where the rod holds the whole cap.
                let clear = (0..400u32).all(|k| {
                    let z = 1.0 - 2.0 * (f64::from(k) + 0.5) / 400.0;
                    let t = 2.399963 * f64::from(k);
                    let q = Vec3::new(
                        (1.0 - z * z).sqrt() * t.cos(),
                        z,
                        (1.0 - z * z).sqrt() * t.sin(),
                    );
                    let p = Vec3::new(q.x * r.0, q.y * r.1, q.z * r.0);
                    let ax = b.m.transform_vec(Vec3::unit_y());
                    let off = (p - ax * p.dot(ax)).norm();
                    p.dot(ax) < b.m.cols()[3].dot(ax) || off < rad
                });
                let mut u = Tally::default();
                let t = if clear { &mut t } else { &mut u };
                t.take(&format!("{at} e-r"), solid - v, solid, || {
                    topo::subtract(&e, &hb, tol())
                });
                t.take(&format!("{at} e^r"), v, solid, || {
                    topo::intersect(&e, &hb, tol())
                });
                t.take(&format!("{at} u"), solid + vr - v, solid + vr, || {
                    topo::union(&e, &hb, tol())
                });
                if u.built > 0 {
                    println!("NOTE {at}: built with the wall through the body");
                }
            }
            // One cut, turned about the body's axis: #i picks the azimuth.
            "turn" => {
                let (y, d) = (0.7422_f64, 1.0574);
                let az = TAU * i as f64 / 12.0;
                let l = (1.0 - y * y).sqrt();
                let nb = Vec3::new(l * az.cos(), y, l * az.sin());
                let im = Vec3::new(nb.x * r.0, nb.y * r.1, nb.z * r.0);
                let b = half(r, im / im.norm(), d / im.norm(), &mut g);
                let hb = b.body();
                let e = egg(r);
                let v = shared(&[&b]);
                let before = t.built;
                t.take(
                    &format!("azimuth {:.0} deg", az.to_degrees()),
                    solid - v,
                    solid,
                    || topo::subtract(&e, &hb, tol()),
                );
                println!(
                    "azimuth {:.0} deg: {}",
                    az.to_degrees(),
                    if t.built > before { "built" } else { "refused" }
                );
            }
            // The two pieces of one cut, united again.
            "mate" => {
                let (nn, h) = (normal(&mut g), g.r(-0.9, 0.9));
                let b = half(r, nn, h, &mut g);
                let hb = place(&b);
                let v = shared(&[&b]);
                let at = format!("#{i} {r:?} n {nn:?} h {h}");
                let lo = t.take(&format!("{at} e-h"), solid - v, solid, || {
                    topo::subtract(&e, &hb, tol())
                });
                let hi = t.take(&format!("{at} e^h"), v, solid, || {
                    topo::intersect(&e, &hb, tol())
                });
                if let (Some(Some(lo)), Some(Some(hi))) = (lo, hi) {
                    t.take(&format!("{at} lo u hi"), solid, solid, || {
                        topo::union(&lo, &hi, tol())
                    });
                    t.take(&format!("{at} lo - hi"), solid - v, solid, || {
                        topo::subtract(&lo, &hi, tol())
                    });
                    t.take(&format!("{at} lo ^ hi"), 0.0, solid, || {
                        topo::intersect(&lo, &hi, tol())
                    });
                    t.take(&format!("{at} e - hi"), solid - v, solid, || {
                        topo::subtract(&e, &hi, tol())
                    });
                    t.take(&format!("{at} hi u h"), v + b.vol() - v, solid, || {
                        topo::union(&hi, &hb, tol())
                    });
                }
            }
            _ => panic!("family"),
        }
    }
    t.print(&format!("{fam} {seed}..{}", seed + n));
}
