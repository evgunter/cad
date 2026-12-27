//! Review probes: a torus beside a carrier of another axis.
#![allow(warnings, clippy::all)]
#[path = "../shared/tol.rs"]
pub mod tol_;
pub mod shared { pub use crate::tol_ as tol; }
#[path = "../no_tangent_curve_is_an_answer_only_where_a_pose_is_decided.rs"]
mod pr_rows;
use geom::{ConeSlope, Frame, Radius, RingTorus, Surface};
use geom_brep::{CoaxialRead, coaxial_tangent, shown_off_every_tube_circle, tangent_nowhere};
use geom_core::k_stats::Bracket;
use geom_core::test_support::fixture_lever;
use geom_core::{Band, Decide, Interval, Point3, Real, Tol, Vec3};
use std::collections::BTreeMap;

const E: f64 = 1e-9;
fn band() -> Band { Band::linear_at(Tol::witness(), E).unwrap() }

struct Rng(u64);
impl Rng {
    fn u(&mut self) -> f64 {
        self.0 ^= self.0 << 13; self.0 ^= self.0 >> 7; self.0 ^= self.0 << 17;
        (self.0 >> 11) as f64 / (1u64 << 53) as f64
    }
    fn r(&mut self, a: f64, b: f64) -> f64 { a + (b - a) * self.u() }
    fn s(&mut self) -> f64 { if self.u() < 0.5 { -1.0 } else { 1.0 } }
    fn pick<T: Copy>(&mut self, xs: &[T]) -> T { xs[((self.u() * xs.len() as f64) as usize).min(xs.len() - 1)] }
}
#[derive(Clone, Copy, Debug, PartialEq, Eq, PartialOrd, Ord)]
enum Kind { Ball, Rod, Ring, Cone }
/// ring (R, r) upright at (1,2,3); partner at `at` from its centre, axis leaning `lean` out of z toward azimuth `az`.
/// size = [radius] / [R2, r2] / [half angle]
/// [R, r, x, y, z, lean, az, s0, s1]
type P = [f64; 9];
fn ring_of<T: Decide>(at: [T; 3], axis: Vec3<T>, across: Vec3<T>, big: T, small: T) -> Surface<T> {
    Surface::Torus { frame: Frame::new(Point3::new(at[0], at[1], at[2]), axis, across), ring: RingTorus::fixture(big, small, Tol::witness()) }
}
fn pair<T: Decide>(kind: Kind, p: [T; 9]) -> (Surface<T>, Surface<T>) {
    let f = T::from_f64;
    let c = [f(1.0), f(2.0), f(3.0)];
    let ring = ring_of(c, Vec3::new(T::zero(), T::zero(), T::one()), Vec3::new(T::one(), T::zero(), T::zero()), p[0], p[1]);
    let at = [c[0] + p[2], c[1] + p[3], c[2] + p[4]];
    let (sl, cl, sa, ca) = (p[5].sin(), p[5].cos(), p[6].sin(), p[6].cos());
    let axis = Vec3::new(sl * ca, sl * sa, cl);
    let across = Vec3::new(-sa, ca, T::zero());
    let frame = Frame::new(Point3::new(at[0], at[1], at[2]), axis, across);
    let other = match kind {
        Kind::Ball => Surface::Sphere { frame, radius: Radius::fixture(p[7], Tol::witness()) },
        Kind::Rod => Surface::Cylinder { frame, radius: Radius::fixture(p[7], Tol::witness()) },
        Kind::Ring => ring_of(at, axis, across, p[7], p[8]),
        Kind::Cone => Surface::Cone { frame, slope: ConeSlope::fixture_half_angle(p[7]) },
    };
    (ring, other)
}
#[derive(Clone, Copy, Debug, PartialEq, Eq, PartialOrd, Ord)]
enum Said { Along, ClearPlace, ClearCoax, ClearGap, Unread, Undecided }
impl Said { fn clear(self) -> bool { matches!(self, Said::ClearPlace | Said::ClearCoax | Said::ClearGap) } }
fn door<T: Decide>(a: &Surface<T>, b: &Surface<T>) -> Said {
    if shown_off_every_tube_circle(a, b, band()) { return Said::ClearPlace; }
    match coaxial_tangent(a, b, fixture_lever(T::from_f64(10.0)), band()) {
        Ok(CoaxialRead::Along(_)) => Said::Along,
        Ok(CoaxialRead::NoCurve) => Said::ClearCoax,
        Ok(CoaxialRead::OffAxis) => match tangent_nowhere(a, b, band()) { Ok(true) => Said::ClearGap, Ok(false) => Said::Unread, Err(_) => Said::Undecided },
        Ok(CoaxialRead::Unread) => Said::Unread,
        Err(_) => Said::Undecided,
    }
}
fn both<T: Decide>(kind: Kind, p: [T; 9]) -> Said {
    let (a, b) = pair(kind, p);
    let (x, y) = (door(&a, &b), door(&b, &a));
    if x.clear() != y.clear() { ORDER.fetch_add(1, std::sync::atomic::Ordering::Relaxed); println!("ORDER {kind:?} {x:?} {y:?}"); }
    x
}
static ORDER: std::sync::atomic::AtomicU32 = std::sync::atomic::AtomicU32::new(0);

// ---- an oracle of the critical values, from nothing of the crate
fn dist(kind: Kind, p: &P, phi: f64, branch: usize) -> f64 {
    let q = [p[0] * phi.cos() - p[2], p[0] * phi.sin() - p[3], -p[4]];
    let (sl, cl, sa, ca) = (p[5].sin(), p[5].cos(), p[6].sin(), p[6].cos());
    let d = [sl * ca, sl * sa, cl];
    let h = q[0] * d[0] + q[1] * d[1] + q[2] * d[2];
    let f = [q[0] - d[0] * h, q[1] - d[1] * h, q[2] - d[2] * h];
    let rho = (f[0] * f[0] + f[1] * f[1] + f[2] * f[2]).sqrt();
    match kind {
        Kind::Ball => (rho * rho + h * h).sqrt(),
        Kind::Rod => rho,
        Kind::Ring => { let s = if branch == 0 { rho - p[7] } else { rho + p[7] }; (s * s + h * h).sqrt() }
        Kind::Cone => { let (s, c) = p[7].sin_cos(); if branch == 0 { rho * c - h * s } else { rho * c + h * s } }
    }
}
fn criticals(kind: Kind, p: &P) -> Vec<f64> {
    let n = 1440; let tau = std::f64::consts::TAU;
    let mut out = vec![];
    for b in 0..2 {
        if b == 1 && matches!(kind, Kind::Ball | Kind::Rod) { break; }
        let g = |x: f64| dist(kind, p, x, b);
        let v: Vec<f64> = (0..n).map(|i| g(tau * i as f64 / n as f64)).collect();
        for i in 0..n {
            let (l, m, r) = (v[(i + n - 1) % n], v[i], v[(i + 1) % n]);
            for sign in [1.0, -1.0] {
                if sign * m <= sign * l && sign * m <= sign * r {
                    let (mut a, mut c) = (tau * (i as f64 - 1.0) / n as f64, tau * (i as f64 + 1.0) / n as f64);
                    for _ in 0..90 { let (x, y) = (a + (c - a) * 0.382, a + (c - a) * 0.618); if sign * g(x) < sign * g(y) { c = y } else { a = x } }
                    out.push(g(0.5 * (a + c)).abs());
                }
            }
        }
    }
    out
}
fn crit_gap(kind: Kind, p: &P) -> f64 {
    let levels = match kind { Kind::Ball | Kind::Rod => [p[1] + p[7], (p[1] - p[7]).abs()], Kind::Ring => [p[1] + p[8], (p[1] - p[8]).abs()], Kind::Cone => [p[1]; 2] };
    criticals(kind, p).iter().flat_map(|d| levels.map(|l| (d - l).abs())).fold(f64::INFINITY, f64::min)
}
fn draw(rng: &mut Rng, kind: Kind) -> P {
    let big = rng.pick(&[1.0, 1.0, 0.3, 40.0]);
    let small = big * rng.pick(&[0.05, 0.25, 0.6, 0.95]);
    let s0 = match kind { Kind::Cone => rng.r(0.1, 1.45), Kind::Ring => big * rng.r(0.2, 2.0), _ => big * rng.r(0.05, 1.5) };
    let lean = rng.pick(&[0.0, 1.0, std::f64::consts::FRAC_PI_2]);
    let lean = if lean == 1.0 { rng.r(0.0, 3.1) } else { lean };
    let span = rng.pick(&[0.3, 1.0, 2.0]) * big;
    let mut p = [big, small, rng.r(-span, span), rng.r(-span, span), rng.pick(&[0.0, 1.0]) * rng.r(-span, span), lean, rng.r(0.0, 6.2), s0, 0.0];
    if kind == Kind::Ring { p[8] = p[7] * rng.r(0.05, 0.9); }
    p
}
fn n_of(d: usize) -> usize { std::env::var("RV_N").ok().and_then(|v| v.parse().ok()).unwrap_or(d) }
fn seed() -> u64 { std::env::var("RV_SEED").ok().and_then(|v| v.parse().ok()).unwrap_or(0x9E3779B97F4A7C15) }

/// Claim 4: a pair whose radius is tuned to a critical value of its own, at `f64` and over boxes.
#[test]
fn a_gap_tuned_to_a_level_is_never_clear() {
    let mut rng = Rng(seed());
    let mut tally: BTreeMap<(Kind, &str, i32, Said), u32> = BTreeMap::new();
    let mut bad = 0;
    for kind in [Kind::Ball, Kind::Rod, Kind::Ring, Kind::Cone] {
        for _ in 0..n_of(400) {
            let mut p = draw(&mut rng, kind);
            let cs = criticals(kind, &p);
            if cs.is_empty() { continue; }
            let d = rng.pick(&cs);
            let delta = rng.pick(&[0.0, 0.3, 0.9, 3.0, 8.0, 30.0, 1e6]) * E * rng.s();
            let want = d + delta;
            let (slot, other, cap) = match kind { Kind::Ring => (8, 1, p[7] * 0.99), Kind::Cone => (1, 1, p[0] * 0.99), _ => (7, 1, f64::INFINITY) };
            let tries: Vec<f64> = if kind == Kind::Cone { vec![want] } else { vec![want - p[other], p[other] + want, p[other] - want] };
            let ok: Vec<f64> = tries.into_iter().filter(|&r| r > 1e-3 && r < cap).collect();
            if ok.is_empty() { continue; }
            p[slot] = rng.pick(&ok);
            let gap = crit_gap(kind, &p);
            // the gap's own word, whatever the door says first
            let (a, b) = pair(kind, p);
            let word = |a: &Surface<f64>, b: &Surface<f64>| match kind {
                Kind::Ring | Kind::Cone => match tangent_nowhere(a, b, band()) { Ok(true) => Said::ClearGap, Ok(false) => Said::Unread, Err(_) => Said::Undecided },
                _ => match coaxial_tangent(a, b, fixture_lever(10.0), band()) { Ok(CoaxialRead::NoCurve) => Said::ClearCoax, Ok(CoaxialRead::Along(_)) => Said::Along, Ok(_) => Said::Unread, Err(_) => Said::Undecided },
            };
            for (a, b) in [(&a, &b), (&b, &a)] {
                let w = word(a, b);
                *tally.entry((kind, "f64", (delta.abs() / E).round() as i32, w)).or_default() += 1;
                if w.clear() && gap < 0.999 * E { bad += 1; println!("F64 CLEAR AT A TOUCH {kind:?} gap {gap:e} {p:?} {w:?}"); }
            }
            // over a box of the tuned radius, and one more number
            for w in [1e-9, 1e-6, 1e-3] {
                let mut q: [Interval; 9] = p.map(Interval::from_f64);
                let off = rng.r(-0.9, 0.9) * w;
                q[slot] = Interval::from_bounds(p[slot] - w + off, p[slot] + w + off);
                let k = rng.pick(&[2usize, 3, 4, 5]);
                q[k] = Interval::from_bounds(p[k] - w * 0.5, p[k] + w * 0.5);
                if q[slot].map_lo() <= 0.0 { continue; }
                let (a, b) = pair(kind, q);
                let clear = match kind { Kind::Ring | Kind::Cone => matches!(tangent_nowhere(&a, &b, band()), Ok(true)), _ => matches!(coaxial_tangent(&a, &b, fixture_lever(Interval::from_f64(10.0)), band()), Ok(CoaxialRead::NoCurve)) };
                *tally.entry((kind, "box", w.log10().round() as i32, if clear { Said::ClearGap } else { Said::Unread })).or_default() += 1;
                if clear && gap < 0.999 * E { bad += 1; println!("BOX CLEAR OVER A TOUCH {kind:?} w {w:e} gap {gap:e} {p:?}"); }
            }
        }
    }
    for (k, v) in &tally { println!("{k:?} {v}"); }
    assert_eq!(bad, 0);
    assert_eq!(ORDER.load(std::sync::atomic::Ordering::Relaxed), 0);
}
fn mints(kind: Kind, q: &[Interval; 9]) -> bool {
    use geom_core::test_support::RawEnds as _;
    let ok = |a: Interval, b: Interval| b.lo() > 1e-7 && a.lo() - b.hi() > 1e-7;
    ok(q[0], q[1]) && q[7].lo() > 1e-7 && (kind != Kind::Ring || ok(q[7], q[8])) && (kind != Kind::Cone || q[7].hi() < 1.5)
}
trait Lo { fn map_lo(&self) -> f64; }
impl Lo for Interval { fn map_lo(&self) -> f64 { use geom_core::test_support::RawEnds as _; self.lo() } }

/// The pairs that do touch along a curve: which, and the parameters of the touch.
fn touching(rng: &mut Rng) -> (Kind, P, &'static str) {
    let big = rng.pick(&[1.0, 0.3, 7.0, 300.0]); let small = big * rng.pick(&[0.01, 0.25, 0.7, 0.97]);
    let t = rng.r(0.0, 6.28); let (s, c) = t.sin_cos();
    let hp = std::f64::consts::FRAC_PI_2;
    let mut p = [big, small, 0.0, 0.0, 0.0, 0.0, 0.0, 0.0, 0.0];
    match rng.pick(&[0, 1, 2, 3, 4, 5, 6, 7]) {
        0 => { p[2] = big * c; p[3] = big * s; p[5] = rng.r(0.0, 3.0); p[7] = small; (Kind::Ball, p, "ball in tube") }
        1 => { let l = rng.r(-3.0, 3.0); p[2] = big * c - s * l; p[3] = big * s + c * l; p[5] = hp; p[6] = t + hp; p[7] = small; (Kind::Rod, p, "rod down tube") }
        // rings that share a circle of the tube: core tangent at the same point, turned about the tangent by `w`
        2 => { let r2 = small / rng.r(0.05, 0.95); let w = rng.pick(&[0.0, std::f64::consts::PI, 0.7, 2.1, 1e-3]);
            // centre at foot + r2*(direction in the plane square to the tangent)
            let dir = [c * w.cos(), s * w.cos(), w.sin()];
            p[2] = big * c + r2 * dir[0]; p[3] = big * s + r2 * dir[1]; p[4] = r2 * dir[2];
            // axis = tangent x dir
            let tn = [-s, c, 0.0]; let ax = [tn[1] * dir[2] - tn[2] * dir[1], tn[2] * dir[0] - tn[0] * dir[2], tn[0] * dir[1] - tn[1] * dir[0]];
            p[5] = ax[2].clamp(-1.0, 1.0).acos(); p[6] = ax[1].atan2(ax[0]);
            // clamp loses digits near 0: exact there
            if w == 0.0 { p[5] = std::f64::consts::PI; p[6] = 0.0; } if w == std::f64::consts::PI { p[5] = 0.0; p[6] = 0.0; p[4] = 0.0; }
            p[7] = r2; p[8] = small; (Kind::Ring, p, "rings on one tube circle") }
        3 => { p[7] = if rng.u() < 0.5 { big - small } else { big + small }; p[4] = rng.r(-1.0, 1.0); (Kind::Rod, p, "coaxial rod") }
        4 => { p[4] = rng.r(-1.0, 1.0) * big; let d = (big * big + p[4] * p[4]).sqrt(); p[7] = if rng.u() < 0.5 { d - small } else { d + small }; (Kind::Ball, p, "ball on the axis") }
        5 => { p[7] = rng.r(0.1, 1.4); let (sn, cs) = p[7].sin_cos(); // apex height so that the cone's ray touches the tube: |R cos - h sin| = r, h = -z
            let h = (big * cs - small * rng.s()) / sn; p[4] = -h; (Kind::Cone, p, "coaxial cone") }
        6 => { p[7] = big * rng.r(0.8, 1.2); p[4] = rng.r(-0.2, 0.2) * big; let d = ((p[7] - big).powi(2) + p[4] * p[4]).sqrt(); p[8] = if d > small * 1.01 { d - small } else { small - d }; if p[8] <= 1e-3 { p[7] = big; p[4] = 0.0; p[8] = small; } (Kind::Ring, p, "coaxial rings") }
        _ => { p[7] = big; p[8] = small; (Kind::Ring, p, "one ring") }
    }
}
/// Claims 1, 2, 3, 5: at the touch, and over boxes that hold it, the door is never clear;
/// boxes beside it, where clear, are clear at their members.
#[test]
fn a_box_that_holds_a_touch_along_a_curve_is_never_clear() {
    let mut rng = Rng(seed() ^ 77);
    let mut tally: BTreeMap<(&str, &str, Said), u32> = BTreeMap::new();
    let (mut bad, mut soft) = (0, 0);
    for _ in 0..n_of(4000) {
        let (kind, p, what) = touching(&mut rng);
        if p[7] <= 0.0 || (kind == Kind::Ring && !(p[8] > 0.0 && p[8] < p[7])) { continue; }
        if !mints(kind, &p.map(Interval::from_f64)) { continue; }
        let at = both(kind, p);
        *tally.entry((what, "at", at)).or_default() += 1;
        if at.clear() { bad += 1; println!("CLEAR AT THE TOUCH {what} {at:?} {p:?}"); }
        // a box with the touch inside, some of the numbers wide
        let w = rng.pick(&[1e-13, 1e-10, 1e-9, 1e-8, 1e-6, 1e-3, 1e-1]) * p[0].min(1.0);
        let mut q = p.map(Interval::from_f64);
        for k in [2usize, 3, 4, 5, 7, 8, 1] {
            if rng.u() < 0.4 { let off = rng.r(-1.0, 1.0) * w; q[k] = Interval::from_bounds(p[k] - w + off, p[k] + w + off); }
        }
        if !mints(kind, &q) { continue; }
        let over = both(kind, q);
        *tally.entry((what, "holds it", over)).or_default() += 1;
        if over.clear() { bad += 1; println!("CLEAR OVER THE TOUCH {what} {over:?} w {w:e} {p:?}"); }
        // a box beside: one number moved off by m, half width h < m
        let k = rng.pick(&[2usize, 3, 4, 5, 7, 8, 1]);
        let m = rng.pick(&[3e-10, 2e-9, 1.2e-8, 1e-7, 1e-5, 1e-2]) * rng.s() * p[0].min(1.0); let h = m.abs() * rng.pick(&[0.0, 0.2, 0.9]);
        let mut c = p; c[k] += m;
        
        let mut q = c.map(Interval::from_f64); q[k] = Interval::from_bounds(c[k] - h, c[k] + h);
        if !mints(kind, &q) { continue; }
        let over = both(kind, q);
        *tally.entry((what, "beside", over)).or_default() += 1;
        if over.clear() {
            for f in [-1.0, -0.5, 0.0, 0.3, 1.0] {
                let mut x = c; x[k] += f * h;
                let word = both(kind, x);
                if word == Said::Along { bad += 1; println!("BOX CLEAR, MEMBER ALONG {what} {k} {x:?}"); }
                if !word.clear() { soft += 1; if soft < 20 { println!("BOX {over:?}, MEMBER {word:?} {what} k {k} m {m:e} h {h:e} f {f}"); } }
            }
        }
    }
    for (k, v) in &tally { println!("{k:?} {v}"); }
    println!("soft {soft}");
    assert_eq!(bad, 0);
}
/// Claim 2: how near the touch a leaning, raised, thicker rod is said clear, against how far it departs.
#[test]
fn how_far_a_rod_ruled_out_departs() {
    for big in [1.0, 10.0, 1000.0] {
        let r = 0.25;
        for k in 0..12 {
            let lean = 10f64.powf(-13.0 + k as f64);
            let p = [big, r, big, 0.0, 0.0, std::f64::consts::FRAC_PI_2 + lean, std::f64::consts::FRAC_PI_2, r, 0.0];
            let (a, b) = pair(Kind::Rod, p);
            // departure of the tube's circle at the foot from the rod: r(1 - cos) at worst; of a run of length 1 along it
            let at_circle = r * lean * lean / 2.0; let over_one = lean;
            let coax = coaxial_tangent(&a, &b, fixture_lever(10.0), band()).map(|_| ()).map_err(|_| ());
            println!("R {big} lean {lean:e}: {:?}; circle parts {at_circle:e}, 1 m on {over_one:e}; gap by {coax:?}", door(&a, &b));
        }
    }
}
/// What the reading records: no escalation left where it answers.
#[test]
fn a_shown_pair_leaves_no_escalation() {
    let mut rng = Rng(seed() ^ 5);
    let (mut shown, mut left, mut notshown_left) = (0, 0, 0);
    let mut forms: BTreeMap<String, u32> = BTreeMap::new();
    for _ in 0..n_of(4000) {
        let (kind, p, what) = touching(&mut rng);
        if !matches!(kind, Kind::Ball | Kind::Rod) || p[7] <= 0.0 { continue; }
        let mut q = p.map(Interval::from_f64);
        for k in [2usize, 3, 4, 5, 7, 1] { if rng.u() < 0.5 { let m = rng.pick(&[0.0, 5e-9, 1e-3, 1e-2]); let h = rng.pick(&[0.0, 1e-9, 5e-3]); q[k] = Interval::from_bounds(p[k] + m - h, p[k] + m + h); } }
        if !mints(kind, &q) { continue; }
        let (a, b) = pair(kind, q);
        let br = Bracket::open();
        let s = shown_off_every_tube_circle(&a, &b, band());
        let rec = br.finish();
        if s { shown += 1; if !rec.escalations.is_empty() { left += 1; } *forms.entry(format!("{:?}", rec.verdicts.iter().map(|v| format!("{v:?}")).collect::<Vec<_>>())).or_default() += 1; }
        else if !rec.escalations.is_empty() || !rec.verdicts.is_empty() || !rec.marks.is_empty() { notshown_left += 1; }
    }
    println!("shown {shown}, with an escalation {left}, not shown and left something {notshown_left}"); for (f, n) in forms.iter().take(6) { println!("{n} {f}"); }
    assert_eq!((left, notshown_left), (0, 0));
    assert!(shown > 100);
}
/// Claim 5, the gap's record: a clear gap that leaves an escalation beside its answer.
#[test]
fn a_clear_gap_leaves_no_escalation() {
    let mut rng = Rng(seed() ^ 11);
    let mut tally: BTreeMap<(Kind, i32, &str, String), u32> = BTreeMap::new();
    let mut shown = 100;
    for kind in [Kind::Ring, Kind::Cone] {
        for _ in 0..n_of(600) {
            let mut p = draw(&mut rng, kind);
            if kind == Kind::Ring && rng.u() < 0.5 { let cs = criticals(kind, &p); if cs.is_empty() { continue; } let t = rng.pick(&cs) - p[1] + rng.pick(&[1.2e-8, 1e-7, 1e-6, 1e-4]) * rng.s(); if t > 1e-3 && t < 0.99 * p[7] { p[8] = t; } }
            for w in [0.0, 1e-9, 1e-6, 1e-4, 1e-3, 1e-2] {
                let mut q = p.map(Interval::from_f64);
                for k in [2usize, 3, 4] { q[k] = Interval::from_bounds(p[k] - w, p[k] + w); }
                if !mints(kind, &q) { continue; }
                let (a, b) = pair(kind, q);
                let mut words = vec![];
                for (a, b) in [(&a, &b), (&b, &a)] {
                    let br = Bracket::open(); let r = tangent_nowhere(a, b, band()); let rec = br.finish();
                    let word = match r { Ok(true) => "clear", Ok(false) => "tangent", Err(_) => "undecided" };
                    let left = !rec.escalations.is_empty();
                    *tally.entry((kind, if w == 0.0 { -99 } else { w.log10().round() as i32 }, word, rec.escalations.iter().map(|e| format!("{:?}", e.predicate())).collect::<std::collections::BTreeSet<_>>().into_iter().collect::<Vec<_>>().join("+"))).or_default() += 1;
                    if word != "undecided" && left && shown < 6 { shown += 1; println!("{word} WITH ESCALATIONS {kind:?} w {w:e} {p:?}: {} of them, first {:?}", rec.escalations.len(), rec.escalations[0]); }
                    words.push((word, rec.verdicts, rec.escalations.len()));
                }
                if words[0].0 != words[1].0 { println!("ORDER {kind:?} {w:e} {} {}", words[0].0, words[1].0); }
            }
        }
    }
    for (k, v) in &tally { println!("{k:?} {v}"); }
}

/// What a pair left undecided costs the new question, against what the coaxial reading alone cost.
#[test]
fn what_an_undecided_gap_costs() {
    let mut rng = Rng(5);
    for (what, w) in [("rings on one tube circle", 1e-6), ("rings on one tube circle", 1e-3), ("rings on one tube circle", 0.0)] {
        for _ in 0..4 {
            let (kind, p) = loop { let (k, p, n) = touching(&mut rng); if n == what && mints(k, &p.map(Interval::from_f64)) { break (k, p); } };
            let mut q = p.map(Interval::from_f64); q[2] = Interval::from_bounds(p[2] - w, p[2] + w);
            let (a, b) = pair(kind, q);
            let t = std::time::Instant::now(); let r = coaxial_tangent(&a, &b, fixture_lever(Interval::from_f64(10.0)), band()).is_ok(); let old = t.elapsed();
            let t = std::time::Instant::now(); let r2 = tangent_nowhere(&a, &b, band()).map_err(|e| format!("{e:?}").chars().take(90).collect::<String>()); let new = t.elapsed();
            println!("{what} w {w:e} coaxial {old:?} gap {new:?} {r2:?}");
        }
    }
}
