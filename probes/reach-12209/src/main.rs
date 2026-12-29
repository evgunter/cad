//! `reach FAMILY SEED FROM N [door] [step]`: random bodies of up to three
//! round primitives whose axes lie in planes parallel to xz, shelled, and held
//! to the boolean of the inset primitives and to a quadrature of its own.
use core::f64::consts::{FRAC_PI_2, PI, TAU};
use geom_core::{Affine3, Point2, Point3, Tol, Vec3, WorkAllowance};
use sweep::test_support::{arc_polygon, finished, prism_at, revolved_about_y};
use topo::{AtRestBody, Body, BooleanResult, FaceKey};

struct Rng(u64);
impl Rng {
    fn next(&mut self) -> f64 {
        self.0 = self.0.wrapping_add(0x9E37_79B9_7F4A_7C15);
        let mut z = self.0;
        z = (z ^ (z >> 30)).wrapping_mul(0xBF58_476D_1CE4_E5B9);
        z = (z ^ (z >> 27)).wrapping_mul(0x94D0_49BB_1331_11EB);
        ((z ^ (z >> 31)) >> 11) as f64 / (1u64 << 53) as f64
    }
    fn of(&mut self, a: f64, b: f64) -> f64 {
        a + (b - a) * self.next()
    }
    fn log(&mut self, a: f64, b: f64) -> f64 {
        self.of(a.ln(), b.ln()).exp()
    }
    fn pick(&mut self, n: usize) -> usize {
        (self.next() * n as f64) as usize
    }
}

/// Radius `r0` at `z0`, `r1` at `z1` along its own axis, tilted about y, moved.
#[derive(Clone, Copy, Debug)]
struct Prim {
    r: [f64; 2],
    z: [f64; 2],
    arcs: usize,
    spin: f64,
    tilt: f64,
    at: [f64; 3],
    hole: bool,
}
impl Prim {
    fn slope(&self) -> f64 {
        (self.r[1] - self.r[0]) / (self.z[1] - self.z[0])
    }
    /// The walls moved in by `t` as the material's: a hole grows.
    fn moved(&self, side: f64, caps: f64) -> Self {
        let s = if self.hole { -1.0 } else { 1.0 };
        let k = self.slope();
        let r_at = |z: f64| self.r[0] + k * (z - self.z[0]) - s * side * k.hypot(1.0);
        let mut z = [self.z[0] + s * caps, self.z[1] - s * caps];
        let mut out = *self;
        for i in 0..2 {
            if k != 0.0 && (self.r[i] == 0.0 || r_at(z[i]) < 0.0) {
                z[i] = self.z[0] - (self.r[0] - s * side * k.hypot(1.0)) / k;
                out.r[i] = 0.0;
            } else {
                out.r[i] = r_at(z[i]);
            }
        }
        out.z = z;
        out
    }
    fn body(&self, tol: Tol) -> AtRestBody<f64> {
        let still = Vec3::new(0.0, 0.0, 0.0);
        let turn = |a, by| Affine3::rotation_about_axis(Point3::origin(), a, by);
        let (raw, up) = if self.r[0] == self.r[1] && self.arcs >= 2 {
            let sec = arc_polygon(self.arcs, self.r[0], Point2::new(0.0, 0.0));
            (
                prism_at(sec, self.z[0], self.z[1] - self.z[0], tol),
                Affine3::translation(still),
            )
        } else {
            let mut v = vec![(0.0, self.z[0])];
            for i in 0..2 {
                if self.r[i] > 0.0 {
                    v.push((self.r[i], self.z[i]));
                }
            }
            v.push((0.0, self.z[1]));
            let v = v
                .into_iter()
                .map(|(x, y)| (Point2::new(x, y), 0.0))
                .collect();
            (
                revolved_about_y(v, sweep::Revolution::Full, tol),
                turn(Vec3::unit_x(), FRAC_PI_2),
            )
        };
        let [x, y, z] = self.at;
        let m = Affine3::translation(Vec3::new(x, y, z))
            * turn(Vec3::unit_y(), self.tilt)
            * turn(Vec3::unit_z(), self.spin)
            * up;
        let m = geom_core::test_support::rigid(&m, tol);
        finished(
            "prim",
            topo::transform_rigid(&finished("raw", raw, tol), &m).unwrap(),
            tol,
        )
    }
    fn volume(&self) -> f64 {
        let [a, b] = self.r;
        PI / 3.0 * (a * a + a * b + b * b) * (self.z[1] - self.z[0])
    }
    /// Where the line along y through (x, z) is inside it.
    fn run(&self, x: f64, z: f64) -> Option<(f64, f64)> {
        let (s, c) = self.tilt.sin_cos();
        let (dx, dz) = (x - self.at[0], z - self.at[2]);
        let (u, w) = (dx * s + dz * c, dx * c - dz * s);
        if u < self.z[0] || u > self.z[1] {
            return None;
        }
        let r = self.r[0] + self.slope() * (u - self.z[0]);
        let h2 = r * r - w * w;
        (h2 > 0.0).then(|| (self.at[1] - h2.sqrt(), self.at[1] + h2.sqrt()))
    }
}

/// The volume all of `ps` share, over the last one's own axis plane.
fn shared(ps: &[&Prim]) -> f64 {
    let p = ps[ps.len() - 1];
    let (n, m) = (3000, 1200);
    let (s, c) = p.tilt.sin_cos();
    // Only the part of the axis near the others: they are all within the first's box.
    let mut sum = 0.0;
    for i in 0..n {
        let u = p.z[0] + (p.z[1] - p.z[0]) * (i as f64 + 0.5) / n as f64;
        let r = p.r[0] + p.slope() * (u - p.z[0]);
        for j in 0..m {
            let th = PI * (j as f64 + 0.5) / m as f64;
            let w = r * th.cos();
            let (x, z) = (p.at[0] + u * s + w * c, p.at[2] + u * c - w * s);
            let mut run = (p.at[1] - r * th.sin(), p.at[1] + r * th.sin());
            for q in &ps[..ps.len() - 1] {
                match q.run(x, z) {
                    Some((a, b)) => run = (run.0.max(a), run.1.min(b)),
                    None => run = (0.0, 0.0),
                }
            }
            if run.1 > run.0 {
                sum += (run.1 - run.0) * r * th.sin();
            }
        }
    }
    sum * (p.z[1] - p.z[0]) / n as f64 * PI / m as f64
}
fn closed(ps: &[Prim]) -> f64 {
    let holes = ps[1..].iter().all(|p| p.hole);
    let v = |k: &[usize]| shared(&k.iter().map(|&i| &ps[i]).collect::<Vec<_>>());
    match (ps.len(), holes) {
        (2, true) => ps[0].volume() - v(&[0, 1]),
        (2, false) => ps[0].volume() + ps[1].volume() - v(&[0, 1]),
        (3, true) => ps[0].volume() - v(&[0, 1]) - v(&[0, 2]) + v(&[0, 1, 2]),
        (3, false) if !ps[1].hole && !ps[2].hole => {
            ps.iter().map(Prim::volume).sum::<f64>() - v(&[0, 1]) - v(&[0, 2]) - v(&[1, 2])
                + v(&[0, 1, 2])
        }
        _ => f64::NAN,
    }
}

fn made(ps: &[Prim], tol: Tol) -> Result<AtRestBody<f64>, String> {
    let mut b = ps[0].body(tol);
    for p in &ps[1..] {
        let q = p.body(tol);
        let r = if p.hole {
            topo::subtract(&b, &q, tol)
        } else {
            topo::union(&b, &q, tol)
        };
        b = match r {
            Ok(BooleanResult::Body(c)) => c.body,
            Ok(_) => return Err("empty".into()),
            Err(e) => return Err(short(&format!("{e:?}"), 60)),
        };
    }
    Ok(b)
}
fn short(s: &str, n: usize) -> String {
    s.chars().filter(|c| *c != '\n').take(n).collect()
}
fn volume(b: &AtRestBody<f64>, tol: Tol) -> f64 {
    topo::mass_properties(b, tol, topo::test_support::pinned_resolution(tol))
        .map_or(f64::NAN, |m| m.enclosure.volume)
}

fn draw(family: &str, g: &mut Rng) -> (Vec<Prim>, f64) {
    let big = 0.010;
    let arcs = 1 + g.pick(3);
    let spin = g.of(0.0, TAU);
    let mut run = Prim {
        r: [big; 2],
        z: [-0.08, 0.08],
        arcs,
        spin,
        tilt: 0.0,
        at: [0.0; 3],
        hole: false,
    };
    let mut other = Prim {
        arcs: 1 + g.pick(3),
        spin: g.of(0.0, TAU),
        ..run
    };
    let len = |tilt: f64, r: f64| (big + r) / tilt.sin() + 0.012;
    let t;
    match family {
        // a tapered hole through or into the rod
        "taperhole" | "taperboss" => {
            other.hole = family == "taperhole";
            other.tilt = g.of(12.0, 90.0).to_radians();
            other.at = [0.0, g.of(-0.008, 0.008), 0.0];
            let k = g.of(1.0, 25.0f64).to_radians().tan();
            let r = g.log(0.001, 0.006);
            let l = len(other.tilt, r);
            // radius r at the axis, the narrow end cut at the apex or before it
            let lo = (-l).max(-r / k);
            let lo = if family == "taperboss" && g.pick(2) == 0 {
                0.0f64.max(lo)
            } else {
                lo
            };
            other.z = [lo, l];
            other.r = [(r + k * lo).max(0.0), r + k * l];
            if other.r[0] < 1e-9 {
                other.r[0] = 0.0;
            }
            t = g.log(0.0001, 0.003);
            run.z = [-0.02 - l - r - k * l, 0.02 + l + r + k * l];
        }
        // a pointed cone whose tip is about the far wall
        "tip" => {
            other.hole = g.pick(2) == 0;
            other.tilt = g.of(25.0, 90.0).to_radians();
            other.at = [0.0, g.of(-0.006, 0.006), 0.0];
            let half = big
                .hypot(0.0)
                .mul_add(big, -other.at[1] * other.at[1])
                .sqrt()
                / other.tilt.sin();
            let k = g.of(3.0, 40.0f64).to_radians().tan();
            let tip = half + g.of(-0.003, 0.004);
            let back = -half - 0.012;
            other.z = [back, tip];
            other.r = [(tip - back) * k, 0.0];
            t = g.log(0.0001, 0.002);
            run.z = [-0.09, 0.09];
        }
        // a hole or boss that comes near the rod's side
        "break" => {
            other.hole = g.pick(2) == 0;
            other.tilt = g.of(12.0, 90.0).to_radians();
            let r = g.of(0.001, 0.008);
            t = g.log(0.0001, 0.002);
            other.at = [0.0, big - r + g.of(-3.0, 3.0) * t, 0.0];
            let l = len(other.tilt, r);
            other.r = [r; 2];
            other.z = [-l, l];
            if g.pick(3) == 0 {
                let k = g.of(-0.1, 0.1);
                other.r = [r - k * l, r + k * l];
                if other.r[0] <= 0.0 || other.r[1] <= 0.0 {
                    other.r = [r; 2];
                }
            }
        }
        "equal" => {
            other.tilt = g.of(15.0, 90.0).to_radians();
            let r = big
                * (1.0
                    + if g.pick(4) == 0 {
                        0.0
                    } else {
                        g.log(1e-5, 0.05) * if g.pick(2) == 0 { 1.0 } else { -1.0 }
                    });
            other.at = [
                0.0,
                if g.pick(3) == 0 {
                    0.0
                } else {
                    g.log(1e-6, 0.004)
                },
                0.0,
            ];
            let l = len(other.tilt, r) + 0.01;
            other.r = [r; 2];
            other.z = [if g.pick(2) == 0 { 0.0 } else { -l }, l];
            t = g.log(0.0001, 0.004);
        }
        // a blind hole anywhere, round or tapered
        "blind" => {
            other.hole = true;
            other.tilt = g.of(25.0, 90.0).to_radians();
            let r = g.log(0.0005, 0.007);
            other.at = [0.0, g.of(-1.0, 1.0) * (big - r) * 0.98, 0.0];
            let l = len(other.tilt, r);
            let half = (big * big - other.at[1] * other.at[1]).sqrt() / other.tilt.sin();
            t = g.log(0.0003, 0.004);
            other.z = [-half + g.of(0.0, 2.0 * half), l];
            other.r = [r; 2];
            if g.pick(3) == 0 {
                other.r[1] = r * g.of(1.0, 2.0);
            }
        }
        // a rod or a hole down a wide cone
        "nested" => {
            let k = g.of(25.0, 70.0f64).to_radians().tan();
            let top = g.of(0.0005, 0.004);
            let cap = if g.pick(3) == 0 { 0.0 } else { top };
            run.z = [top.min(cap), 0.02];
            run.r = [run.z[0] * k, 0.02 * k];
            other.hole = g.pick(2) == 0;
            other.tilt = g.of(0.0, 15.0).to_radians();
            let r = g.log(0.0005, 0.004);
            other.r = [r; 2];
            other.at = [
                g.of(-1.0, 1.0) * 0.012 * k,
                g.of(-1.0, 1.0) * 0.006 * k,
                0.0,
            ];
            other.z = [
                if other.hole { -0.03 } else { -0.02 },
                if g.pick(2) == 0 { 0.05 } else { 0.012 },
            ];
            t = g.log(0.0001, 0.002);
        }
        "twohole" => {
            other.hole = true;
            other.tilt = g.of(20.0, 90.0).to_radians();
            let r = g.log(0.001, 0.005);
            other.r = [r; 2];
            other.at = [0.0, g.of(-0.006, 0.006), 0.0];
            let l = len(other.tilt, r);
            other.z = [-l, l];
            t = g.log(0.0001, 0.0015);
            let r2 = g.log(0.001, 0.005);
            let mut third = Prim {
                r: [r2; 2],
                arcs: 1 + g.pick(3),
                spin: g.of(0.0, TAU),
                ..other
            };
            third.at = [0.0, g.of(-0.006, 0.006), g.of(-0.015, 0.015)];
            third.tilt = g.of(-90.0, 90.0).to_radians();
            if third.tilt.abs() < 0.35 {
                third.tilt = 0.6;
            }
            let l = (big + r2) / third.tilt.sin().abs() + 0.012;
            third.z = [-l, l];
            run.z = [-0.1, 0.1];
            return (vec![run, other, third], t);
        }
        // two rods of like size at a few degrees
        "like" => {
            other.tilt = g.of(4.0, 20.0).to_radians();
            let r = big * g.of(0.4, 0.95);
            other.r = [r; 2];
            other.at = [0.0, g.of(0.0, 0.3) * big, 0.0];
            let l = len(other.tilt, r);
            other.z = [-l, l];
            run.z = [-l, l];
            t = g.log(0.0002, 0.001);
        }
        // a boss or a hole that ends a few to a few hundred eps thick
        "thin" => {
            other.hole = g.pick(3) == 0;
            other.tilt = g.log(2.0, 60.0).to_radians();
            let end = g.log(3e-8, 2e-5);
            t = g.log(0.0002, 0.001);
            let r = if other.hole { end } else { t + end };
            other.r = [r; 2];
            other.at = [
                0.0,
                if g.pick(2) == 0 {
                    0.0
                } else {
                    g.of(-0.009, 0.009)
                },
                0.0,
            ];
            let l = len(other.tilt, r);
            other.z = [-l, l];
            run.z = [-l - 0.01, l + 0.01];
        }
        // a boss that shrinks to 30 nm to 2 um, its seams many
        "needle" => {
            other.tilt = g.log(1.5, 45.0).to_radians();
            let end = (g.log(30.0, 2000.0) * Tol::witness().eps()).min(0.002);
            t = g.log(0.00005, 0.001);
            let r = t + end;
            run.arcs = 1 + g.pick(6);
            other.arcs = 1 + g.pick(6);
            other.r = [r; 2];
            other.at = [
                0.0,
                if g.pick(3) == 0 {
                    0.0
                } else {
                    g.of(-0.0085, 0.0085)
                },
                0.0,
            ];
            let l = len(other.tilt, r);
            other.z = [-l, l];
            if g.pick(3) == 0 {
                let k = g.of(0.0001, 0.02);
                other.r = [t * k.hypot(1.0) + end, t * k.hypot(1.0) + end + k * 2.0 * l];
            }
            run.z = [-l - 0.01, l + 0.01];
        }
        // rods fused at 1, 3 or 5 degrees, drawn as the body's table
        "few" => {
            let deg = [1.0, 3.0, 5.0, 2.0, 8.0][g.pick(5)];
            other.tilt = f64::to_radians(deg);
            let r = big * [0.5, 0.9, 0.7][g.pick(3)];
            other.r = [r; 2];
            other.at = [0.0, 0.0011, 0.0];
            let l = len(other.tilt, r);
            other.z = [-l, l];
            run.z = [-l, l];
            t = 0.0005;
        }
        // a pin or a groove along a disc's rim, out of parallel by a little
        "pin" => {
            let h = g.log(0.0015, 0.01);
            let r = g.log(0.0008, 0.005);
            other.hole = g.pick(2) == 0;
            other.tilt = g.log(1e-5, 0.1);
            let off = g.of(-0.5, 0.5) * big;
            let x = (big * big - off * off).sqrt() + g.of(-0.4, 0.4) * r;
            other.at = [x, off, 0.0];
            other.r = [r; 2];
            other.z = [-h - 0.008, h + 0.008];
            run.z = [-h, h];
            t = g.log(0.0001, 0.3 * r.min(h));
        }
        // the same, of one radius and tilt: a pin left `end` thick
        "sliver" => {
            let h = g.log(0.0012, 0.004);
            other.tilt = g.log(1e-4, 0.05);
            let end = h * other.tilt * g.of(1.2, 5.0);
            t = 0.0004;
            other.arcs = 2 + g.pick(4);
            other.r = [t + end; 2];
            other.at = [big, 0.0, 0.0];
            other.z = [-h - 0.004, h + 0.004];
            run.z = [-h, h];
        }
        // a hole that grows wider than the cavity it runs through
        "swap" => {
            other.hole = true;
            other.tilt = g.of(20.0, 90.0).to_radians();
            let r = big * g.of(0.6, 0.98);
            other.r = [r; 2];
            other.at = [
                0.0,
                if g.pick(2) == 0 {
                    0.0
                } else {
                    g.log(1e-6, 1e-4)
                },
                0.0,
            ];
            let l = len(other.tilt, r);
            other.z = [-l, l];
            run.z = [-0.1, 0.1];
            t = (big - r) * g.of(0.2, 1.3);
        }
        "drilled" => {
            other.hole = true;
            other.tilt = g.log(6.0, 90.0).to_radians();
            let r = g.log(0.0005, 0.007);
            t = g.log(0.0001, 0.0025).min((big - r) * 0.4);
            other.r = [r; 2];
            other.at = [0.0, g.of(-1.0, 1.0) * (big - r - 2.2 * t).max(0.0), 0.0];
            let l = len(other.tilt, r);
            other.z = [-l, l];
            run.z = [-l, l];
        }
        f => panic!("no family {f}"),
    }
    (vec![run, other], t)
}

fn main() {
    let a: Vec<String> = std::env::args().collect();
    let n = |k: usize| a[k].parse::<u64>().unwrap();
    let (family, seed, from, count) = (a[1].as_str(), n(2), n(3), n(4));
    let has = |s: &str| a[5..].iter().any(|x| x == s);
    std::panic::set_hook(Box::new(|_| {}));
    let tol = Tol::witness();
    for i in from..from + count {
        let mut g = Rng(seed.wrapping_mul(1_000_003).wrapping_add(i * 7_919));
        for _ in 0..3 {
            g.next();
        }
        let (ps, t) = draw(family, &mut g);
        // which wall moves alone, in door `alone`
        let who = g.pick(2);
        let by = t * if g.pick(2) == 0 { 1.0 } else { -1.0 };
        if has("show") {
            println!("{family} {seed}:{i} t={t:.6} {ps:#?}");
        }
        let head = format!("{family} {seed}:{i}");
        let line = std::panic::catch_unwind(|| {
            one(
                &ps,
                t,
                tol,
                has("step"),
                has("alone").then_some((who, by)),
                has("mesh"),
            )
        })
        .unwrap_or_else(|e| {
            let m = e
                .downcast_ref::<String>()
                .cloned()
                .or_else(|| e.downcast_ref::<&str>().map(|s| (*s).to_string()));
            format!("PANIC {}", short(&m.unwrap_or_default(), 160))
        });
        println!("{head} {line}");
    }
}

fn one(
    ps: &[Prim],
    t: f64,
    tol: Tol,
    step: bool,
    alone: Option<(usize, f64)>,
    say: bool,
) -> String {
    let mut body = match made(ps, tol) {
        Ok(b) => b,
        Err(e) => return format!("NOBODY {e}"),
    };
    if step {
        let text = step_export::step_string(&body, &step_export::StepOptions::default(), tol);
        let Ok(text) = text else {
            return "NOSTEP export".into();
        };
        body = match step_import::import_step(&text, &step_import::ImportOptions::default(), tol) {
            Ok(step_import::StepImport::Solid { body, .. }) => body,
            _ => return "NOSTEP import".into(),
        };
    }
    let edges = body.edges().count();
    let start = std::time::Instant::now();
    let (got, inset): (Result<AtRestBody<f64>, String>, Vec<Prim>) = match alone {
        None => {
            let out = topo::shell(&body, t, tol, WorkAllowance::ONE);
            (
                out.map(|s| s.body).map_err(|e| {
                    if say {
                        format!("{e} || {e:?}")
                    } else {
                        short(&format!("{e:?}"), 1500)
                    }
                }),
                ps.iter()
                    .map(|p| {
                        let mut q = p.moved(t, t);
                        if !p.hole && p.z[0] == 0.0 && p.slope() == 0.0 {
                            q.z[0] = 0.0
                        }
                        q
                    })
                    .collect(),
            )
        }
        Some((who, by)) => {
            let mut b: Body<f64> = (*body).clone();
            let p = &ps[who];
            let (s, c) = p.tilt.sin_cos();
            let axis = Vec3::new(s, 0.0, c);
            let faces: Vec<FaceKey> = body
                .faces()
                .map(|(k, _)| k)
                .filter(|k| match body.face_surface(*k) {
                    Ok(geom::Surface::Cylinder { frame, radius }) => {
                        (radius.get() - p.r[0]).abs() < 1e-9
                            && frame.axis().cross(axis).norm() < 1e-6
                    }
                    Ok(geom::Surface::Cone(k)) => {
                        p.slope() != 0.0 && k.axis().cross(axis).norm() < 1e-6
                    }
                    _ => false,
                })
                .collect();
            let out = topo::replace_faces_offset(&mut b, &faces, by, tol, WorkAllowance::ONE);
            let mut q = ps.to_vec();
            // `by` is out of the material: the wall as `moved` with −by.
            // The door moves along the wall's own normal, which points into a hole's material.
            q[who] = p.moved(if p.hole { by } else { -by }, 0.0);
            (
                out.map_err(|e| {
                    if say {
                        format!("{e} || {e:?}")
                    } else {
                        short(&format!("{e:?}"), 1500)
                    }
                })
                .map(|_| finished("moved", b, tol)),
                q,
            )
        }
    };
    let secs = start.elapsed().as_secs_f64();
    let per = secs / edges as f64;
    match got {
        Ok(out) => {
            let base = volume(&body, tol);
            let v = volume(&out, tol);
            let cavity = if alone.is_some() { v } else { base - v };
            let whole = std::panic::catch_unwind(|| made(&inset, tol).map(|b| volume(&b, tol)));
            let by_bool = whole.ok().and_then(Result::ok).unwrap_or(f64::NAN);
            let by_sum = closed(&inset);
            let rel = |w: f64| (cavity - w) / w;
            let tier = topo::validate_geometric(&out, tol).is_ok();
            let bad = !(rel(by_bool).abs() < 1e-7) && !(rel(by_sum).abs() < 1e-5)
                || rel(by_bool).abs() > 1e-7;
            format!(
                "OK{} e={edges} s={secs:.2} per={per:.3} bool={:+.2e} sum={:+.2e} tier3={tier}",
                if bad { " BAD" } else { "" },
                rel(by_bool),
                rel(by_sum)
            )
        }
        Err(e) => format!(
            "ERR e={edges} s={secs:.2} per={per:.3} {}",
            if say { e } else { kind(&e) }
        ),
    }
}

/// The variants a refusal's debug form names, without its numbers.
fn kind(e: &str) -> String {
    let words: Vec<&str> = e
        .split(|c: char| !(c.is_alphanumeric() || c == '_'))
        .filter(|w| w.len() > 3 && w.starts_with(|c: char| c.is_ascii_uppercase()))
        .collect();
    let mut out: Vec<&str> = Vec::new();
    for w in words {
        if !["Some", "None", "FaceKey", "EdgeKey", "VertexKey", "Face"].contains(&w)
            && !out.contains(&w)
        {
            out.push(w);
        }
    }
    out.truncate(6);
    out.join("/")
}
