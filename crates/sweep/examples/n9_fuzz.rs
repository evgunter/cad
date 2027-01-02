//! Review probe (n9): random plane cuts of a spheroid against an oracle that
//! runs no kernel code. `n9_fuzz <family> <from> <count> [a,c] [-v]`.
#![allow(clippy::all, clippy::pedantic, clippy::unwrap_used, clippy::expect_used, clippy::panic)]

use core::f64::consts::{FRAC_PI_2, PI};
use geom_core::{Affine3, Mat3, Point3, Tol, Vec3};
use std::collections::BTreeMap;
use std::panic::{AssertUnwindSafe, catch_unwind};
use sweep::Revolution;
use sweep::test_support::{brick, finished, spheroid_zone};
use topo::{AtRestBody, BooleanError, BooleanResult};

fn tol() -> Tol {
    Tol::witness()
}

struct Draws(u64);
impl Draws {
    fn unit(&mut self) -> f64 {
        self.0 = self.0.wrapping_add(0x9E37_79B9_7F4A_7C15);
        let mut z = self.0;
        z = (z ^ (z >> 30)).wrapping_mul(0xBF58_476D_1CE4_E5B9);
        z = (z ^ (z >> 27)).wrapping_mul(0x94D0_49BB_1331_11EB);
        ((z ^ (z >> 31)) >> 11) as f64 / 2.0_f64.powi(53)
    }
    fn between(&mut self, lo: f64, hi: f64) -> f64 {
        lo + (hi - lo) * self.unit()
    }
    fn exp10(&mut self, lo: f64, hi: f64) -> f64 {
        10f64.powf(self.between(lo, hi))
    }
    fn sign(&mut self) -> f64 {
        if self.unit() < 0.5 { -1.0 } else { 1.0 }
    }
    fn way(&mut self) -> Vec3<f64> {
        let z = self.between(-1.0, 1.0);
        let (s, c) = self.between(0.0, 2.0 * PI).sin_cos();
        let r = (1.0 - z * z).sqrt();
        Vec3::new(r * c, z, r * s)
    }
}

// ---------------------------------------------------------------- oracle
/// `n·x ≤ h` on the unit ball, `n` unit.
#[derive(Clone, Copy, Debug)]
struct Half {
    n: [f64; 3],
    h: f64,
}
fn dot(a: [f64; 3], b: [f64; 3]) -> f64 {
    a[0] * b[0] + a[1] * b[1] + a[2] * b[2]
}
fn cross(a: [f64; 3], b: [f64; 3]) -> [f64; 3] {
    [a[1] * b[2] - a[2] * b[1], a[2] * b[0] - a[0] * b[2], a[0] * b[1] - a[1] * b[0]]
}

/// Area of the disc of radius `r` about 0 inside lines `(nx,ny,d)`: `n·x ≤ d`.
fn disc_area(r: f64, lines: &[(f64, f64, f64)]) -> f64 {
    let mut unit = Vec::with_capacity(lines.len());
    for &(x, y, d) in lines {
        let g = x.hypot(y);
        if g < 1e-300 {
            if d < 0.0 {
                return 0.0;
            }
            continue;
        }
        let (x, y, d) = (x / g, y / g, d / g);
        if d <= -r {
            return 0.0;
        }
        if d >= r {
            continue;
        }
        unit.push((x, y, d));
    }
    let mut area = 0.0;
    for (i, &(x, y, d)) in unit.iter().enumerate() {
        let half = (r * r - d * d).max(0.0).sqrt();
        let (mut lo, mut hi) = (-half, half);
        for (j, &(x2, y2, d2)) in unit.iter().enumerate() {
            if i == j {
                continue;
            }
            // point d·(x,y) + t·(−y,x)
            let (c, s) = (d * (x * x2 + y * y2), -y * x2 + x * y2);
            if s.abs() < 1e-300 {
                if c > d2 {
                    lo = 1.0;
                    hi = -1.0;
                }
                continue;
            }
            let t = (d2 - c) / s;
            if s > 0.0 { hi = hi.min(t) } else { lo = lo.max(t) }
        }
        if hi > lo {
            area += 0.5 * d * (hi - lo);
        }
    }
    // excluded arcs
    let mut out: Vec<(f64, f64)> = Vec::new();
    for &(x, y, d) in &unit {
        let (mid, w) = (y.atan2(x), (d / r).clamp(-1.0, 1.0).acos());
        let lo = (mid - w).rem_euclid(2.0 * PI);
        let hi = lo + 2.0 * w;
        if hi > 2.0 * PI {
            out.push((lo, 2.0 * PI));
            out.push((0.0, hi - 2.0 * PI));
        } else {
            out.push((lo, hi));
        }
    }
    out.sort_by(|a, b| a.partial_cmp(b).unwrap());
    let (mut covered, mut at) = (0.0, 0.0_f64);
    for (lo, hi) in out {
        let lo = lo.max(at);
        if hi > lo {
            covered += hi - lo;
            at = hi;
        }
    }
    area + 0.5 * r * r * (2.0 * PI - covered).max(0.0)
}

fn gauss(n: usize) -> Vec<(f64, f64)> {
    (0..n)
        .map(|i| {
            let mut x = (PI * (i as f64 + 0.75) / (n as f64 + 0.5)).cos();
            let mut dp = 0.0;
            for _ in 0..100 {
                let (mut p0, mut p1) = (1.0, x);
                for k in 2..=n {
                    let k = k as f64;
                    let p2 = ((2.0 * k - 1.0) * x * p1 - (k - 1.0) * p0) / k;
                    p0 = p1;
                    p1 = p2;
                }
                dp = n as f64 * (x * p1 - p0) / (x * x - 1.0);
                let dx = p1 / dp;
                x -= dx;
                if dx.abs() < 1e-16 {
                    break;
                }
            }
            (x, 2.0 / ((1.0 - x * x) * dp * dp))
        })
        .collect()
}

/// The unit ball inside all `halves`, sliced across `u`.
fn sliced(halves: &[Half], u: [f64; 3]) -> f64 {
    let e = if u[0].abs() < 0.6 { [1.0, 0.0, 0.0] } else { [0.0, 1.0, 0.0] };
    let v = cross(u, e);
    let g = dot(v, v).sqrt();
    let v = v.map(|x| x / g);
    let w = cross(u, v);
    let mut cuts = vec![-1.0, 1.0];
    for (i, p) in halves.iter().enumerate() {
        if p.h.abs() < 1.0 {
            let c = dot(p.n, u);
            let s = (1.0 - p.h * p.h).sqrt() * (1.0 - c * c).max(0.0).sqrt();
            cuts.push(p.h * c - s);
            cuts.push(p.h * c + s);
        }
        for (j, q) in halves.iter().enumerate().skip(i + 1) {
            let l = cross(p.n, q.n);
            let l2 = dot(l, l);
            if l2 < 1e-24 {
                continue;
            }
            let (a, b) = (cross(q.n, l), cross(l, p.n));
            let at = [0, 1, 2].map(|k| (p.h * a[k] + q.h * b[k]) / l2);
            let m2 = dot(at, at);
            if m2 < 1.0 {
                let t = ((1.0 - m2) / l2).sqrt();
                cuts.push(dot(at, u) - t * dot(l, u));
                cuts.push(dot(at, u) + t * dot(l, u));
            }
            for r in halves.iter().skip(j + 1) {
                let det = dot(l, r.n);
                if det.abs() < 1e-12 {
                    continue;
                }
                let t = (r.h - dot(at, r.n)) / det;
                let x = [0, 1, 2].map(|k| at[k] + t * l[k]);
                if dot(x, x) < 1.0 + 1e-9 {
                    cuts.push(dot(x, u));
                }
            }
        }
    }
    cuts.retain(|z| (-1.0..=1.0).contains(z));
    cuts.sort_by(|a, b| a.partial_cmp(b).unwrap());
    thread_local!(static G: Vec<(f64,f64)> = gauss(40));
    G.with(|g| {
        let mut sum = 0.0;
        for pair in cuts.windows(2) {
            let (lo, hi) = (pair[0], pair[1]);
            if hi - lo < 1e-15 {
                continue;
            }
            for &(x, wt) in g {
                // z = lo + (hi−lo)·sin²θ, θ in (0, π/2), which smooths the roots
                let th = FRAC_PI_2 * 0.5 * (x + 1.0);
                let z = lo + (hi - lo) * th.sin().powi(2);
                let dz = (hi - lo) * 2.0 * th.sin() * th.cos() * FRAC_PI_2 * 0.5;
                let r = ((1.0 - z) * (1.0 + z)).max(0.0).sqrt();
                let lines: Vec<_> = halves
                    .iter()
                    .map(|p| (dot(p.n, v), dot(p.n, w), p.h - z * dot(p.n, u)))
                    .collect();
                sum += wt * dz * disc_area(r, &lines);
            }
        }
        sum
    })
}

/// Volume and an error estimate, by three slicings (the median of them).
fn ball_in(halves: &[Half]) -> (f64, f64) {
    let us = [[0.48, 0.64, 0.6], [-0.6, 0.48, 0.64], [0.64, -0.6, 0.48]];
    let mut v: Vec<f64> = us.iter().map(|&u| sliced(halves, u)).collect();
    v.sort_by(|a, b| a.partial_cmp(b).unwrap());
    (v[1], (v[1] - v[0]).min(v[2] - v[1]))
}

// ---------------------------------------------------------------- bodies
/// A brick by its middle, its orthonormal frame and its half sides.
#[derive(Clone, Copy, Debug)]
struct Box3 {
    mid: Vec3<f64>,
    frame: [Vec3<f64>; 3],
    half: [f64; 3],
}
impl Box3 {
    fn volume(&self) -> f64 {
        8.0 * self.half[0] * self.half[1] * self.half[2]
    }
    fn halves(&self, (a, c): (f64, f64)) -> Vec<Half> {
        let mut out = Vec::new();
        for k in 0..3 {
            for s in [-1.0, 1.0] {
                let n = self.frame[k] * s;
                let d = n.dot(self.mid) + self.half[k];
                let m = [n.x * a, n.y * c, n.z * a];
                let g = dot(m, m).sqrt();
                out.push(Half { n: m.map(|x| x / g), h: d / g });
            }
        }
        out
    }
    fn body(&self) -> AtRestBody<f64> {
        let [x, y, z] = self.half;
        let b = brick::<f64>((-x, x), (-y, y), (-z, z), tol());
        let m = Mat3::from_cols(self.frame[0], self.frame[1], self.frame[2]);
        let r = geom_core::test_support::rigid(&Affine3::from_parts(m, self.mid), tol());
        finished("box", topo::transform_rigid(&b, &r).unwrap(), tol())
    }
}
fn frame_on(n: Vec3<f64>, d: &mut Draws) -> [Vec3<f64>; 3] {
    let y = n.cross(d.way()).normalize();
    [n, y, n.cross(y)]
}
/// The box whose low face is on the plane `n·x = off`, `high` deep along n.
fn past((a, c): (f64, f64), n: Vec3<f64>, off: f64, high: f64, d: &mut Draws) -> Box3 {
    let far = 3.0 * a.max(c);
    Box3 { mid: n * (off + 0.5 * high), frame: frame_on(n, d), half: [0.5 * high, far, far] }
}
fn support((a, c): (f64, f64), n: Vec3<f64>) -> f64 {
    (n.x * a).hypot(n.z * a).hypot(n.y * c)
}
/// The body's unit normal and offset of the ball's plane `m·u = h`.
fn from_ball((a, c): (f64, f64), m: Vec3<f64>, h: f64) -> (Vec3<f64>, f64) {
    let n = Vec3::new(m.x / a, m.y / c, m.z / a);
    let g = n.norm();
    (n / g, h / g)
}

#[derive(Clone, Copy, PartialEq, Debug)]
enum Keep {
    Out,
    In,
}
/// What is left of the ball after `steps`, inside `with`.
fn left(steps: &[(Vec<Half>, Keep)], with: &[Half]) -> (f64, f64) {
    match steps.split_last() {
        None => ball_in(with),
        Some(((p, keep), before)) => {
            let mut both = with.to_vec();
            both.extend(p);
            let (i, ei) = left(before, &both);
            match keep {
                Keep::In => (i, ei),
                Keep::Out => {
                    let (w, ew) = left(before, with);
                    (w - i, ew + ei)
                }
            }
        }
    }
}

fn short(e: &BooleanError) -> String {
    let s = format!("{e:?}");
    let mut words: Vec<&str> = s
        .split(|c: char| !(c.is_alphanumeric() || c == '_'))
        .filter(|w| w.len() > 4 && w.chars().next().unwrap().is_uppercase())
        .filter(|w| !w.starts_with("Point3") && !w.starts_with("Interval"))
        .collect();
    words.dedup();
    words.truncate(7);
    words.join("/")
}

#[derive(Default)]
struct Tally {
    poses: usize,
    right: usize,
    wrong: usize,
    empty: usize,
    unrest: usize,
    unmeasured: usize,
    panics: usize,
    refused: BTreeMap<String, usize>,
    poses_refused: usize,
}

type Op = fn(&AtRestBody<f64>, &AtRestBody<f64>, Tol) -> Result<BooleanResult<f64>, BooleanError>;

fn run(
    t: &mut Tally,
    at: &str,
    radii @ (a, c): (f64, f64),
    chain: &[(Box3, Keep)],
    turn: Option<Affine3<f64>>,
    verbose: bool,
) -> bool {
    let unit = a * a * c;
    let whole = spheroid_zone::<f64>(radii, (-FRAC_PI_2, FRAC_PI_2), Revolution::Full, tol());
    let mut e = finished("egg", whole, tol());
    let place = |b: AtRestBody<f64>| match &turn {
        None => b,
        Some(m) => {
            let r = geom_core::test_support::rigid(m, tol());
            finished("moved", topo::transform_rigid(&b, &r).unwrap(), tol())
        }
    };
    e = place(e);
    let mut steps: Vec<(Vec<Half>, Keep)> = Vec::new();
    let mut clean = true;
    for (i, (b, keep)) in chain.iter().enumerate() {
        let (body, halves) = (place(b.body()), b.halves(radii));
        let (ve, ee) = left(&steps, &[]);
        let (vs, es) = left(&steps, &halves);
        let (ve, vs, err) = (ve * unit, vs * unit, (ee + es) * unit);
        let vb = b.volume();
        let mut next = None;
        for (name, op, x, y, want) in [
            ("cup", topo::union as Op, &e, &body, ve + vb - vs),
            ("e-b", topo::subtract as Op, &e, &body, ve - vs),
            ("b-e", topo::subtract as Op, &body, &e, vb - vs),
            ("cap", topo::intersect as Op, &e, &body, vs),
        ] {
            t.poses += 1;
            let parts = if name == "e-b" || name == "cap" { 5.0 * unit } else { 5.0 * unit + vb };
            let got = catch_unwind(AssertUnwindSafe(|| op(x, y, tol())));
            let tag = format!("{at} step {i} {name}");
            match got {
                Err(_) => {
                    t.panics += 1;
                    println!("PANIC {tag}");
                }
                Ok(Err(er)) => {
                    clean = false;
                    *t.refused.entry(short(&er)).or_default() += 1;
                    if verbose {
                        let s = format!("{er:?}");
                        println!("REFUSED {tag}: {}", &s.chars().take(420).collect::<String>());
                    }
                }
                Ok(Ok(made)) => {
                    let (vol, pad) = match made.body() {
                        None => {
                            t.empty += 1;
                            (0.0, 0.0)
                        }
                        Some(m) => {
                            let bare: &topo::Body<f64> = &m.body;
                            if let Err(f) = topo::validate_geometric(bare, tol()) {
                                t.unrest += 1;
                                println!("UNREST {tag}: {:?}", f.first());
                                continue;
                            }
                            let res = topo::test_support::pinned_resolution(tol());
                            match topo::mass_properties(&m.body, tol(), res) {
                                Ok(r) => {
                                    let r = r.enclosure;
                                    if (name == "e-b" && *keep == Keep::Out)
                                        || (name == "cap" && *keep == Keep::In)
                                    {
                                        next = Some(m.body.clone());
                                    }
                                    (r.volume, r.volume_pad)
                                }
                                Err(f) => {
                                    t.unmeasured += 1;
                                    println!("UNMEASURED {tag}: {f:?}");
                                    continue;
                                }
                            }
                        }
                    };
                    let slack = pad + 2e-13 * parts + 2.0 * err;
                    if (vol - want).abs() <= slack {
                        t.right += 1;
                    } else {
                        t.wrong += 1;
                        println!(
                            "WRONG {tag}: {vol:e} want {want:e} off {:e} pad {pad:e} oracle {err:e} unit {unit:e}",
                            vol - want
                        );
                    }
                }
            }
        }
        steps.push((halves, *keep));
        match next {
            Some(n) => e = n,
            None => break,
        }
    }
    if !clean {
        t.poses_refused += 1;
    }
    clean
}

fn plane_for(family: &str, d: &mut Draws, radii: (f64, f64)) -> (Vec3<f64>, f64) {
    match family {
        // any direction, any height
        "half" => {
            let n = d.way();
            (n, d.between(-0.98, 0.98) * support(radii, n))
        }
        // drawn on the ball
        "ball" => {
            let m = d.way();
            from_ball(radii, m, d.between(-0.98, 0.98))
        }
        // near tangent: 1 − |h| from 1e-8 to 1e-1
        "tangent" => {
            let m = d.way();
            let h = d.sign() * (1.0 - d.exp10(-8.0, -1.0));
            from_ball(radii, m, h)
        }
        // a section that passes a pole at 1e-9 .. 1e-1, in any direction
        "pole" => {
            let m = d.way();
            let pole = d.sign();
            let off = d.sign() * d.exp10(-9.0, -1.0);
            from_ball(radii, m, (m.y * pole + off).clamp(-0.98, 0.98))
        }
        // a section that nearly touches the seam's plane (z = 0, x > 0)
        "seam" => {
            let th = d.between(0.1, 1.4);
            let r = th - d.sign() * d.exp10(-9.0, -1.0);
            let about = d.between(0.0, 2.0 * PI);
            let (s, c) = about.sin_cos();
            let m = Vec3::new(th.cos() * c, th.cos() * s, d.sign() * th.sin());
            from_ball(radii, m, r.cos())
        }
        // nearly square to the axis
        "lean" => {
            let t = d.exp10(-10.0, -1.0);
            let (s, c) = d.between(0.0, 2.0 * PI).sin_cos();
            let n = Vec3::new(t.sin() * c, t.cos() * d.sign(), t.sin() * s);
            (n, d.between(-0.95, 0.95) * support(radii, n))
        }
        // nearly holding the axis's direction
        "along" => {
            let t = FRAC_PI_2 - d.sign() * d.exp10(-10.0, -1.0);
            let (s, c) = d.between(0.0, 2.0 * PI).sin_cos();
            let n = Vec3::new(t.sin() * c, t.cos(), t.sin() * s);
            (n, d.between(-0.95, 0.95) * support(radii, n))
        }
        _ => panic!("no family {family}"),
    }
}

fn main() {
    let args: Vec<String> = std::env::args().collect();
    let family = args[1].as_str();
    let (from, count): (u64, u64) = (args[2].parse().unwrap(), args[3].parse().unwrap());
    let fixed = args.get(4).filter(|s| s.contains(',')).map(|s| {
        let (a, c) = s.split_once(',').unwrap();
        (a.parse::<f64>().unwrap(), c.parse::<f64>().unwrap())
    });
    let verbose = args.iter().any(|a| a == "-v");
    let twin = args.iter().any(|a| a == "-t");
    std::panic::set_hook(Box::new(|i| eprintln!("panic: {i}")));
    let mut t = Tally::default();
    let mut ball = Tally::default();
    for seed in from..from + count {
        let mut d = Draws(seed.wrapping_mul(0x1234_5678_9ABC_DEF1) ^ 0x55);
        let drawn = {
            let q = d.exp10(-2.0, 2.0);
            let s = d.exp10(-1.0, 1.0);
            if q > 1.0 { (s, (s * q).min(100.0)) } else { ((s / q).min(100.0), s) }
        };
        let radii = fixed.unwrap_or(drawn);
        let (a, c) = radii;
        let turn = (d.unit() < 0.3).then(|| {
            Affine3::translation(Vec3::new(0.7, -3.1, 0.4) * d.between(-1.0, 1.0))
                * Affine3::rotation_about_axis(Point3::origin(), d.way(), d.between(-3.0, 3.0))
        });
        let far = 3.0 * a.max(c);
        let keep = |d: &mut Draws| if d.unit() < 0.5 { Keep::Out } else { Keep::In };
        let mut chain: Vec<(Box3, Keep)> = Vec::new();
        let mut planes = Vec::new();
        match family {
            "slab" => {
                let m = d.way();
                let (h0, h1) = (d.between(-0.95, 0.95), d.between(-0.95, 0.95));
                let (n, lo) = from_ball(radii, m, h0.min(h1));
                let (_, hi) = from_ball(radii, m, h0.max(h1));
                chain.push((past(radii, n, lo, (hi - lo).max(1e-3 * a.min(c)), &mut d), Keep::In));
            }
            "brick" | "twobricks" => {
                for _ in 0..if family == "brick" { 1 } else { 2 } {
                    let x = d.way();
                    let frame = frame_on(x, &mut d);
                    let mid = d.way() * d.between(0.0, 1.1);
                    let mid = Vec3::new(mid.x * a, mid.y * c, mid.z * a);
                    let half = frame.map(|w| {
                        let reach = 1.0 / (w.x / a).hypot(w.z / a).hypot(w.y / c);
                        reach * d.between(0.08, 1.3)
                    });
                    chain.push((Box3 { mid, frame, half }, keep(&mut d)));
                }
            }
            // three planes one after the other, each drawn on the ball
            "chain" => {
                for _ in 0..3 {
                    let (n, off) = plane_for("ball", &mut d, radii);
                    chain.push((past(radii, n, off * 0.8, far, &mut d), keep(&mut d)));
                }
            }
            // tunnels right through, then planes whose sections are loops
            "holes" => {
                for _ in 0..2 {
                    let x = d.way();
                    let frame = frame_on(x, &mut d);
                    let mid = d.way() * d.between(0.0, 0.6);
                    let mid = Vec3::new(mid.x * a, mid.y * c, mid.z * a);
                    let mut half = frame.map(|w| {
                        let reach = 1.0 / (w.x / a).hypot(w.z / a).hypot(w.y / c);
                        reach * d.between(0.03, 0.12)
                    });
                    half[0] = far;
                    chain.push((Box3 { mid, frame, half }, Keep::Out));
                }
                for _ in 0..2 {
                    let (n, off) = plane_for("ball", &mut d, radii);
                    chain.push((past(radii, n, off, far, &mut d), keep(&mut d)));
                }
            }
            // a blind hole, its mouth inside the section of the plane that follows
            "mouth" => {
                let m = loop {
                    let m = d.way();
                    if m.y.abs() < 0.6 { break m; }
                };
                let h = d.between(0.8, 0.95);
                let rho = (1.0 - h * h).sqrt();
                let e1 = m.cross(Vec3::new(0.0, 1.0, 0.0)).normalize();
                let e2 = m.cross(e1);
                // the hole's middle, a share of the section's radius from its own
                let (s, c0) = d.between(0.0, 2.0 * PI).sin_cos();
                let r = rho * d.between(0.0, 0.5);
                let p = (m + e1 * (r * c0) + e2 * (r * s)).normalize();
                let ball = |v: Vec3<f64>| Vec3::new(v.x * a, v.y * c, v.z * a);
                let x = ball(p).normalize();
                let frame = frame_on(x, &mut d);
                let image = |v: Vec3<f64>| Vec3::new(v.x / a, v.y / c, v.z / a).norm();
                let w = rho * d.between(0.05, 0.2);
                let deep = ball(p).norm();
                let half = [0.75 * deep, w / image(frame[1]), w / image(frame[2])];
                // from half-way out to past the wall
                chain.push((Box3 { mid: ball(p) * 1.25, frame, half }, Keep::Out));
                let (n, off) = from_ball(radii, m, h);
                chain.push((past(radii, n, off, far, &mut d), Keep::Out));
            }
            f => {
                let (n, off) = plane_for(f, &mut d, radii);
                planes.push((n, off));
                chain.push((past(radii, n, off, far, &mut d), Keep::In));
            }
        }
        let at = format!("{family} {seed} ({a:.4},{c:.4}){}", if turn.is_some() { " moved" } else { "" });
        let clean = run(&mut t, &at, radii, &chain, turn.clone(), verbose);
        if twin && !planes.is_empty() {
            // the same planes' images on a ball of the lesser radius
            let m = a.min(c);
            let (n, off) = planes[0];
            let g = support(radii, n);
            let image = Vec3::new(n.x * a, n.y * c, n.z * a) / g;
            let chain = [(past((m, m), image, off / g * m, 3.0 * m, &mut d), Keep::In)];
            let b = run(&mut ball, &format!("TWIN {at}"), (m, m), &chain, None, false);
            if b && !clean {
                println!("ONLY-SPHEROID refuses {at}: n {n:?} ball-height {}", off / g);
            }
        }
        if verbose && !clean {
            println!("  pose {at}: {chain:?}");
        }
    }
    for (name, t) in [("spheroid", &t), ("twin ball", &ball)] {
        if t.poses == 0 {
            continue;
        }
        let refused: usize = t.refused.values().sum();
        println!(
            "{name} {family} {from}+{count} eps {:e}: asked {} right {} (empty {}) WRONG {} unrest {} unmeasured {} panics {} refused {} in {} chains",
            tol().eps(), t.poses, t.right, t.empty, t.wrong, t.unrest, t.unmeasured, t.panics, refused, t.poses_refused
        );
        for (k, n) in &t.refused {
            println!("   {n:4} {k}");
        }
    }
}
