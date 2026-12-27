//! Review probes (h7): the boolean of a spheroid and a plane-faced body in
//! poses about the band. Each line printed is `scenario | k | outcome`, or
//! `WRONG` where a body was built whose volume is off its closed form by
//! more than the measure's bound, rounding and `4 ε` of its area.
//! `RH7=1` runs them.
#![allow(clippy::unwrap_used, clippy::expect_used, clippy::panic, clippy::print_stdout)]

use core::f64::consts::{FRAC_PI_2, PI};
use geom_core::{Affine3, Point3, Tol, Vec3};
use std::collections::BTreeMap;
use std::panic::{AssertUnwindSafe, catch_unwind};
use sweep::Revolution;
use sweep::test_support::{brick, finished, spheroid_zone};
use topo::{AtRestBody, BooleanError, BooleanResult};

fn tol() -> Tol {
    Tol::witness()
}
fn eps() -> f64 {
    tol().eps()
}
fn on() -> bool {
    std::env::var("RH7").is_ok()
}

type B = AtRestBody<f64>;
type Op = fn(&B, &B, Tol) -> Result<BooleanResult<f64>, BooleanError>;

struct Rng(u64);
impl Rng {
    fn u(&mut self) -> f64 {
        self.0 ^= self.0 << 13;
        self.0 ^= self.0 >> 7;
        self.0 ^= self.0 << 17;
        (self.0 >> 11) as f64 / (1u64 << 53) as f64
    }
    fn r(&mut self, lo: f64, hi: f64) -> f64 {
        lo + (hi - lo) * self.u()
    }
    fn unit(&mut self) -> Vec3<f64> {
        loop {
            let v = Vec3::new(self.r(-1.0, 1.0), self.r(-1.0, 1.0), self.r(-1.0, 1.0));
            if v.norm() > 0.1 && v.norm() < 1.0 {
                return v.normalize();
            }
        }
    }
}

fn egg((a, c): (f64, f64)) -> B {
    finished(
        "egg",
        spheroid_zone::<f64>((a, c), (-FRAC_PI_2, FRAC_PI_2), Revolution::Full, tol()),
        tol(),
    )
}
fn block(x: (f64, f64), y: (f64, f64), z: (f64, f64)) -> B {
    finished("block", brick::<f64>(x, y, z, tol()), tol())
}
fn by(b: &B, m: &Affine3<f64>) -> B {
    let rigid = geom_core::test_support::rigid(m, tol());
    finished("moved", topo::transform_rigid(b, &rigid).unwrap(), tol())
}
/// A map taking `x, y, z` to `ex, ey, ez` and the origin to `at`.
fn frame(ex: Vec3<f64>, ey: Vec3<f64>, at: Point3<f64>) -> Affine3<f64> {
    let ez = ex.cross(ey);
    // Turn y onto ey, then x about ey onto ex.
    let y = Vec3::unit_y();
    let first = if (y - ey).norm() < 1e-15 {
        Affine3::rotation_about_axis(Point3::origin(), y, 0.0)
    } else {
        let ax = y.cross(ey);
        let ax = if ax.norm() < 1e-12 { Vec3::unit_x() } else { ax.normalize() };
        Affine3::rotation_about_axis(Point3::origin(), ax, y.cross(ey).norm().atan2(y.dot(ey)))
    };
    let x1 = first.transform_vec(Vec3::unit_x());
    let ang = ez.dot(x1).atan2(ex.dot(x1));
    let second = Affine3::rotation_about_axis(Point3::origin(), ey, ang);
    Affine3::translation(at - Point3::origin()) * second * first
}

/// The volume, its bound and the area.
fn volume(at: &str, b: &B) -> Result<(f64, f64, f64), String> {
    if std::env::var("RH7_REST").is_ok() {
        catch_unwind(AssertUnwindSafe(|| finished(at, (**b).clone(), tol())))
            .map_err(|_| "NOT-AT-REST".to_string())?;
    }
    let m = topo::mass_properties(b, tol(), topo::test_support::pinned_resolution(tol()))
        .map_err(|e| format!("NO-MEASURE {e:?}"))?;
    Ok((m.enclosure.volume, m.enclosure.volume_pad, m.enclosure.surface_area))
}

#[derive(Default)]
struct Table(BTreeMap<String, usize>);
impl Table {
    fn add(&mut self, row: String) {
        *self.0.entry(row).or_default() += 1;
    }
    fn print(&self) {
        for (k, n) in &self.0 {
            println!("{n:5} {k}");
        }
    }
}

fn refusal(e: &BooleanError) -> String {
    let s = format!("{e:?}");
    if std::env::var("RH7_FULL").is_ok() {
        println!("TOLD {e} || {s}");
    }
    let head: String = s.chars().take_while(|c| c.is_alphanumeric()).collect();
    let gap = if s.contains("Unwritten") { "+Unwritten" } else { "" };
    let what = s
        .split("what: \"")
        .nth(1)
        .map(|w| w.chars().take(70).collect::<String>())
        .unwrap_or_default();
    format!("REFUSED {head}{gap} {what}")
}

/// Runs the four ops. `want` is the volume shared, `None` where the pose is
/// one that has to refuse; `size` the rounding's own scale.
fn four(t: &mut Table, name: &str, k: f64, detail: &str, (e, s): (&B, &B), want: Option<f64>) {
    let (ve, vs) = (volume("e", e).unwrap(), volume("s", s).unwrap());
    let ops: [(&str, Op, (&B, &B), f64); 4] = [
        ("e-s", topo::subtract, (e, s), ve.0),
        ("e*s", topo::intersect, (e, s), 0.0),
        ("s-e", topo::subtract, (s, e), vs.0),
        ("e+s", topo::union, (e, s), ve.0 + vs.0),
    ];
    for (op, f, (a, b), base) in ops {
        let got = catch_unwind(AssertUnwindSafe(|| f(a, b, tol())));
        let row = match got {
            Err(_) => {
                println!("PANIC {name} {op} {k} {detail}");
                "PANIC".to_string()
            }
            Ok(Err(e)) => refusal(&e),
            Ok(Ok(r)) => {
                let (kind, v) = match r.body() {
                    None => ("Empty".to_string(), Ok((0.0, 0.0, 0.0))),
                    Some(b) => (format!("{:?}", b.kind), volume(name, &b.body)),
                };
                match (v, want) {
                    (Err(x), _) => {
                        println!("{x} {name} {op} {k} {detail}");
                        format!("BUILT {kind} but {}", &x[..x.len().min(60)])
                    }
                    (Ok(v), None) => format!("BUILT {kind} UNEXPECTED vol {:.17e}", v.0),
                    (Ok(v), Some(shared)) => {
                        let truth = if op == "e*s" { shared } else { base - shared };
                        let slack = v.1 + 1e-13 * (ve.0 + vs.0) + 4.0 * eps() * (ve.2.min(v.2.max(1e-300)));
                        let off = (v.0 - truth).abs();
                        if off <= slack {
                            format!("built {kind}")
                        } else {
                            println!(
                                "WRONG {name} {op} k={k} {detail}: {:e} against {truth:e}, off {off:e}, slack {slack:e} {kind}",
                                v.0
                            );
                            format!("WRONG {kind}")
                        }
                    }
                }
            }
        };
        t.add(format!("{name:34} {k:>7} {op} {row}"));
    }
}

/// The radii of this run: all, or the one that `RH7_R` names.
fn radii_run() -> Vec<(f64, f64)> {
    let all = RADII.to_vec();
    match std::env::var("RH7_R").ok().and_then(|i| i.parse::<usize>().ok()) {
        Some(i) => vec![all[i]],
        None => all,
    }
}

/// A pose whose set-up is outside the session's box is passed over.
fn set_up<T>(f: impl FnOnce() -> T) -> Option<T> {
    catch_unwind(AssertUnwindSafe(f)).ok()
}

const RADII: [(f64, f64); 9] = [
    (1.0, 1.5),
    (1.5, 1.0),
    (0.01, 1.0),
    (1.0, 0.01),
    (1.0, 100.0),
    (100.0, 1.0),
    (0.003, 0.004),
    (30.0, 20.0),
    (1.0, 1.0),
];

fn places(i: usize) -> Affine3<f64> {
    match i {
        0 => Affine3::translation(Vec3::new(0.0, 0.0, 0.0)),
        1 => {
            Affine3::translation(Vec3::new(0.7, -3.1, 0.4))
                * Affine3::rotation_about_axis(
                    Point3::origin(),
                    Vec3::new(0.3, 0.5, 0.7).normalize(),
                    0.83,
                )
        }
        _ => {
            Affine3::translation(Vec3::new(120.0, -310.0, 90.0))
                * Affine3::rotation_about_axis(
                    Point3::origin(),
                    Vec3::new(-0.3, 0.8, 0.2).normalize(),
                    2.1,
                )
        }
    }
}

/// The share of a spheroid's volume past the plane at `t` of its support.
fn past(t: f64) -> f64 {
    let t = t.clamp(-1.0, 1.0);
    (1.0 - t).powi(2) * (2.0 + t) / 4.0
}

const STEPS: [f64; 9] = [0.5, 0.95, 1.05, 2.0, 5.0, 9.5, 10.5, 15.0, 20.0];

#[test]
fn slabs_at_every_height() {
    if !on() {
        return;
    }
    let mut t = Table::default();
    for (a, c) in radii_run() {
        let v = 4.0 / 3.0 * PI * a * a * c;
        let mut heights: Vec<(&str, f64, f64)> = vec![("mid", 0.0, 0.6), ("mid", 0.0, -0.35), ("mid", 0.0, 0.999)];
        heights.push(("equator", 0.0, 0.0));
        for k in STEPS {
            for s in [1.0, -1.0] {
                heights.push(("equator", s * k, s * k * eps() / c));
                heights.push(("pole", s * k, 1.0 - s * k * eps() / c));
            }
        }
        for (name, k, from) in heights {
            for flip in [false, true] {
                for i in 0..3 {
                    let m = places(i);
                    let w = 1.5 * a;
                    let y = if flip { (-1.7 * c, -from * c) } else { (from * c, 1.7 * c) };
                    let Some((e, s)) = set_up(|| (by(&egg((a, c)), &m), by(&block((-w, w), y, (-w, w)), &m))) else {
                        t.add("passed over".into());
                        continue;
                    };
                    four(&mut t, &format!("slab {name}"), k, &format!("({a},{c}) flip {flip} place {i} from {from}"), (&e, &s), Some(v * past(from)));
                }
            }
        }
    }
    t.print();
}

/// The surface's point at latitude `v`, its outward normal, and east.
fn at((a, c): (f64, f64), u: f64, v: f64) -> (Point3<f64>, Vec3<f64>, Vec3<f64>) {
    let (sv, cv) = v.sin_cos();
    let (su, cu) = u.sin_cos();
    let n = Vec3::new(cv * cu / a, sv / c, cv * su / a).normalize();
    (
        Point3::new(a * cv * cu, c * sv, a * cv * su),
        n,
        Vec3::new(-su, 0.0, cu),
    )
}

/// A brick outside, meeting the wall by a face, an edge or a corner, moved
/// `k ε` out of it; and one whose corner stands `k ε` inside it.
#[test]
fn bricks_beside_the_wall() {
    if !on() {
        return;
    }
    let mut t = Table::default();
    let mut g = Rng(0x1234_5678_9ABC_DEF1);
    let mut steps = vec![0.0];
    for k in STEPS {
        steps.extend([k, -k]);
    }
    steps.extend([1e3, -1e3]);
    for (a, c) in radii_run() {
        let whole = egg((a, c));
        let vol = 4.0 / 3.0 * PI * a * a * c;
        let small = a.min(c);
        for v in [0.0, 0.5, -1.1, 1.45, (a / c).atan(), FRAC_PI_2] {
            let u = g.r(0.0, 6.28);
            let (p, n, east) = at((a, c), u, v);
            for &k in &steps {
                let place = places((g.u() * 3.0) as usize);
                if a.max(c) > 10.0 && place.transform_point(p).x.abs().max(place.transform_point(p).y.abs()) > 200.0 {
                    continue;
                }
                let e = by(&whole, &place);
                let turn = g.r(0.0, 6.28);
                let side = east * turn.cos() + n.cross(east) * turn.sin();
                let l = small * g.r(0.2, 3.0);
                let at = p + n * (k * eps());
                let detail = format!("({a},{c}) v {v} turn {turn} l {l}");
                // A face: the block stands on it, its middle over the point.
                let face = by(&block((-l, 1.3 * l), (0.0, l), (-0.7 * l, l)), &(place * frame(side, n, at)));
                let shared = |deep: f64| if deep <= 0.0 { 0.0 } else { -1.0 };
                let want = if k > -1.0 { Some(0.0) } else { None };
                let _ = shared;
                four(&mut t, "clear by a face", k, &detail, (&e, &face), want);
                // An edge: turned a quarter about the edge, its two faces up.
                let (sy, cy) = g.r(0.4, 1.1).sin_cos();
                let ey = n * cy + side.cross(n) * sy;
                let edge = by(&block((-l, 1.3 * l), (0.0, l), (0.0, l)), &(place * frame(side, ey, at)));
                // The other face stands up only where its direction does.
                let ez = side.cross(ey);
                if ez.dot(n) > 0.0 {
                    four(&mut t, "clear by an edge", k, &detail, (&e, &edge), want);
                }
                // A corner outside and one inside.
                let q = (n + side * 0.3 + n.cross(side) * 0.2).normalize();
                let s1 = (side - q * side.dot(q)).normalize();
                let d1 = (q + s1 * 1.1 + q.cross(s1) * 0.2).normalize();
                let d2 = {
                    let w = q - s1 * 0.7 + q.cross(s1) * 0.9;
                    (w - d1 * w.dot(d1)).normalize()
                };
                let d3 = d1.cross(d2);
                if d1.dot(n) > 0.05 && d2.dot(n) > 0.05 && d3.dot(n) > 0.05 {
                    let corner = by(&block((0.0, l), (0.0, l), (0.0, l)), &(place * frame(d1, d2, at)));
                    four(&mut t, "clear by a corner", k, &detail, (&e, &corner), want);
                    let i = 0.05 * small * small / a.max(c);
                    let m = place * frame(d1, d2, at);
                    let inner = by(&block((-i, 0.0), (-i, 0.0), (-i, 0.0)), &m);
                    let want = if k < 1.0 { Some(i * i * i) } else { None };
                    four(&mut t, "inside, a corner at the wall", k, &detail, (&e, &inner), want);
                    let _ = vol;
                }
            }
        }
    }
    t.print();
}

/// A half-space whose plane leans by `k ε` over the section's radius.
#[test]
fn leaning_cuts() {
    if !on() {
        return;
    }
    let mut t = Table::default();
    for (a, c) in radii_run() {
        let vol = 4.0 / 3.0 * PI * a * a * c;
        for part in [0.0, 0.5, 0.99, -0.9999] {
            for k in [0.1, 0.5, 0.95, 1.05, 2.0, 9.5, 10.5, 50.0, 1e3, 1e5] {
                let rho = a * f64::sqrt(1.0 - part * part);
                let lean: f64 = k * eps() / rho;
                if lean > 0.5 {
                    continue;
                }
                let n = Vec3::new(lean.sin(), lean.cos(), 0.0);
                let h = (a * lean.sin()).hypot(c * lean.cos());
                for i in [0, 1] {
                    let place = places(i);
                    // The section's centre: the pole of the plane, brought to its height.
                    let foot = Point3::origin()
                        + Vec3::new(a * a * n.x, c * c * n.y, 0.0) * (part / h);
                    let w = 1.5 * a;
                    let Some((e, half)) = set_up(|| {
                        let m = place * frame(Vec3::new(lean.cos(), -lean.sin(), 0.0), n, foot);
                        (by(&egg((a, c)), &place), by(&block((-w, w), (0.0, 2.2 * c), (-w, w)), &m))
                    }) else {
                        t.add("passed over".into());
                        continue;
                    };
                    four(&mut t, &format!("leaning, at {part}"), k, &format!("({a},{c}) part {part} place {i}"), (&e, &half), Some(vol * past(part)));
                }
            }
        }
    }
    t.print();
}

/// Planes along the axis, and slabs whose edges are inside the wall.
#[test]
fn cuts_that_have_to_refuse() {
    if !on() {
        return;
    }
    let mut t = Table::default();
    for (a, c) in radii_run() {
        let vol = 4.0 / 3.0 * PI * a * a * c;
        let e = egg((a, c));
        for part in [0.0, 0.4, -0.6, 0.999] {
            for turn in [0.0f64, 0.3, 1.0, 2.5] {
                let n = Vec3::new(turn.cos(), 0.0, turn.sin());
                let foot = Point3::origin() + n * (part * a);
                let w = 1.6 * a.max(c);
                let half = by(&block((-w, w), (0.0, w), (-w, w)), &frame(Vec3::unit_y(), n, foot));
                four(&mut t, "along the axis", part, &format!("({a},{c}) turn {turn}"), (&e, &half), Some(vol * past(part)));
            }
        }
        for (name, x, y, z) in [
            ("post through both poles", (-0.3, 0.3), (-1.5, 1.5), (-0.3, 0.3)),
            ("post into a pole", (-0.3, 0.3), (0.0, 2.0), (-0.3, 0.31)),
            ("slab with a corner inside", (0.1, 1.5), (0.2, 1.5), (0.15, 1.5)),
            ("slab with an edge inside", (0.1, 1.5), (0.2, 1.5), (-1.5, 1.5)),
            ("bar through the wall", (-1.5, 1.5), (-0.1, 0.1), (-0.1, 0.12)),
            ("sheet", (-1.5, 1.5), (-0.1, 0.13), (-1.5, 1.5)),
        ] {
            let s = |(l, h): (f64, f64), r: f64| (l * r, h * r);
            let b = block(s(x, a), s(y, c), s(z, a));
            let want = (name == "sheet").then(|| vol * (past(-0.1) - past(0.13)));
            four(&mut t, name, 0.0, &format!("({a},{c})"), (&e, &b), want);
        }
    }
    t.print();
}

/// One cut after another.
#[test]
fn two_cuts() {
    if !on() {
        return;
    }
    let mut t = Table::default();
    for (a, c) in radii_run() {
        let vol = 4.0 / 3.0 * PI * a * a * c;
        for i in 0..if a.max(c) > 10.0 { 2 } else { 3 } {
            let place = places(i);
            let e = by(&egg((a, c)), &place);
            let w = 2.0 * a;
            let slab = |lo: f64, hi: f64| by(&block((-w, w), (lo * c, hi * c), (-w, w)), &place);
            let detail = format!("({a},{c}) place {i}");
            let first = topo::subtract(&e, &slab(0.6, 1.6), tol()).unwrap();
            let first = finished("first", (*first.body().unwrap().body).clone(), tol());
            let cap = topo::intersect(&e, &slab(0.6, 1.6), tol()).unwrap();
            let cap = finished("cap", (*cap.body().unwrap().body).clone(), tol());
            four(&mut t, "then the other pole", 0.0, &detail, (&first, &slab(-1.6, -0.4)), Some(vol * past(0.4)));
            four(&mut t, "then lower on one side", 0.0, &detail, (&first, &slab(0.2, 1.6)), Some(vol * (past(0.2) - past(0.6))));
            for k in [0.0, 0.5, -0.5, 2.0, -2.0, 10.5, -10.5, 20.0, -20.0] {
                let from = 0.6 + k * eps() / c;
                let want = vol * (past(from.min(0.6)) - past(0.6));
                four(&mut t, "then beside the first cut", k, &detail, (&first, &slab(from, 1.6)), Some(want));
                four(&mut t, "then flush under it", k, &detail, (&first, &slab(0.1, from)), Some(vol * (past(0.1) - past(from.min(0.6)))));
            }
            four(&mut t, "a cap and its rest", 0.0, &detail, (&first, &cap), Some(0.0));
            let hole = by(
                &block((-0.2 * a, 0.2 * a), (-0.2 * c, 0.3 * c), (-0.2 * a, 0.2 * a)),
                &place,
            );
            four(&mut t, "then a brick inside", 0.0, &detail, (&first, &hole), Some(0.08 * a * a * c));
            let peg = by(
                &block((-0.2 * a, 0.2 * a), (0.2 * c, 0.9 * c), (-0.2 * a, 0.2 * a)),
                &place,
            );
            four(&mut t, "then a peg through the cut", 0.0, &detail, (&first, &peg), Some(0.16 * a * a * 0.4 * c));
        }
    }
    t.print();
}

/// What the user is told where a brick's edge stands `3 ε` clear of a
/// spheroid, beside what a sphere's says.
#[test]
fn what_an_edge_in_band_is_told() {
    if !on() {
        return;
    }
    for (name, (a, c)) in [("sphere", (1.0, 1.0)), ("spheroid", (1.0, 1.5))] {
        let l = 0.5;
        let half = f64::sqrt(0.5);
        let turn = Affine3::rotation_about_axis(Point3::origin(), Vec3::unit_y(), PI / 4.0);
        let _ = half;
        // Clear of the seam, which is a meridian at x.
        let off = Affine3::rotation_about_axis(Point3::origin(), Vec3::unit_y(), 1.0);
        // An edge along y, the brick opening away from the axis.
        let at = off * Affine3::translation(Vec3::new(a + 3.0 * eps(), 0.0, 0.0)) * turn;
        let b = by(&block((0.0, l), (-l, l), (0.0, l)), &at);
        match topo::union(&egg((a, c)), &b, tol()) {
            Ok(r) => println!("{name}: built {:?}", r.body().map(|b| b.kind)),
            Err(e) => println!("{name}: {e}\n   {e:?}"),
        }
    }
}

/// A cut at a dual: its values are the `f64` run's, and the rim's height and
/// radius move with the plane's.
#[test]
fn a_cut_at_a_dual_moves_with_its_plane() {
    if !on() {
        return;
    }
    use geom_core::{Dual, Dual64};
    for (a, c) in [(1.0, 1.5), (1.5, 1.0), (0.01, 1.0), (1.0, 0.01), (100.0, 1.0)] {
        for t in [0.6, -0.35] {
            let whole = finished(
                "egg",
                spheroid_zone::<Dual64>((a, c), (-FRAC_PI_2, FRAC_PI_2), Revolution::Full, tol()),
                tol(),
            );
            let slab = finished(
                "slab",
                brick::<Dual64>((-2.0 * a, 2.0 * a), (0.0, 3.0 * c), (-2.0 * a, 2.0 * a), tol()),
                tol(),
            );
            let zero = Dual::constant(0.0);
            let up = Affine3::translation(Vec3::new(zero, Dual::variable(t * c), zero));
            let up = geom_core::test_support::rigid(&up, tol());
            let slab = finished("slab up", topo::transform_rigid(&slab, &up).unwrap(), tol());
            let made = topo::subtract(&whole, &slab, tol()).expect("the dual builds");
            let made = &made.body().expect("a body").body;
            let rate = -a * t / (c * f64::sqrt(1.0 - t * t));
            let mut rims = 0;
            for (_, e) in made.edges() {
                let k = made.get_curve_geom(e.curve).unwrap();
                let Some(geom::Curve3::Circle(k)) = k.certified().map(|c| c.carrier().clone()) else {
                    continue;
                };
                rims += 1;
                let (r, y) = (k.radius(), k.frame().origin().y);
                let near = |x: f64, y: f64| (x - y).abs() < 1e-9 * (1.0 + y.abs());
                assert!(near(r.value, a * f64::sqrt(1.0 - t * t)), "{r:?}");
                assert!(near(r.deriv, rate), "({a},{c}) {t}: {r:?} against {rate}");
                assert!(near(y.value, t * c) && near(y.deriv, 1.0), "{y:?}");
            }
            println!("({a},{c}) {t}: {rims} rims move with the plane");
            assert!(rims > 0);
        }
    }
}


/// Square cuts at depths from the band to the size, each side of a pole.
#[test]
fn how_near_a_pole_a_cut_builds() {
    if !on() {
        return;
    }
    for (a, c) in radii_run() {
        let e = egg((a, c));
        let mut row = String::new();
        let mut told = std::collections::BTreeSet::new();
        for k in [10.5, 15.0, 30.0, 100.0, 300.0, 1e3, 3e3, 1e4, 3e4, 1e5, 3e5, 1e6] {
            let w = 1.5 * a;
            let s = block((-w, w), (c - k * eps(), 1.6 * c), (-w, w));
            let got = topo::subtract(&e, &s, tol());
            row += match &got {
                Ok(_) => " +",
                Err(_) => " -",
            };
            if let Err(x) = got {
                told.insert(format!("{x}").chars().take(300).collect::<String>());
                if let BooleanError::ResultInvalid { findings } = &x {
                    println!("  k {k}: {findings:?}");
                }
            }
        }
        println!("({a}, {c}) at eps {:e}:{row} {told:?}", eps());
    }
}

/// Round 2: bricks whose corner is on the wall within ε, or past it by `k ε`.
#[test]
fn b_corners_on_the_wall() {
    if !on() {
        return;
    }
    let n: usize = std::env::var("RH7_N").ok().and_then(|x| x.parse().ok()).unwrap_or(200);
    for (a, c) in [
        (1.0, 1.0), (1.0, 1.5), (1.5, 1.0), (1.0, 10.0), (10.0, 1.0), (1.0, 30.0), (30.0, 1.0),
        (1.0, 100.0), (100.0, 1.0), (10.0, 1000.0), (0.01, 1.0), (1.0, 0.01), (0.1, 1.0),
    ] {
        let mut t = Table::default();
        let mut g = Rng(0xABCD_1234_5678_9999);
        let whole = egg((a, c));
        for i in 0..n {
            // Direction on the unit ball, each part off its axis.
            let mut d;
            loop {
                d = g.unit();
                if d.x.abs() > 0.03 && d.y.abs() > 0.03 && d.z.abs() > 0.03 {
                    break;
                }
            }
            let nn = Vec3::new(d.x / a, d.y / c, d.z / a).normalize();
            let k = match i % 4 {
                0 => 0.0,
                1 | 2 => g.r(-0.95, 0.95),
                _ => [12.0, -12.0, 40.0, -40.0, 1e3, -1e3][i / 4 % 6],
            };
            let p = Point3::new(a * d.x, c * d.y, a * d.z) + nn * (k * eps());
            let side = |x: f64| {
                let from = -0.4 * x;
                if from < x { (from, x) } else { (x, from) }
            };
            let (sx, sy, sz) = (side(p.x), side(p.y), side(p.z));
            let Some(b) = set_up(|| block(sx, sy, sz)) else { t.add("passed over".into()); continue };
            let bite = (sx.1 - sx.0) * (sy.1 - sy.0) * (sz.1 - sz.0);
            let m = places((i / 4) % 2);
            let Some((e, s)) = set_up(|| (by(&whole, &m), by(&b, &m))) else { t.add("passed over".into()); continue };
            let class = if k.abs() < 1.0 { 0.0 } else { k };
            let want = if k < 1.0 { Some(bite) } else { None };
            four(&mut t, "corner", class, &format!("({a},{c}) d {d:?} k {k}"), (&e, &s), want);
        }
        println!("== ({a}, {c})");
        t.print();
    }
}

/// Round 2: a half-space that leans by `k ε` over the wall's own bend.
#[test]
fn b_leans_along_the_wall() {
    if !on() {
        return;
    }
    let mut t = Table::default();
    for (a, c) in radii_run() {
        let vol = 4.0 / 3.0 * PI * a * a * c;
        for part in [0.0, 0.5, 0.9, 0.99, 0.999, 0.9999, -0.99, -0.9999, 0.999_999] {
            for k in [0.0, 0.1, 0.5, 0.95, 1.05, 3.0, 9.5, 10.5, 30.0] {
                let rho = a * f64::sqrt(1.0 - part * part);
                let bend = rho.hypot(part * a * a / c);
                let lean = k * eps() / bend;
                let n = Vec3::new(lean.sin(), lean.cos(), 0.0);
                let h = (a * lean.sin()).hypot(c * lean.cos());
                let foot = Point3::origin() + Vec3::new(a * a * n.x, c * c * n.y, 0.0) * (part / h);
                for i in 0..2 {
                    let w = 1.5 * a;
                    let Some((e, half)) = set_up(|| {
                        let m = places(i) * frame(Vec3::new(lean.cos(), -lean.sin(), 0.0), n, foot);
                        (by(&egg((a, c)), &places(i)), by(&block((-w, w), (0.0, 2.2 * c), (-w, w)), &m))
                    }) else {
                        t.add("passed over".into());
                        continue;
                    };
                    four(&mut t, &format!("lean at {part:<9}"), k, &format!("({a},{c}) place {i}"), (&e, &half), Some(vol * past(part)));
                }
            }
        }
    }
    t.print();
}

/// Round 2: a brick with an edge along a chord through the centre that ends
/// on the wall, along the axis and across it.
#[test]
fn b_edges_through_the_centre() {
    if !on() {
        return;
    }
    let mut t = Table::default();
    for (a, c) in radii_run() {
        let vol = 4.0 / 3.0 * PI * a * a * c;
        let e = egg((a, c));
        for (name, x, y, z, want) in [
            ("axis, to a pole", (0.0, 1.5 * a), (-1.5 * c, c), (0.0, 1.5 * a), Some(vol / 4.0)),
            ("across, to the equator", (0.0, 1.5 * a), (0.0, 1.5 * c), (-1.5 * a, a), Some(vol / 4.0)),
            ("across, through", (0.0, 1.5 * a), (0.0, 1.5 * c), (-1.5 * a, 1.5 * a), Some(vol / 4.0)),
            ("axis, through", (0.0, 1.5 * a), (-1.5 * c, 1.5 * c), (0.0, 1.5 * a), Some(vol / 4.0)),
            ("an eighth", (0.0, 1.5 * a), (0.0, 1.5 * c), (0.0, 1.5 * a), Some(vol / 8.0)),
            ("half by the axis", (0.0, 1.5 * a), (-1.5 * c, 1.5 * c), (-1.5 * a, 1.5 * a), Some(vol / 2.0)),
            ("half to the end", (-1.5 * a, 1.5 * a), (0.0, 1.5 * c), (-1.5 * a, a), Some(vol / 2.0)),
        ] {
            for i in 0..3 {
                let Some((e, s)) = set_up(|| (by(&e, &places(i)), by(&block(x, y, z), &places(i)))) else { continue };
                four(&mut t, name, i as f64, &format!("({a},{c})"), (&e, &s), want);
            }
        }
    }
    t.print();
}

/// Round 2: a ball's own answers, whole, to compare two forms of one build.
#[test]
fn b_balls_whole() {
    if !on() {
        return;
    }
    let mut g = Rng(31);
    let mut out = String::new();
    for r in [0.01, 1.0, 1.5, 7.3, 100.0] {
        let ball = finished(
            "ball",
            sweep::test_support::ball_poled_y(r, Vec3::new(0.0, 0.0, 0.0), tol()),
            tol(),
        );
        for i in 0..60 {
            let w = 1.5 * r;
            let s = if i % 2 == 0 {
                let d = [11.0, 15.0, 30.0, 100.0, 1e3, 1e4, 1e5, 1e6][i / 2 % 8] * eps();
                if d > r { continue }
                if i % 4 == 0 { block((-w, w), (r - d, w), (-w, w)) } else { block((-w, w), (-w, d - r), (-w, w)) }
            } else {
                let mut q = || { let x = g.r(-1.2, 0.6) * r; (x, x + g.r(0.2, 1.5) * r) };
                block(q(), q(), q())
            };
            let m = places(i % 2);
            let Some((b, s)) = set_up(|| (by(&ball, &m), by(&s, &m))) else { continue };
            for f in [topo::subtract as Op, topo::intersect, topo::union] {
                let got = catch_unwind(AssertUnwindSafe(|| f(&b, &s, tol())));
                match got {
                    Err(_) => out += &format!("{r} {i} PANIC\n"),
                    Ok(Err(x)) => out += &format!("{r} {i} {x:?}\n"),
                    Ok(Ok(x)) => {
                        let v = x.body().map(|b| volume("ball", &b.body).map(|v| (v.0.to_bits(), v.2.to_bits())));
                        out += &format!("{r} {i} {v:?} {}\n", x.body().map_or(0, |b| format!("{:?}", b.body).len()));
                    }
                }
            }
        }
    }
    std::fs::write(std::env::var("RH7_BALLS").unwrap(), out).unwrap();
}

/// Round 2: a brick with an edge along a diameter of the body in any
/// direction, ending on the wall, `off` from the centre.
#[test]
fn b_edges_along_a_diameter() {
    if !on() {
        return;
    }
    for (a, c) in [(1.0, 1.0), (1.0, 1.5), (1.5, 1.0), (1.0, 10.0), (10.0, 1.0)] {
        let mut t = Table::default();
        let mut g = Rng(0x1234_5678_9ABC_DEF1);
        let e = egg((a, c));
        for i in 0..36 {
            let u = match i % 3 { 0 => g.unit(), 1 => Vec3::unit_x(), _ => Vec3::unit_y() };
            let side = u.cross(g.unit()).normalize();
            let side = match i % 3 { 1 => Vec3::unit_y(), 2 => Vec3::unit_x(), _ => side };
            let end = 1.0 / Vec3::new(u.x / a, u.y / c, u.z / a).norm();
            let off = [1e-17, 1e-13, 1e-12, 1e-11][i / 3 % 4];
            let r = 2.0 * a.max(c);
            let m = frame(u, side, Point3::origin() + side * off);
            for (n, x) in [("ends on the wall", (-r, end)), ("goes through", (-r, r)), ("one end in", (0.0, r)), ("starts on it", (-end, r))] {
                let Some(b) = set_up(|| by(&block(x, (0.0, r), (0.0, r)), &m)) else { t.add("passed over".into()); continue };
                four(&mut t, n, (i % 3) as f64, &format!("({a},{c}) {i} off {off}"), (&e, &b), None);
            }
        }
        println!("== ({a}, {c})");
        t.print();
    }
}
