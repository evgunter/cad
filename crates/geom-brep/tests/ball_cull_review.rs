//! Review probes of the ball cull, the two planes' screen and the window's
//! one answer: each conic × surface and conic × conic draw is read at `f64`,
//! and over a box, against members of it. `RV_DUMP=<file>` writes the `f64`
//! answers, one a line, to be compared between two heads.
#![allow(
    clippy::unwrap_used,
    clippy::panic,
    clippy::print_stdout,
    clippy::expect_used
)]

use core::f64::consts::{PI, TAU};
use std::collections::BTreeMap;
use std::fmt::Write as _;

use geom::{Curve3, StoresFoot, Surface};
use geom_core::{Band, Interval, Point3, Real, Size, Tol, Vec3};
use test_utils::fuzz::Rng;

use geom_brep::curve_pair::Span;

fn band() -> Band {
    Band::linear(Tol::witness()).unwrap()
}
fn env(name: &str, or: u64) -> u64 {
    std::env::var(name)
        .ok()
        .and_then(|s| s.parse().ok())
        .unwrap_or(or)
}
fn unit(r: &mut Rng) -> Vec3<f64> {
    loop {
        let v = Vec3::new(r.range(-1.0, 1.0), r.range(-1.0, 1.0), r.range(-1.0, 1.0));
        if v.norm() > 0.1 && v.norm() < 1.0 {
            return v.normalize();
        }
    }
}
fn lift<T: Real>(v: Vec3<f64>) -> Vec3<T> {
    Vec3::new(T::from_f64(v.x), T::from_f64(v.y), T::from_f64(v.z))
}
fn pt<T: Real>(v: Vec3<f64>) -> Point3<T> {
    Point3::new(T::from_f64(v.x), T::from_f64(v.y), T::from_f64(v.z))
}

/// A conic: centre, normal, reference, semi-axes (`None`, a circle), span.
#[derive(Clone, Copy, Debug)]
struct Arc {
    c: Vec3<f64>,
    n: Vec3<f64>,
    u: Vec3<f64>,
    a: f64,
    b: Option<f64>,
    span: (f64, f64),
}
/// What the box's parameter `d` moves.
#[derive(Clone, Copy, Debug)]
enum Moves {
    Conic(Vec3<f64>),
    Size,
}
fn arc<T: StoresFoot>(k: &Arc, m: Moves, d: T) -> Curve3<T> {
    let (c, a) = match m {
        Moves::Conic(w) => (pt::<T>(k.c) + lift::<T>(w) * d, T::from_f64(k.a)),
        Moves::Size => (pt(k.c), T::from_f64(k.a) + d),
    };
    match k.b {
        None => Curve3::circle(c, lift(k.n), Size::fixture(a), lift(k.u)),
        Some(b) => Curve3::Ellipse(geom::Ellipse::new(
            geom::Frame::new(c, lift(k.n), lift(k.u)),
            Size::fixture(a),
            Size::fixture(T::from_f64(b)),
        )),
    }
}
#[derive(Clone, Copy, Debug)]
struct Face {
    kind: usize,
    o: Vec3<f64>,
    n: Vec3<f64>,
    u: Vec3<f64>,
    r: f64,
    small: f64,
}
fn face<T: geom_core::Decide>(f: &Face) -> Surface<T> {
    let frame = geom::Frame::new(pt::<T>(f.o), lift(f.n), lift(f.u));
    let k = T::from_f64;
    let tol = Tol::witness();
    match f.kind {
        0 => Surface::Sphere {
            frame,
            radius: geom::Radius::fixture(k(f.r), tol),
        },
        1 => Surface::Cylinder {
            frame,
            radius: geom::Radius::fixture(k(f.r), tol),
        },
        2 => Surface::Cone {
            frame,
            half_angle: geom::HalfAngle::fixture(k(f.r)),
        },
        _ => Surface::Torus {
            frame,
            ring: geom::RingTorus::fixture(k(f.r), k(f.small), tol),
        },
    }
}

type Rec = (Vec<String>, Vec<String>);
fn recorded<R>(work: impl FnOnce() -> R) -> (R, Rec) {
    let bracket = geom_core::k_stats::Bracket::open();
    let out = work();
    let r = bracket.finish();
    let v = r
        .verdicts
        .iter()
        .map(|v| format!("{}:{:?}:{:?}", v.predicate, v.sign, v.role));
    let e = r.escalations.iter().map(|e| e.predicate().to_string());
    (out, (v.collect(), e.collect()))
}
/// The answer's class: the pose, its meetings' count; a refusal's, its found.
fn crossed<T: geom_brep::ScalarLanes + StoresFoot>(
    k: &Arc,
    f: &Face,
    m: Moves,
    d: T,
) -> (String, Rec, String) {
    let (c, s) = (arc(k, m, d), face::<T>(f));
    let span = Span::new(&c, (T::from_f64(k.span.0), T::from_f64(k.span.1)));
    let (read, rec) = recorded(|| geom_brep::curve_face::cross(&span, &s, band()));
    use geom_brep::curve_face::Pose;
    let class = match &read {
        Ok(x) => format!(
            "{} {}",
            match x.pose {
                Pose::Lies(_) => "lies",
                // One answer by the pose's contract.
                Pose::Apart => "none",
                Pose::Isolated(_) if x.meetings.is_empty() => "none",
                Pose::Tangent(_) => "tangent",
                Pose::Through(_) => "through",
                Pose::Isolated(_) => "isolated",
            },
            x.meetings.len()
        ),
        Err(r) => format!("refused {}", r.found.len()),
    };
    (class, rec, format!("{read:?}"))
}
fn met<T: StoresFoot>(a: &Arc, b: &Arc, m: Moves, d: T) -> (String, Rec, String) {
    let (ca, cb) = (
        arc(a, m, d),
        arc(b, Moves::Conic(Vec3::new(0.0, 0.0, 0.0)), T::from_f64(0.0)),
    );
    let k = T::from_f64;
    let sa = Span::new(&ca, (k(a.span.0), k(a.span.1)));
    let sb = Span::new(&cb, (k(b.span.0), k(b.span.1)));
    let (read, rec) = recorded(|| geom_brep::curve_pair::meet(&sa, &sb, band()));
    let class = match &read {
        Ok(x) => format!("met {} {}", x.points.len(), x.shares_a_run()),
        Err(_) => "refused".to_string(),
    };
    (class, rec, format!("{read:?}"))
}

/// A gap near the band: zero, within ε, about Kε and past it, or far.
fn gap(r: &mut Rng) -> f64 {
    let e = band().escalate();
    let s = if r.unit() < 0.5 { 1.0 } else { -1.0 };
    s * match (r.unit() * 6.0) as usize {
        0 => 0.0,
        1 => r.range(0.0, 0.15) * e,
        2 => r.range(0.1, 1.2) * e,
        3 => r.range(0.9, 4.0) * e,
        4 => r.log_uniform(4.0, 1e4) * e,
        _ => r.log_uniform(1e-5, 1e-1),
    }
}
fn span(r: &mut Rng) -> (f64, f64) {
    if r.unit() < 0.4 {
        return (-PI, PI);
    }
    let lo = r.range(-PI, PI);
    (lo, lo + r.range(0.05, TAU))
}
fn width(r: &mut Rng) -> f64 {
    r.log_uniform(1e-4, 1e4) * band().escalate()
}

fn face_draw(r: &mut Rng, case: usize) -> (Arc, Face, Moves) {
    let e = band().zero();
    let kind = case % 4;
    let n = unit(r);
    let (u, v) = n.orthonormal_basis();
    let phi = r.range(-PI, PI);
    let (u, v) = (u * phi.cos() + v * phi.sin(), v * phi.cos() - u * phi.sin());
    let o = unit(r)
        * if r.unit() < 0.3 {
            0.0
        } else {
            r.log_uniform(0.1, 50.0)
        };
    let size = |r: &mut Rng| {
        if r.unit() < 0.25 {
            r.log_uniform(20.0 * e, 1e-4)
        } else {
            r.log_uniform(1e-3, 1e3)
        }
    };
    let big = if kind == 3 {
        r.log_uniform(1e-2, 1e3)
    } else {
        size(r)
    };
    let f = Face {
        kind,
        o,
        n,
        u,
        r: if kind == 2 { r.range(0.15, 1.4) } else { big },
        small: big * r.range(0.05, 0.9),
    };
    let a = match r.unit() {
        x if x < 0.4 => size(r),
        x if x < 0.7 => big * r.range(0.05, 0.95),
        _ => big,
    };
    let g = gap(r);
    // A point on the surface, its outward normal and the two tangents.
    let along = if kind == 2 {
        a * r.range(0.5, 4.0)
    } else {
        r.range(-2.0, 2.0) * big
    };
    let (p, w, t1, t2) = match kind {
        0 => (o + u * f.r, u, v, n),
        1 => (o + u * f.r + n * along, u, v, n),
        2 => {
            let (s, c) = f.r.sin_cos();
            let gen_ = n * c + u * s;
            (o + gen_ * along, u * c - n * s, v, gen_)
        }
        _ => {
            let psi = r.range(-PI, PI);
            let w = u * psi.cos() + n * psi.sin();
            (
                o + u * f.r + w * f.small,
                w,
                v,
                n * psi.cos() - u * psi.sin(),
            )
        }
    };
    let turn = r.range(-PI, PI);
    let t = if r.unit() < 0.4 {
        if r.unit() < 0.5 { t1 } else { t2 }
    } else {
        t1 * turn.cos() + t2 * turn.sin()
    };
    let mut dir = w;
    let (c, nn, uu, a) = match (r.unit() * 8.0) as usize {
        // Beside it outside, plane through the normal: touches from outside.
        0 | 1 => (p + w * (a + g), t, w * -1.0, a),
        // Inside: touches from inside, or crosses.
        2 => (p - w * (a + g), t, w, a),
        // A circle on it: great, rim or tube circle, moved off by the gap.
        3 | 4 => match kind {
            0 => (o + w * g, t, w, f.r),
            1 => (o + n * along, n, u, (f.r + g).max(f.r * 0.1)),
            2 => {
                dir = n;
                (
                    o + n * (along * f.r.cos() + g),
                    n,
                    u,
                    along.abs().max(1e-6) * f.r.sin(),
                )
            }
            _ if r.unit() < 0.5 => (o + u * (f.r + g), v, u, f.small),
            _ => {
                let psi = r.range(-PI, PI);
                dir = n;
                (
                    o + n * (f.small * psi.sin() + g),
                    n,
                    u,
                    f.r + f.small * psi.cos(),
                )
            }
        },
        // In the tangent plane, touching at its own rim.
        5 => (p + w * g + t1 * a, w, t1 * -1.0, a),
        // Through the axis' point (a cone's apex), or across it at large.
        6 if kind == 2 => (o + t * (a + g), unit(r), t * -1.0, a),
        6 => (p + unit(r) * a * r.range(0.0, 1.5), unit(r), t, a),
        // Tilted, crossing at p.
        _ => {
            let m = unit(r);
            let q = m.orthonormal_basis().0;
            (p + q * a + w * g, m, q * -1.0, a)
        }
    };
    let uu = (uu - nn * uu.dot(nn)).normalize();
    let spun = r.range(-PI, PI);
    let uu = if r.unit() < 0.5 {
        uu
    } else {
        uu * spun.cos() + nn.cross(uu) * spun.sin()
    };
    let b = (r.unit() < 0.3).then(|| a * r.range(0.2, 0.999));
    let m = match r.unit() {
        x if x < 0.6 => Moves::Conic(dir),
        x if x < 0.8 => Moves::Conic(unit(r)),
        _ => Moves::Size,
    };
    (
        Arc {
            c,
            n: nn,
            u: uu,
            a,
            b,
            span: span(r),
        },
        f,
        m,
    )
}

/// Two conics that share a point, or stand a gap apart there, their spans
/// ending at it or running through it.
fn pair_draw(r: &mut Rng) -> (Arc, Arc, Moves) {
    let p = unit(r) * r.log_uniform(0.01, 50.0);
    let na = unit(r);
    let (ua, _) = na.orthonormal_basis();
    let ta = na.cross(ua);
    // `b`'s tangent at the point: across `a`, along it, or shallow to it.
    let lean = match (r.unit() * 4.0) as usize {
        0 => PI / 2.0,
        1 => 0.0,
        2 => r.log_uniform(1e-8, 1e-1),
        _ => r.range(0.0, PI),
    };
    let tilt = match (r.unit() * 4.0) as usize {
        0 => PI / 2.0,
        1 => r.log_uniform(1e-8, 1e-1),
        _ => r.range(0.0, PI),
    };
    let ub = ua * lean.cos() + (ta * lean.sin());
    let ub = if r.unit() < 0.5 { ub } else { unit(r) };
    let perp = (na - ub * na.dot(ub)).normalize();
    let nb = perp * tilt.cos() + ub.cross(perp) * tilt.sin();
    let (a, b) = (
        r.log_uniform(1e-3, 1e3),
        if r.unit() < 0.3 {
            0.0
        } else {
            r.log_uniform(1e-2, 1e2)
        },
    );
    let b = if b == 0.0 { a } else { b };
    let g = gap(r);
    let off = match (r.unit() * 3.0) as usize {
        0 => na,
        1 => ua,
        _ => unit(r),
    };
    let ends = |r: &mut Rng| match (r.unit() * 4.0) as usize {
        0 => (0.0, r.range(0.05, PI)),
        1 => (-r.range(0.05, PI), 0.0),
        2 => (-PI, PI),
        _ => (-r.range(0.02, 3.0), r.range(0.02, 3.0)),
    };
    let (sa, sb) = (ends(r), ends(r));
    let e = |r: &mut Rng, x: f64| (r.unit() < 0.25).then(|| x * r.range(0.2, 0.999));
    let (ea, eb) = (e(r, a), e(r, b));
    let m = match r.unit() {
        x if x < 0.4 => Moves::Conic(off),
        x if x < 0.8 => Moves::Conic(unit(r)),
        _ => Moves::Size,
    };
    (
        Arc {
            c: p - ua * a + off * g,
            n: na,
            u: ua,
            a,
            b: ea,
            span: sa,
        },
        Arc {
            c: p - ub * b,
            n: nb,
            u: ub,
            a: b,
            b: eb,
            span: sb,
        },
        m,
    )
}

/// Reads one draw at `d`.
struct Reads<'a> {
    at: &'a dyn Fn(f64) -> (String, Rec, String),
    over: &'a dyn Fn(Interval) -> (String, Rec, String),
}

#[derive(Default)]
struct Tally {
    n: BTreeMap<String, usize>,
    shown: BTreeMap<String, usize>,
}
impl Tally {
    fn add(&mut self, k: &str, what: impl FnOnce() -> String) {
        *self.n.entry(k.into()).or_default() += 1;
        let s = self.shown.entry(k.into()).or_default();
        if *s < 6 && k.contains("BAD") {
            *s += 1;
            println!("## {k}\n{}", what());
        }
    }
}

fn differ(a: &Rec, b: &Rec) -> String {
    let i = a.0.iter().zip(&b.0).take_while(|(x, y)| x == y).count();
    format!(
        "at {i}: box {:?} member {:?}, open {:?}",
        a.0.get(i),
        b.0.get(i),
        b.1
    )
}

fn run(
    name: &str,
    count: u64,
    draw: &dyn Fn(&mut Rng, usize, &mut dyn FnMut(&str, f64, Reads<'_>)),
) -> Tally {
    let seed = env("RV_SEED", 1);
    let mut rng = Rng::from_seed(seed ^ 0x5eed);
    let mut dump = String::new();
    let mut status = String::new();
    let dumping = std::env::var("RV_DUMP").ok();
    let mut t = Tally::default();
    for case in 0..usize::try_from(count).unwrap() {
        // One generator a case, so that a case replays alone.
        let mut sub = Rng::from_seed(rng.next_u64());
        let (w, shift) = (width(&mut sub), sub.range(-1.0, 1.0));
        let inner = [sub.unit(), sub.unit()];
        draw(&mut sub, case, &mut |what, size, reads| {
            let scale = std::env::var("RV_SCALE")
                .ok()
                .and_then(|s| s.parse::<f64>().ok())
                .unwrap_or(1.0);
            let w = w.min(size * 0.1) * scale;
            let shift = shift * w;
            if dumping.is_some() {
                writeln!(dump, "{case} {what} => {}", (reads.at)(0.0).2).unwrap();
                return;
            }
            let (lo, hi) = (shift - w / 2.0, shift + w / 2.0);
            let (class, rec, full) = (reads.over)(Interval::from_bounds(lo, hi));
            t.add(
                &format!(
                    "{} box {}",
                    what,
                    if rec.1.is_empty() { "closed" } else { "open" }
                ),
                String::new,
            );
            let only = env("RV_CASE", u64::MAX);
            if only == case as u64 {
                println!("BOX {class}\n  {}\n  open {:?}", rec.0.join("\n  "), rec.1);
                let (c, r, _) = (reads.at)(shift);
                println!("MEMBER {c}\n  {}\n  open {:?}", r.0.join("\n  "), r.1);
            }
            let skip = std::env::var("RV_IGNORE").unwrap_or_else(|_| "nothing at all".into());
            if rec.1.iter().any(|e| !e.contains(&skip)) {
                status.push_str(&format!("{case} {what} open {class}\n"));
                return;
            }
            let before =
                t.n.iter()
                    .filter(|(k, _)| k.contains("BAD"))
                    .map(|(_, n)| n)
                    .sum::<usize>();
            t.add(&format!("{what} closed {class}"), String::new);
            for d in [lo, hi, shift, lo + w * inner[0], lo + w * inner[1]] {
                let (c1, r1, f1) = (reads.at)(d);
                if c1 != class {
                    let own = if r1.1.is_empty() {
                        ""
                    } else {
                        " (open itself)"
                    };
                    t.add(&format!("BAD answer {what}: box {class}, member {c1}{own}"), || format!("seed {seed} case {case} box ({lo:e},{hi:e}) d {d:e} {}\n box {}\n mem {}", differ(&rec, &r1), &full[..full.len().min(500)], &f1[..f1.len().min(500)]));
                } else if r1.0 != rec.0 || r1.1.iter().any(|e| !e.contains(&skip)) {
                    let i = r1.0.iter().zip(&rec.0).take_while(|(x, y)| x == y).count();
                    let k = format!(
                        "BAD record {what} {class}: {:?} / {:?} open {:?}",
                        rec.0.get(i),
                        r1.0.get(i),
                        r1.1.first()
                    );
                    t.add(&k, || {
                        format!(
                            "seed {seed} case {case} box ({lo:e},{hi:e}) d {d:e} {}",
                            differ(&rec, &r1)
                        )
                    });
                }
            }
            let after =
                t.n.iter()
                    .filter(|(k, _)| k.contains("BAD"))
                    .map(|(_, n)| n)
                    .sum::<usize>();
            status.push_str(&format!(
                "{case} {what} {} {class}\n",
                if after > before { "BAD" } else { "good" }
            ));
        });
    }
    if let Ok(path) = std::env::var("RV_STATUS") {
        std::fs::write(format!("{path}.{name}.{seed}"), &status).unwrap();
    }
    if let Some(path) = dumping {
        std::fs::write(format!("{path}.{name}.{seed}"), dump).unwrap();
    }
    for (k, n) in &t.n {
        println!("{name} | {n:7} | {k}");
    }
    t
}
impl Tally {
    fn none(&self, bad: impl Fn(&str) -> bool) {
        let left: Vec<_> = self
            .n
            .iter()
            .filter(|(k, _)| k.contains("BAD") && bad(k))
            .collect();
        assert!(left.is_empty(), "{left:#?}");
    }
}

#[test]
fn rv_faces() {
    let t = run("faces", env("RV_COUNT", 2000), &|r, case, read| {
        let (k, f, m) = face_draw(r, case);
        let what = ["sphere", "wall", "cone", "torus"][f.kind];
        read(
            what,
            k.a.min(k.b.unwrap_or(k.a)),
            Reads {
                at: &|d| crossed(&k, &f, m, d),
                over: &|d| crossed(&k, &f, m, d),
            },
        );
    });
    t.none(|_| true);
}
#[test]
fn rv_pairs() {
    let t = run("pairs", env("RV_COUNT", 2000), &|r, _, read| {
        let (a, b, m) = pair_draw(r);
        read(
            "pair",
            a.a.min(b.a),
            Reads {
                at: &|d| met(&a, &b, m, d),
                over: &|d| met(&a, &b, m, d),
            },
        );
    });
    // The records part by the choice of the conic read across (F33) and by a
    // road not taken (`SpanClear`), neither this change's; a member open at
    // `f64` where its box is not is the span ends' reading (`SpanRead::On`).
    t.none(|k| (k.contains("BAD answer") && !k.contains("open itself")) || k.contains("HoldsOnly"));
}

/// **The rim and the meridian of the shipped row, in a drawn frame**: a unit
/// ball's rim, and half a meridian that ends on it, turned and moved. How many
/// frames leave a box closed whose record is not the member's.
#[test]
fn rv_rotated() {
    run("rotated", env("RV_COUNT", 2000), &|r, _, read| {
        let (n, c, size) = (
            unit(r),
            unit(r) * r.range(0.0, 10.0),
            r.log_uniform(0.1, 10.0),
        );
        let (u, v) = n.orthonormal_basis();
        let phi = r.range(-PI, PI);
        let u = u * phi.cos() + v * phi.sin();
        let rim = Arc {
            c,
            n,
            u,
            a: size,
            b: None,
            span: (0.0, TAU),
        };
        let half = Arc {
            c,
            n: u.cross(n),
            u,
            a: size,
            b: None,
            span: (0.0, PI / 2.0),
        };
        let (a, b, what) = if r.unit() < 0.5 {
            (rim, half, "rim first")
        } else {
            (half, rim, "rim last")
        };
        let m = Moves::Conic(n);
        read(
            what,
            size * 1e-9,
            Reads {
                at: &|d| met(&a, &b, m, d),
                over: &|d| met(&a, &b, m, d),
            },
        );
    });
}

/// **The same pair over a symbolic box**, as the drive reads a leaf.
#[test]
fn rv_rotated_symbolic() {
    use geom_core::sym::{ParamSymbol, with_session_retry};
    use geom_core::{Sym, SymBudget, SymRetry, SymRules};
    let mut r = Rng::from_seed(env("RV_SEED", 1));
    let budget = SymBudget {
        max_terms: 4096,
        max_degree: 128,
    };
    let (mut same, mut parted, mut open) = (0, 0, 0);
    let mut first = String::new();
    for case in 0..env("RV_COUNT", 200) {
        let (n, c) = (unit(&mut r), unit(&mut r) * r.range(0.0, 10.0));
        let u = n.orthonormal_basis().0;
        let phi = r.range(-PI, PI);
        let u = u * phi.cos() + n.cross(u) * phi.sin();
        let rim = Arc {
            c,
            n,
            u,
            a: 1.0,
            b: None,
            span: (0.0, TAU),
        };
        let half = Arc {
            c,
            n: u.cross(n),
            u,
            a: 1.0,
            b: None,
            span: (0.0, PI / 2.0),
        };
        let (a, b) = if case % 2 == 0 {
            (rim, half)
        } else {
            (half, rim)
        };
        let w = 1e-10;
        let point = met::<f64>(&a, &b, Moves::Conic(n), 0.0);
        let over = with_session_retry(budget, SymRules::shipped(), SymRetry::kept_atom(), || {
            let d = Interval::from_bounds(-w, w);
            met::<Sym<Interval>>(
                &a,
                &b,
                Moves::Conic(n),
                Sym::param_over(ParamSymbol::new(1), d, -w, w),
            )
        })
        .0;
        if !over.1.1.is_empty() {
            open += 1;
        } else if over.1.0 == point.1.0 {
            same += 1;
        } else {
            parted += 1;
            if first.is_empty() {
                first = format!(
                    "case {case} n {n:?} u {u:?} c {c:?}: {}",
                    differ(&over.1, &point.1)
                );
            }
        }
    }
    println!("symbolic: {same} alike, {parted} parted with nothing open, {open} open; {first}");
}

/// **A window that holds says `Positive`**: the shipped row's pair, whose
/// window about the found end holds nothing else.
#[test]
fn rv_a_window_that_holds_says_positive() {
    let v = |x, y, z| Vec3::new(x, y, z);
    let rim = Arc {
        c: v(0.0, 0.0, 0.0),
        n: v(0.0, 0.0, 1.0),
        u: v(1.0, 0.0, 0.0),
        a: 1.0,
        b: None,
        span: (0.0, TAU),
    };
    let half = Arc {
        c: v(0.0, 0.0, 0.0),
        n: v(0.0, -1.0, 0.0),
        u: v(1.0, 0.0, 0.0),
        a: 1.0,
        b: None,
        span: (0.0, PI / 2.0),
    };
    let (class, rec, _) = met::<f64>(&rim, &half, Moves::Size, 0.0);
    assert_eq!(class, "met 1 false");
    let held: Vec<_> = rec.0.iter().filter(|v| v.contains("HoldsOnly")).collect();
    assert!(
        !held.is_empty() && held.iter().any(|v| v.contains("Positive")),
        "{held:?}"
    );
    assert!(held.iter().all(|v| v.contains("Positive")), "{held:?}");
}

/// What an `f64` answer that stands leaves open, by row.
#[test]
fn rv_what_an_answer_leaves_open() {
    let mut r = Rng::from_seed(env("RV_SEED", 1));
    let mut left: BTreeMap<String, usize> = BTreeMap::new();
    for _ in 0..env("RV_COUNT", 4000) {
        let (a, b, m) = pair_draw(&mut r);
        let (class, rec, _) = met::<f64>(&a, &b, m, 0.0);
        if class != "refused" {
            for e in rec.1 {
                *left.entry(e).or_default() += 1;
            }
        }
    }
    println!("left open: {left:?}");
}
