//! PROBE (never merged): `tangent_arc` as reviewed beside main's spelling.
//! `RV_SEED`, `RV_N` set the draw.
#![allow(clippy::all, clippy::pedantic, clippy::print_stdout, clippy::disallowed_methods)]
use super::*;
use crate::rv_mode;
use geom_core::test_support::RawEnds as _;
use geom_core::{CertifiedEnclosure as _, Interval, ParamSymbol, Sym, SymBudget, SymRules};

struct Rng(u64);
impl Rng {
    fn next(&mut self) -> f64 {
        self.0 = self.0.wrapping_add(0x9E37_79B9_7F4A_7C15);
        let mut z = self.0;
        z = (z ^ (z >> 30)).wrapping_mul(0xBF58_476D_1CE4_E5B9);
        z = (z ^ (z >> 27)).wrapping_mul(0x94D0_49BB_1331_11EB);
        ((z ^ (z >> 31)) >> 11) as f64 / (1u64 << 53) as f64
    }
    fn in_(&mut self, lo: f64, hi: f64) -> f64 {
        lo + (hi - lo) * self.next()
    }
    fn log(&mut self, lo: f64, hi: f64) -> f64 {
        10f64.powf(self.in_(lo, hi))
    }
    fn pm(&mut self) -> f64 {
        if self.next() < 0.5 { -1.0 } else { 1.0 }
    }
}
fn var<T: std::str::FromStr>(k: &str, d: T) -> T {
    std::env::var(k).ok().and_then(|v| v.parse().ok()).unwrap_or(d)
}
fn seed() -> u64 {
    let s = var("RV_SEED", 20261226u64);
    println!("seed {s} eps {:e}", Tol::witness().eps());
    s
}

/// Claims 1 and 2 at `f64`, through the door: the pose, then the sweep and
/// radius under the head's spelling and main's, for a 60-digit reader.
#[test]
#[ignore = "probe"]
fn rv_f64_dump() {
    let mut r = Rng(seed());
    let eps = Tol::witness().eps();
    for _ in 0..var("RV_N", 60000usize) {
        let chord = r.log(-6.0, 6.0);
        let lo = (3.0 * eps / chord).log10();
        if lo >= 0.0 {
            continue;
        }
        let ratio = r.log(lo, 0.0);
        let (ahead, side) = (r.pm(), r.pm());
        let th = r.in_(0.0, 6.3);
        let far = if r.next() < 0.5 { 0.0 } else { r.log(-3.0, 6.0) };
        let at = Point2::new(far * r.in_(-1.0, 1.0), far * r.in_(-1.0, 1.0));
        let unit = UnitVec2::normalized(Vec2::new(th.cos(), th.sin()));
        let u = unit.get();
        let (al, ac) = (
            ahead * chord * (1.0 - ratio * ratio).max(0.0).sqrt(),
            side * chord * ratio,
        );
        let b = Point2::new(at.x + u.x * al - u.y * ac, at.y + u.y * al + u.x * ac);
        let run = |m| {
            rv_mode::set(m);
            tangent_arc_geom(at, unit, b, Tol::witness())
        };
        let (Ok(h), Ok(m), Ok(q)) = (run(0), run(1), run(7)) else {
            continue;
        };
        let (Ok(h), Ok(m), Ok(q)) = (h.leg, m.leg, q.leg) else {
            continue;
        };
        assert_eq!(h.arc.radius.to_bits(), m.arc.radius.to_bits());
        // Claim 2 at a point: the split's `held` is positive.
        let s: f64 = h.sense.unwrap().sign();
        assert!(s * u.perp_dot(b - at) > 0.0 && h.arc.radius > 0.0);
        println!(
            "F {:e} {:e} {:e} {:e} {:e} {:e} {:e} {:e} {:e}",
            at.x, at.y, u.x, u.y, b.x, b.y, h.arc.sweep, m.arc.sweep, q.arc.sweep
        );
    }
}

fn w(i: (f64, f64)) -> f64 {
    let d = i.1 - i.0;
    if d.is_nan() { f64::INFINITY } else { d }
}

#[derive(Default)]
struct Row {
    n: usize,
    refused: usize,
    unbounded: [usize; 2],
    ratios: Vec<f64>,
    worst: Option<(f64, String)>,
    outside: usize,
}
impl Row {
    fn add(&mut self, head: (f64, f64), main: (f64, f64), pose: String) {
        self.n += 1;
        let (h, m) = (w(head), w(main));
        // 8 pi or more is no enclosure of a sweep at all.
        let open = |x: f64| x >= 25.0;
        if open(h) {
            self.unbounded[0] += 1;
        }
        if open(m) {
            self.unbounded[1] += 1;
        }
        let q = if m == 0.0 && h == 0.0 { 1.0 } else { h / m };
        self.ratios.push(q);
        if self.worst.as_ref().is_none_or(|x| q > x.0) {
            self.worst = Some((q, format!("{head:?} main {main:?} {pose}")));
        }
    }
    fn say(&mut self, name: &str) {
        self.ratios.sort_by(f64::total_cmp);
        let at = |q: f64| {
            self.ratios
                .get(((self.ratios.len().max(1) - 1) as f64 * q) as usize)
                .copied()
                .unwrap_or(f64::NAN)
        };
        println!(
            "{name:44} n {:6} refused {:5} outside {} open head/main {}/{} head÷main min {:.4} p10 {:.4} med {:.4} p90 {:.4} p99 {:.4} max {:.4}",
            self.n,
            self.refused,
            self.outside,
            self.unbounded[0],
            self.unbounded[1],
            at(0.0),
            at(0.1),
            at(0.5),
            at(0.9),
            at(0.99),
            at(1.0)
        );
        if let Some((_, p)) = &self.worst {
            println!("      worst {p}");
        }
    }
}

/// The families a box is drawn from: each gives the pose at parameters
/// `(s, t)` in the unit box, over any scalar.
const FAMILIES: [&str; 7] = [
    "coordinates each own box",
    "radius r+s, quarter turn on axes",
    "radius r+s, any turn, any heading",
    "moved whole by s, t",
    "target slides along the departure",
    "target slides across the departure",
    "heading turns with s",
];

struct Pose {
    size: f64,
    turn: f64,
    th: f64,
    off: (f64, f64),
    k: f64,
}

fn pose<T: Real>(f: usize, p: &Pose, v: [T; 4]) -> (Point2<T>, UnitVec2<T>, Point2<T>) {
    let c = T::from_f64;
    let [s, t, s2, t2] = v;
    let (uy, ux) = p.th.sin_cos();
    let (n, d1) = (p.turn.abs().sin(), p.turn.signum() * (1.0 - p.turn.cos()));
    let at = Point2::new(c(p.off.0), c(p.off.1));
    let dir = Vec2::new(c(ux), c(uy));
    let unit = UnitVec2::normalized(dir);
    let from = |r: T, al: T, ac: T| {
        let _ = r;
        Point2::new(
            at.x + c(ux) * al - c(uy) * ac,
            at.y + c(uy) * al + c(ux) * ac,
        )
    };
    let r = c(p.size);
    match f {
        0 => {
            let b = from(r, r * c(n), r * c(d1));
            (
                Point2::new(at.x + s, at.y + t),
                unit,
                Point2::new(b.x + s2, b.y + t2),
            )
        }
        1 => {
            let sg = c(p.turn.signum());
            (
                at,
                UnitVec2::exact_x(),
                Point2::new(at.x + (r + s), at.y + sg * (r + s)),
            )
        }
        2 => (at, unit, from(r, (r + s) * c(n), (r + s) * c(d1))),
        3 => {
            let b = from(r, r * c(n), r * c(d1));
            (
                Point2::new(at.x + s, at.y + t),
                unit,
                Point2::new(b.x + s, b.y + t),
            )
        }
        4 => (at, unit, from(r, r * c(n) + s, r * c(d1))),
        5 => (at, unit, from(r, r * c(n), r * c(d1) + s)),
        _ => {
            let b = from(r, r * c(n), r * c(d1));
            let turned = Vec2::new(c(ux) - c(uy) * s / r, c(uy) + c(ux) * s / r);
            (at, UnitVec2::normalized(turned), b)
        }
    }
}

fn draw(r: &mut Rng) -> Pose {
    Pose {
        size: r.log(-3.0, 3.0),
        turn: r.pm() * if r.next() < 0.2 { std::f64::consts::PI } else { r.in_(0.05, 6.23) },
        th: if r.next() < 0.3 { 0.0 } else { r.in_(0.0, 6.28) },
        off: if r.next() < 0.5 { (0.0, 0.0) } else { (r.in_(-50.0, 50.0), r.in_(-50.0, 50.0)) },
        k: r.log(-6.0, -0.6),
    }
}

fn head_and_main<T: Decide>(
    at: Point2<T>,
    u: UnitVec2<T>,
    b: Point2<T>,
) -> Option<[BuiltArc<T>; 2]> {
    let run = |m| {
        rv_mode::set(m);
        tangent_arc_geom(at, u, b, Tol::witness()).ok()?.leg.ok()
    };
    Some([run(var("RV_HEAD", 0))?, run(1)?])
}

/// Claims 3 and 4 over plain `Interval`.
#[test]
#[ignore = "probe"]
fn rv_interval_widths() {
    let mut r = Rng(seed());
    for (f, name) in FAMILIES.iter().enumerate() {
        let mut row = Row::default();
        for _ in 0..var("RV_N", 20000usize) {
            let p = draw(&mut r);
            let h = p.k * p.size;
            let own = Interval::from_bounds(-h, h);
            let (a, u, b) = pose(f, &p, [own; 4]);
            let Some([hd, mn]) = head_and_main(a, u, b) else {
                row.refused += 1;
                continue;
            };
            let e = |x: Interval| (x.lo(), x.hi());
            row.add(
                e(hd.arc.sweep),
                e(mn.arc.sweep),
                format!("size {:e} turn {} th {} off {:?} k {:e}", p.size, p.turn, p.th, p.off, p.k),
            );
            for _ in 0..6 {
                let mut end = || if r.next() < 0.3 { r.pm() * h } else { r.in_(-h, h) };
                let v = [end(), end(), end(), end()];
                let (a, u, b) = pose(f, &p, v);
                let Some([m, _]) = head_and_main(a, u, b) else {
                    println!("a member refuses: {name}");
                    row.outside += 1;
                    continue;
                };
                let inn = |x: f64, y: Interval| y.lo() <= x + 1e-13 * x.abs() && x - 1e-13 * x.abs() <= y.hi();
                if !(inn(m.arc.sweep, hd.arc.sweep) && inn(m.arc.radius, hd.arc.radius)) || m.sense != hd.sense {
                    row.outside += 1;
                }
            }
        }
        row.say(name);
    }
}

/// Claim 3 over `Sym<Interval>`: the read door's enclosure beside the number.
#[test]
#[ignore = "probe"]
fn rv_sym_widths() {
    let mut r = Rng(seed());
    let budget = SymBudget {
        max_terms: 4096,
        max_degree: 128,
    };
    for (f, name) in FAMILIES.iter().enumerate() {
        let (mut row, mut form) = (Row::default(), Row::default());
        let mut none = [0usize; 2];
        let mut time = [0f64; 2];
        for _ in 0..var("RV_N", 400usize) {
            let p = draw(&mut r);
            let h = p.k * p.size;
            let pose_text = format!("size {:e} turn {} th {} off {:?} k {:e}", p.size, p.turn, p.th, p.off, p.k);
            let mut run = |m: u32| {
                geom_core::sym::with_session_rules(budget, SymRules::shipped(), || {
                    rv_mode::set(if m == 0 { var("RV_HEAD", 0) } else { m });
                    let sym = |k: &str| {
                        Sym::param_over(
                            ParamSymbol::new(test_utils::symbol_id(k)),
                            Interval::from_bounds(-h, h),
                            -h,
                            h,
                        )
                    };
                    let (a, u, b) = pose(f, &p, [sym("s"), sym("t"), sym("s2"), sym("t2")]);
                    let leg = tangent_arc_geom(a, u, b, Tol::witness()).ok()?.leg.ok()?;
                    let t0 = std::time::Instant::now();
                    let door = leg.arc.sweep.door_bracket();
                    time[m as usize] += t0.elapsed().as_secs_f64();
                    Some(((leg.arc.sweep.lo(), leg.arc.sweep.hi()), door))
                })
                .0
            };
            let (Some((hn, hd)), Some((mn, md))) = (run(0), run(1)) else {
                row.refused += 1;
                continue;
            };
            row.add(hn, mn, pose_text.clone());
            if hd.is_none() { none[0] += 1; }
            if md.is_none() { none[1] += 1; }
            if hd.is_some() || md.is_some() {
                let whole = (-1e3, 1e3);
                let met = |n: (f64, f64), d: Option<(f64, f64)>| {
                    let d = d.unwrap_or(whole);
                    (n.0.max(d.0), n.1.min(d.1))
                };
                form.add(met(hn, hd), met(mn, md), pose_text);
            }
        }
        row.say(&format!("{name}: number"));
        form.say(&format!("{name}: number and form"));
        println!("      no form head/main {none:?}; seconds in the door head/main {time:?}");
    }
}
