//! Review probe (never merged): a line against a plane, drawn, each draw
//! written with what the pose and `cross` answer of it, to be compared
//! between two trees. Run with `LINE_POSE_OUT=<file>`.
#![allow(clippy::all, clippy::pedantic, clippy::disallowed_methods, clippy::unwrap_used, clippy::panic)]

use std::fmt::Write as _;

use geom::Curve3;
use geom_core::exact::Dd;
use geom_core::{Band, Interval, Point3, Real as _, Bounds as _, UnitVec3, Vec3};

use super::pose::{Pose, PoseRefusal};
use super::{CrossWhy, OnSpan, cross, pose};
use crate::ScalarLanes;
use crate::curve_pair::Span;

struct Rng(u64);
impl Rng {
    fn next(&mut self) -> u64 {
        self.0 = self.0.wrapping_add(0x9E37_79B9_7F4A_7C15);
        let mut z = self.0;
        z = (z ^ (z >> 30)).wrapping_mul(0xBF58_476D_1CE4_E5B9);
        z = (z ^ (z >> 27)).wrapping_mul(0x94D0_49BB_1331_11EB);
        z ^ (z >> 31)
    }
    fn unit(&mut self) -> f64 {
        (self.next() >> 11) as f64 / (1u64 << 53) as f64
    }
    fn signed(&mut self) -> f64 {
        2.0 * self.unit() - 1.0
    }
    fn pick<const N: usize>(&mut self, of: [f64; N]) -> f64 {
        of[(self.next() % N as u64) as usize]
    }
}

type V = [f64; 3];
fn norm(v: V) -> V {
    let n = (v[0] * v[0] + v[1] * v[1] + v[2] * v[2]).sqrt();
    v.map(|x| x / n)
}
fn crossv(a: V, b: V) -> V {
    [
        a[1] * b[2] - a[2] * b[1],
        a[2] * b[0] - a[0] * b[2],
        a[0] * b[1] - a[1] * b[0],
    ]
}

fn why(w: &CrossWhy) -> String {
    match w {
        CrossWhy::Pose(r) => refusal(r),
        CrossWhy::Method { fault, .. } => {
            let s = format!("{fault:?}");
            format!("M:{}", s.split(['(', ' ', '{']).next().unwrap())
        }
        #[allow(unreachable_patterns)]
        _ => "other".into(),
    }
}
fn refusal(r: &PoseRefusal) -> String {
    match r {
        PoseRefusal::InBand { rung, diag } => {
            format!("InBand:{rung:?}:{}", if diag.terminal_sliver { "T" } else { "s" })
        }
        PoseRefusal::Fault(what) => format!("FAULT:{}", &what[..18].replace(' ', "_")),
        PoseRefusal::KernelLimit(_) => "Limit".into(),
        other => format!("{other:?}").split(['(', ' ', '{']).next().unwrap().into(),
    }
}
fn kind<T: geom_core::Real>(p: &Pose<T>) -> &'static str {
    match p {
        Pose::Lies(_) => "Lies",
        Pose::Apart => "Apart",
        Pose::Isolated(_) => "Isolated",
        _ => "?",
    }
}

/// The answer, whether the log is clean, and the verdicts.
fn answers<T: ScalarLanes>(c: &Curve3<T>, t: (T, T), s: &geom::Surface<T>, b: Band) -> String {
    let span = Span::new(c, t);
    let mut out = String::new();
    let br = geom_core::k_stats::Bracket::open();
    let p = pose(&span, s, b);
    let log = br.finish();
    let said = |log: &geom_core::k_stats::Recorded| {
        log.verdicts
            .iter()
            .map(|v| format!("{:?}{:?}", v.predicate, v.sign))
            .collect::<Vec<_>>()
            .join("+")
            .replace(' ', "")
    };
    let _ = write!(
        out,
        "{} {} {}",
        match &p {
            Ok(p) => kind(p).to_string(),
            Err(u) => refusal(&u.why),
        },
        log.escalations.is_empty() as u8,
        said(&log)
    );
    let br = geom_core::k_stats::Bracket::open();
    let x = cross(&span, s, b);
    let log = br.finish();
    let _ = write!(
        out,
        " {} {} {}",
        match &x {
            Ok(f) => format!(
                "{}{}",
                if matches!(f.pose, Pose::Lies(_)) { "Lies" } else { "Meets" },
                f.meetings
                    .iter()
                    .map(|m| match m.on_span {
                        OnSpan::Inside => ":in",
                        OnSpan::End(_) => ":end",
                        OnSpan::Joined { .. } => ":join",
                    })
                    .collect::<String>()
            ),
            Err(r) => format!(
                "Err:{}:{}",
                r.found.len(),
                r.windows.iter().map(|w| why(&w.why)).collect::<Vec<_>>().join("/")
            ),
        },
        log.escalations.is_empty() as u8,
        said(&log)
    );
    out
}

fn lift<T: ScalarLanes>(v: V) -> Vec3<T> {
    Vec3::new(T::from_f64(v[0]), T::from_f64(v[1]), T::from_f64(v[2]))
}
fn dd(a: V, b: V) -> Dd {
    Dd::of(a[0]) * Dd::of(b[0]) + Dd::of(a[1]) * Dd::of(b[1]) + Dd::of(a[2]) * Dd::of(b[2])
}

#[test]
#[ignore = "review probe: LINE_POSE_OUT=<file>"]
fn draws() {
    let Ok(path) = std::env::var("LINE_POSE_OUT") else { panic!("LINE_POSE_OUT") };
    let n: u64 = std::env::var("LINE_POSE_N").map_or(100_000, |n| n.parse().unwrap());
    let seed: u64 = std::env::var("LINE_POSE_SEED").map_or(1, |n| n.parse().unwrap());
    let ks: &[f64] = if std::env::var("LINE_POSE_NARROW").is_ok() { &[1.05, 1.3, 1.7, 1.99, 2.5] } else { &[10.0] };
    let reach: f64 = std::env::var("LINE_POSE_FAR").map_or(1e3, |n| n.parse().unwrap());
    let mut rng = Rng(seed);
    let mut out = String::new();
    for i in 0..n {
        let eps = rng.pick([1e-9, 1e-6, 1.37e-12]);
        let k = ks[(rng.next() % ks.len() as u64) as usize];
        let (eps, k) = match std::env::var("LINE_POSE_K") {
            Ok(k) => { let k: f64 = k.parse().unwrap(); (geom_core::tolerance::eps_min(k), k) }
            Err(_) => (eps, k),
        };
        let band = Band::new(eps, k * eps).unwrap();
        // The plane: z = 0 at the origin one time in four.
        let flat = rng.next() % 4 == 0;
        let nn = if flat { [0.0, 0.0, 1.0] } else { norm([rng.signed(), rng.signed(), rng.signed() + 1e-3]) };
        let u = norm(crossv(nn, if nn[0].abs() < 0.5 { [1.0, 0.0, 0.0] } else { [0.0, 1.0, 0.0] }));
        let v = crossv(nn, u);
        let po = if flat { [0.0; 3] } else { [0, 1, 2].map(|_| rng.signed() * 10.0) };
        let run = rng.pick([1e-3, 0.1, 1.0, 30.0, 500.0]) * (0.5 + 0.5 * rng.unit());
        // How far the line's stored origin is from its run.
        let far = rng.pick([0.0, 0.0, 1.0, reach]) * rng.signed();
        let far = if std::env::var("LINE_POSE_K").is_ok() { reach * rng.signed() } else { far };
        let size = |rng: &mut Rng| rng.pick([0.0, eps, 1.1 * eps, k * eps, 1.1 * k * eps, 2.0 * k * eps, 30.0 * k * eps, 1e-3 * run]) * rng.signed();
        let h0 = size(&mut rng);
        let h1 = match rng.next() % 4 { 0 => h0, 1 => h0 + size(&mut rng), _ => size(&mut rng) };
        let slope = (h1 - h0) / run;
        if slope.abs() > 0.9 { continue; }
        let along = (1.0 - slope * slope).sqrt();
        let d: V = [0, 1, 2].map(|j| u[j] * along + nn[j] * slope);
        let shift = [rng.signed(), rng.signed()];
        let start: V = [0, 1, 2].map(|j| po[j] + u[j] * shift[0] + v[j] * shift[1] + nn[j] * h0);
        let origin: V = [0, 1, 2].map(|j| start[j] - d[j] * far);
        let (t0, t1) = (far, far + run);
        // The stored line's two ends' offsets, in double-double.
        let rel = [0, 1, 2].map(|j| Dd::of(origin[j]) - Dd::of(po[j]));
        let base = rel[0] * Dd::of(nn[0]) + rel[1] * Dd::of(nn[1]) + rel[2] * Dd::of(nn[2]);
        let lead = dd(d, nn);
        let off = |t: f64| (base + lead * Dd::of(t)).hi() / eps;
        let _ = write!(out, "{i} {eps:e} {k} {far:.3e} {run:.3e} {:.6} {:.6}", off(t0), off(t1));
        fn stated<T: ScalarLanes>(o: V, d: V, po: V, nn: V, u: V) -> (Curve3<T>, geom::Surface<T>) {
            let c = Curve3::line(Point3::origin() + lift::<T>(o), UnitVec3::held(lift(d)));
            let s = geom::Surface::Plane { frame: geom::Frame::new(Point3::origin() + lift::<T>(po), lift(nn), lift(u)) };
            (c, s)
        }
        let (c, s) = stated::<f64>(origin, d, po, nn, u);
        let _ = write!(out, " | {}", answers(&c, (t0, t1), &s, band));
        let (c, s) = stated::<Interval>(origin, d, po, nn, u);
        let p = |x: f64| Interval::from_bounds(x, x);
        let _ = write!(out, " | {}", answers(&c, (p(t0), p(t1)), &s, band));
        // A box: each end's height moves by up to `w`, and a member of it.
        let w = [0, 1].map(|_| rng.pick([0.0, 0.1 * eps, eps, k * eps, 30.0 * k * eps, 1e-4 * run]) * rng.unit());
        let m = [0, 1].map(|_| rng.pick([-1.0, 0.0, 1.0, 0.37, -0.81]));
        let at = |j: usize| Interval::from_bounds(-w[j], w[j]);
        let end: V = [0, 1, 2].map(|j| start[j] + d[j] * run);
        fn between<T: ScalarLanes>(a: V, b: V, nn: V, (x, y): (T, T)) -> (Curve3<T>, T) {
            let up = lift::<T>(nn);
            let (a, b) = (Point3::origin() + lift::<T>(a) + up * x, Point3::origin() + lift::<T>(b) + up * y);
            (Curve3::line(a, UnitVec3::squared(b - a)), (b - a).norm())
        }
        let (c, len) = between(start, end, nn, (at(0), at(1)));
        let _ = write!(out, " | {}", answers(&c, (p(0.0), len), &s, band));
        let (_, s) = stated::<f64>(origin, d, po, nn, u);
        let (c, len) = between(start, end, nn, (m[0] * w[0], m[1] * w[1]));
        let _ = writeln!(out, " | {}", answers(&c, (0.0, len), &s, band));
    }
    std::fs::write(path, out).unwrap();
}

/// **A line clear of a wall, along its axis at the nominal alone, answers
/// clear and leaves its drift open** (the wall sibling's row, reproduced):
/// a box of lines 0.5 m off a unit wall, tilted by up to `1e-6`.
#[test]
fn sibling_a_line_beside_a_wall_leaves_its_drift_open() {
    let band = Band::new(1e-9, 1e-8).unwrap();
    let at = Interval::from_bounds;
    let p = |x: f64| at(x, x);
    let start = Point3::new(p(1.5), p(0.0), p(0.0));
    let up = Point3::new(at(1.5 - 1e-6, 1.5 + 1e-6), p(0.0), p(1.0)) - start;
    let line = Curve3::line(start, UnitVec3::squared(up));
    let wall = geom::Surface::Cylinder {
        frame: geom::Frame::new(Point3::origin(), Vec3::unit_z(), Vec3::unit_x()),
        radius: geom::Radius::of_size(geom_core::Size::fixture(p(1.0)), geom::RadiusMint::Convention, band).unwrap(),
    };
    let br = geom_core::k_stats::Bracket::open();
    let got = cross(&Span::new(&line, (p(0.0), up.norm())), &wall, band);
    let log = br.finish();
    assert!(matches!(&got, Ok(f) if matches!(f.pose, Pose::Apart)), "{got:?}");
    assert!(!log.escalations.is_empty(), "the sibling is cured: {:?}", log.verdicts);
}

/// **Over a box against a tilted plane, the middle and half the drift can
/// settle a run that its two ends do not**: the drift's enclosure is
/// narrower than the far end's. Drawn, and counted on this reader against
/// the bounds `mid ± drift/2`; prints the count, and asserts nothing of it.
#[test]
#[ignore = "review probe: prints a count"]
fn a_tilted_box_the_middle_settles_and_the_ends_do_not() {
    let (mut mid_alone, mut ends_alone) = (0, 0);
    let mut rng = Rng(11);
    let eps = 1e-9;
    for _ in 0..20_000 {
        let n = norm([rng.signed(), rng.signed(), rng.signed() + 1e-3]);
        let u = norm(crossv(n, [1.0, 0.0, 0.0]));
        let h = rng.signed() * eps;
        let w = [rng.unit() * eps, rng.unit() * eps];
        let up = lift::<Interval>(n);
        let bump = |j: usize| Interval::from_bounds(-w[j], w[j]);
        let a = Point3::origin() + up * (Interval::from_f64(h) + bump(0));
        let b = Point3::origin() + lift::<Interval>(u) + up * (Interval::from_f64(h) + bump(1));
        let (d, len) = (UnitVec3::squared(b - a), (b - a).norm());
        let off = |t| geom::plane_offset(Point3::origin(), up, a + d.get() * t);
        let within = |x: Interval| x.ends().is_some_and(|e| e.lo() >= -eps && e.hi() <= eps);
        let half = d.get().dot(up).abs() * len / Interval::from_f64(2.0);
        let mid = off(len / Interval::from_f64(2.0));
        let (ends, middle) = (within(off(Interval::from_f64(0.0))) && within(off(len)), within(mid - half) && within(mid + half));
        mid_alone += usize::from(middle && !ends);
        ends_alone += usize::from(ends && !middle);
    }
    println!("within the zero by the middle alone {mid_alone}, by the ends alone {ends_alone}");
}
