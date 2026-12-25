//! Review probes of PR 11235 (never merged). `PROBE_OUT` names a directory
//! that takes one line per reading, to compare two builds.
#![allow(clippy::all, clippy::pedantic, clippy::unwrap_used, clippy::panic, missing_docs)]

use std::collections::BTreeMap;
use std::fmt::Write as _;

use geom::{Curve3, StoresFoot};
use geom_core::sym::{ParamSymbol, with_session_retry};
use geom_core::test_support::RawEnds as _;
use geom_core::{Band, Interval, Point3, Size, Sym, SymBudget, SymRetry, SymRules, UnitVec3, Vec3};

use geom_brep::curve_pair::{self, Hit, MeetFault, Span, meet};
use geom_brep::curve_pair::pose::run_left_open;
use std::sync::atomic::{AtomicUsize, Ordering::Relaxed};
static MISSED: AtomicUsize = AtomicUsize::new(0);
static MADE: AtomicUsize = AtomicUsize::new(0);
static FALSE: AtomicUsize = AtomicUsize::new(0);
static MIDOUT: AtomicUsize = AtomicUsize::new(0);
static SENSE: AtomicUsize = AtomicUsize::new(0);
static LEFT: AtomicUsize = AtomicUsize::new(0);
static LEFTF: AtomicUsize = AtomicUsize::new(0);

struct Rng(u64);
impl Rng {
    fn next(&mut self) -> u64 {
        self.0 = self.0.wrapping_add(0x9e37_79b9_7f4a_7c15);
        let mut z = self.0;
        z = (z ^ (z >> 30)).wrapping_mul(0xbf58_476d_1ce4_e5b9);
        z = (z ^ (z >> 27)).wrapping_mul(0x94d0_49bb_1331_11eb);
        z ^ (z >> 31)
    }
    fn below(&mut self, n: usize) -> usize {
        (self.next() % n as u64) as usize
    }
    fn unit(&mut self) -> f64 {
        (self.next() >> 11) as f64 / (1u64 << 53) as f64
    }
    fn range(&mut self, a: f64, b: f64) -> f64 {
        a + (b - a) * self.unit()
    }
    fn log(&mut self, a: f64, b: f64) -> f64 {
        self.range(a.ln(), b.ln()).exp()
    }
}

/// What a pair of spans says: a run, meetings alone, or a refusal, its fault
/// final or not, and whether the last logged escalation is.
#[derive(Clone, Copy, Debug, PartialEq, Eq, PartialOrd, Ord)]
enum Said {
    Run,
    Points(usize),
    No { overlap: bool, last: bool, logged_last: bool },
}

fn say<T: StoresFoot + geom_core::Bounds>(a: &Span<'_, T>, b: &Span<'_, T>, band: Band) -> Said {
    let bracket = geom_core::k_stats::Bracket::open();
    let met = meet(a, b, band);
    let log = bracket.finish().escalations;
    match met {
        Ok(m) if m.shares_a_run() => {
            let on = m.points.iter().any(|p| matches!((p.on_a, p.on_b), (Hit::On { t: x, .. }, Hit::On { t: y, .. }) if {
                let inside = |t: T, (lo, hi): (T, T)| t.hi() > lo.lo() && t.lo() < hi.hi();
                inside(x, a.params()) && inside(y, b.params())
            }));
            if !on { MIDOUT.fetch_add(1, Relaxed); }
            Said::Run
        }
        Ok(m) => Said::Points(m.points.len()),
        Err(why) => {
            let (overlap, last) = match why.fault {
                MeetFault::Escalated(open) => (
                    open.predicate == Some(curve_pair::EdgePairPose::Overlap.erased()),
                    open.terminal_sliver,
                ),
                _ => (false, false),
            };
            Said::No { overlap, last, logged_last: log.last().is_some_and(|l| l.source.terminal_sliver) }
        }
    }
}

/// `a` from `(a0, 0)` along `+x` by `la`, `b` from `(b0, off)` at angle `tilt`
/// by `lb`, the whole turned by `turned` and moved by `far`; `flip` states `b`
/// from its other end. The box moves by `how`.
#[derive(Clone, Copy, Debug)]
struct Draw {
    la: f64,
    b0: f64,
    off: f64,
    tilt: f64,
    lb: f64,
    turned: f64,
    far: [f64; 3],
    flip: bool,
    how: usize,
}

const HOWS: usize = 6;

impl Draw {
    fn read<T: StoresFoot + geom_core::Bounds>(&self, s: T, band: Band) -> [Said; 2] {
        let (k, zero) = (T::from_f64, T::zero());
        let unit = |angle: f64, sign: f64| {
            let (sin, cos) = angle.sin_cos();
            UnitVec3::new(
                Vec3::new(k(sign * cos), k(sign * sin), zero),
                geom_core::test_support::StandIn::Reading,
                Band::new(1e-9, 1e-8).unwrap(),
            )
            .unwrap()
        };
        let u = unit(self.turned, 1.0);
        let v = unit(self.turned + self.tilt, 1.0);
        let (sin, cos) = self.turned.sin_cos();
        let from = Point3::new(k(self.far[0]), k(self.far[1]), k(self.far[2]));
        let across = Vec3::new(k(-sin * self.off), k(cos * self.off), zero);
        // The parameter's part: a's start, a's stop, b along itself, b's start,
        // b's stop, or a shared corner (a's stop and b's start by one symbol).
        let (mut a0, mut a1, mut b0, mut b1) = (zero, k(self.la), zero, k(self.lb));
        let mut o2 = from + u.get() * k(self.b0) + across;
        match self.how {
            0 => a0 = a0 + s,
            1 => a1 = a1 + s,
            2 => o2 = o2 + v.get() * s,
            3 => b0 = b0 + s,
            4 => b1 = b1 + s,
            _ => {
                a1 = a1 + s;
                b0 = b0 + s;
            }
        }
        let first = Curve3::line(from, u);
        let (second, own) = if self.flip {
            (Curve3::line(o2, unit(self.turned + self.tilt, -1.0)), (zero - b1, zero - b0))
        } else {
            (Curve3::line(o2, v), (b0, b1))
        };
        let (a, b) = (Span::new(&first, (a0, a1)), Span::new(&second, own));
        let said = [say(&a, &b, band), say(&b, &a, band)];
        for (said, left) in said.into_iter().zip([run_left_open(&a, &b, band), run_left_open(&b, &a, band)]) {
            if let (Said::Points(_), Some(open)) = (said, left) {
                LEFT.fetch_add(1, Relaxed);
                if open.predicate == Some(curve_pair::EdgePairPose::Overlap.erased()) { LEFTF.fetch_add(1, Relaxed); }
            }
        }
        if let (Ok(m), Ok(n)) = (meet(&a, &b, band), meet(&b, &a, band)) {
            for m in [m, n] { if m.shares_a_run() {
                let want = if self.flip { curve_pair::Sense::Opposite } else { curve_pair::Sense::Same };
                if m.shared != Some(want) { SENSE.fetch_add(1, Relaxed); }
            } }
        }
        said
    }

    fn boxed(&self, w: f64, sym: bool, band: Band) -> [Said; 2] {
        over(w, sym, |s| self.read(s, band), |s| self.read(s, band))
    }

    /// The overlap's length along each line at `s`, by plain arithmetic.
    fn lengths(&self, s: f64) -> [f64; 2] {
        let m = |h: usize| if self.how == h { s } else { 0.0 };
        let c = if self.how == 5 { s } else { 0.0 };
        let (a0, a1) = (m(0), self.la + m(1) + c);
        let (b0, b1) = (m(3) + m(2) + c, self.lb + m(4) + m(2));
        let (sin, cos) = self.tilt.sin_cos();
        let x = |t: f64| self.b0 + t * cos;
        let y = |t: f64| (t - self.b0) * cos - self.off * sin;
        let common = |(p, q): (f64, f64), (r, t): (f64, f64)| {
            p.max(q).min(r.max(t)) - p.min(q).max(r.min(t))
        };
        [common((a0, a1), (x(b0), x(b1))), common((b0, b1), (y(a0), y(a1)))]
    }
}

fn over<R>(
    w: f64,
    sym: bool,
    plain: impl Fn(Interval) -> R,
    formed: impl Fn(Sym<Interval>) -> R,
) -> R {
    if !sym {
        return plain(Interval::from_bounds(-w, w));
    }
    let budget = SymBudget { max_terms: 4096, max_degree: 128 };
    let run = || {
        let s = Sym::param_over(ParamSymbol::new(1), Interval::from_bounds(-w, w), -w, w);
        formed(s)
    };
    with_session_retry(budget, SymRules::shipped(), SymRetry::kept_atom(), run).0
}

fn against(said: Said, member: Said) -> bool {
    matches!((said, member), (Said::Run, Said::Points(_)) | (Said::Points(_), Said::Run))
}

fn out(name: &str, text: &str) {
    if let Ok(dir) = std::env::var("PROBE_OUT") {
        std::fs::write(format!("{dir}/{name}.txt"), text).unwrap();
    }
}

fn count() -> usize {
    std::env::var("PROBE_N").ok().and_then(|n| n.parse().ok()).unwrap_or(2000)
}

/// Draws unlike the author's: `short` pairs, both spans about the escalation
/// long and tilted by up to the band over their length; else one long span and
/// a second about an end of it, inside it, or holding it, far from the origin.
fn draw(rng: &mut Rng, z: f64, short: bool) -> (Draw, f64) {
    if std::env::var("JOINT").is_ok() {
        // The second's start or stop within a few bands of an end of the first,
        // running on or folded back, short or long, tilted up to the band.
        let mut size = || if rng.below(2) == 0 { rng.range(0.3, 30.0) * z } else { rng.log(1e-3, 50.0) };
        let (la, lb) = (size(), size());
        let slip = [0.0, rng.range(-1.2, 1.2), rng.range(-14.0, 14.0)][rng.below(3)] * z;
        let b0 = [la + slip, la - lb + slip, slip, slip - lb][rng.below(4)];
        let (off, end) = (rng.range(-1.0, 1.0) * z, rng.range(-1.0, 1.0) * z);
        let tilt = ((end - off) / la.max(lb)).clamp(-1.2, 1.2);
        let w = [rng.log(1e-3 * z, 0.3 * z), rng.log(1e-6, 0.3)][rng.below(2)].min(0.3 * la.min(lb));
        let turned = [0.0, 0.7, 2.1][rng.below(3)];
        return (Draw { la, b0, off, tilt, lb, turned, far: [0.0; 3], flip: rng.below(2) == 0, how: rng.below(HOWS) }, w);
    }
    if std::env::var("TIGHT").is_ok() {
        // Both spans about the escalation long, crossing in a shallow X inside the zero.
        let lb = rng.range(9.7, 10.3) * z;
        let la = lb + rng.range(-0.3, 0.3) * z;
        let tilt = rng.range(-1.95, 1.95) * z / lb;
        let d = Draw { la, b0: 0.5 * (la - lb * tilt.cos()) + rng.range(-0.1, 0.1) * z, off: -0.5 * tilt.sin() * lb, tilt, lb,
            turned: [0.0, 0.7][rng.below(2)], far: [0.0; 3], flip: rng.below(2) == 0, how: rng.below(HOWS) };
        return (d, rng.log(1e-3 * z, 0.1 * z));
    }
    let flip = rng.below(2) == 0;
    let how = rng.below(HOWS);
    let turned = [0.0, 0.7, 2.1, -1.3][rng.below(4)];
    if short {
        let lb = rng.range(8.0, 12.0) * z;
        let la = [rng.range(8.0, 12.0) * z, rng.range(20.0, 60.0) * z, 1.0][rng.below(3)];
        let tilt = rng.range(-1.9, 1.9) * z / lb;
        let b0 = [rng.range(-3.0, 3.0) * z, 0.5 * (la - lb), la - lb + rng.range(-3.0, 3.0) * z]
            [rng.below(3)];
        let off = -0.5 * tilt * lb + rng.range(-0.2, 0.2) * z;
        let d = Draw { la, b0, off, tilt, lb, turned, far: [0.0; 3], flip, how };
        return (d, rng.log(1e-3 * z, 0.3 * z));
    }
    let la = [0.05, 2.0, 33.0, 400.0][rng.below(4)];
    let lb = match rng.below(4) {
        0 => rng.range(0.2, 3.0) * z,
        1 => rng.range(3.0, 40.0) * z,
        2 => rng.log(1e-2, 100.0),
        _ => la,
    };
    let slip = rng.range(-30.0, 30.0) * z;
    let b0 = [la + slip, slip - lb, slip, la - lb + slip, 0.4 * la, -0.5 * lb][rng.below(6)];
    let (off, end) = (rng.range(-1.0, 1.0) * z, rng.range(-1.0, 1.0) * z);
    let still = rng.below(2) == 0;
    let (off, tilt) = if still { (0.0, 0.0) } else { (off, (end - off) / la.max(lb)) };
    let far = if rng.below(3) == 0 { [812.0, -455.0, 97.0] } else { [0.0; 3] };
    let w = [rng.log(1e-2 * z, 30.0 * z), rng.log(1e-7, 1e-2), rng.range(0.1, 0.9)][rng.below(3)];
    let w = if matches!(how, 2) { w } else { w.min(0.3 * la) };
    let w = if matches!(how, 3 | 4 | 5) { w.min(0.3 * lb) } else { w };
    (Draw { la, b0, off, tilt, lb, turned, far, flip, how }, w)
}

fn hunt(name: &str, short: bool, z: f64) {
    let band = Band::new(z, 10.0 * z).unwrap();
    let mut rng = Rng(0x5eed ^ (z.to_bits()) ^ u64::from(short));
    let mut text = String::new();
    let (mut clash, mut orders, mut finals) = (0, 0, 0);
    let mut told: BTreeMap<String, usize> = BTreeMap::new();
    let (mut shown, mut turned) = (0, 0);
    let (mut last, mut last_turned) = (usize::MAX, usize::MAX);
    for n in 0..count() {
        let (d, w) = draw(&mut rng, z, short);
        let sym = n % 8 == 0;
        let said = d.boxed(w, sym, band);
        writeln!(text, "{n} box{} {said:?}", if sym { "S" } else { "I" }).unwrap();
        for i in 0..=8 {
            let s = w * (f64::from(i) / 4.0 - 1.0);
            let member = d.read::<f64>(s, band);
            writeln!(text, "{n} f{i} {member:?} L {:.4} {:.4} la {} lb {:.4e} b0-la {:.3} b0+lb {:.3} off {:.3} end {:.3} far {} how {}", d.lengths(s)[0]/z, d.lengths(s)[1]/z, d.la, d.lb, (d.b0-d.la)/z, (d.b0+d.lb)/z, d.off/z, (d.off+d.tilt*d.lb)/z, d.far[0], d.how).unwrap();
            if against(member[0], member[1]) {
                orders += 1;
                if turned < 6 && last_turned != n { last_turned = n; turned += 1; eprintln!("ORDER {name} eps {z:e} draw {n} {member:?} at {:.3e}, lengths {:?} e, {d:?}", s / z, d.lengths(s).map(|l| l / z)); }
            }
            let [x, y] = d.lengths(s);
            for (what, told) in [("box", said), ("member", member)] { for told in told {
                let missed = matches!(told, Said::Points(_)) && x.min(y) > 10.05 * z;
                let made = told == Said::Run && x.max(y) < 9.95 * z;
                if missed || made {
                    if missed { MISSED.fetch_add(1, Relaxed); } else { MADE.fetch_add(1, Relaxed); }
                    if what == "member" && FALSE.fetch_add(1, Relaxed) < 3 { eprintln!("FALSE member {told:?} lengths {:?} {d:?} s {s:e}", [x / z, y / z]); }
                }
            } }
            for (o, (said, member)) in said.into_iter().zip(member).enumerate() {
                if against(said, member) {
                    clash += 1;
                    if shown < 6 && last != n {
                        last = n;
                        shown += 1;
                        eprintln!(
                            "CLASH {name} eps {z:e} draw {n} sym {sym} order {o}: box {said:?} (w {:.4}e) member {member:?} at {:.4}e, \
                             lengths {:?} e, {d:?}",
                            w / z, s / z, d.lengths(s).map(|l| l / z)
                        );
                    }
                }
            }
        }
        for said in said {
            if let Said::No { overlap: true, last, logged_last } = said {
                finals += usize::from(last || logged_last);
            }
            *told.entry(format!("{said:?}")).or_default() += 1;
        }
    }
    eprintln!("{name} z {z:e}: box-member clashes {clash}, order clashes {orders}, final by length {finals}; {told:?}");
    out(&format!("{name}_{z:e}"), &text);
}

fn rso_short_a() { hunt("short", true, 1e-9); }
fn rso_short_b() { hunt("short", true, 1.37e-12); }
fn rso_long_a() { hunt("long", false, 1e-9); }
fn rso_long_b() { hunt("long", false, 1.37e-12); }

/// A wall split at a corner by `s`, the corner spelled in several ways and each
/// edge's direction normalized off its own ends, as a document would.
fn rso_corner_spellings() {
    fn told<T: StoresFoot + geom_core::Bounds>(s: T, spell: usize, back: (bool, bool), normed: bool) -> [Said; 2] {
        let (k, zero) = (T::from_f64, T::zero());
        let (sin, cos) = 0.7_f64.sin_cos();
        let at = |x: T| Point3::new(k(3.0) + k(cos) * x, k(sin) * x, zero);
        let c1 = k(2.0) + s;
        let c2 = match spell {
            0 => k(2.0) + s,
            1 => k(5.0) - (k(3.0) - s),
            2 => (k(4.0) + s + s) * k(0.5),
            3 => k(2.1) + s - k(0.1),
            _ => (k(6.0) + s * k(3.0)) / k(3.0),
        };
        let edge = |p: T, q: T, back: bool| {
            let (from, to, sign) = if back { (q, p, -1.0) } else { (p, q, 1.0) };
            let band = Band::new(1e-9, 1e-8).unwrap();
            let raw = if normed {
                (at(to) - at(from)).normalize()
            } else {
                Vec3::new(k(sign * cos), k(sign * sin), zero)
            };
            let unit = UnitVec3::new(raw, geom_core::test_support::StandIn::Reading, band).unwrap();
            let len = if normed { (at(to) - at(from)).norm() } else { q - p };
            (Curve3::line(at(from), unit), (zero, len))
        };
        let (c, own) = edge(zero, c1, back.0);
        let (d, other) = edge(c2, k(5.0), back.1);
        let (a, b) = (Span::new(&c, own), Span::new(&d, other));
        let band = Band::new(1e-9, 1e-8).unwrap();
        [say(&a, &b, band), say(&b, &a, band)]
    }
    let mut text = String::new();
    for normed in [false, true] {
        for spell in 0..5 {
            for w in [1e-9, 1e-8, 1e-7, 1e-6, 1e-5, 1e-4, 1e-3, 1e-2, 1e-1, 1.0] {
                for back in [(false, false), (true, false), (false, true), (true, true)] {
                    let point = told::<f64>(0.3 * w, spell, back, normed);
                    let boxed = over(w, true, |s| told(s, spell, back, normed), |s| told(s, spell, back, normed));
                    writeln!(text, "normed {normed} spell {spell} w {w:e} {back:?}: point {point:?} box {boxed:?}").unwrap();
                }
            }
        }
    }
    eprintln!("{text}");
    out("corner", &text);
}

/// Two arcs of one circle or ellipse, near the escalation: a box against its
/// members, and what the length refuses is final nowhere.
fn rso_arcs() {
    let z = 1e-9;
    let band = Band::new(z, 10.0 * z).unwrap();
    let mut rng = Rng(77);
    let (mut clash, mut finals, mut runs) = (0, 0, 0);
    let mut told: BTreeMap<String, usize> = BTreeMap::new();
    let mut text = String::new();
    for n in 0..count() / 4 {
        let r = [0.05, 1.0, 20.0][rng.below(3)];
        let thin = [1.0, 0.8, 0.3][rng.below(3)];
        let (p, q) = (rng.range(-1.0, 1.0), rng.range(1.2, 3.0));
        let len = rng.range(4.0, 25.0) * z / r;
        let far = rng.range(0.4, 2.0);
        let inside = rng.below(2) == 0;
        let (lo, hi) = if inside { (p + 0.4, p + 0.4 + len) } else { (q - len, q + far) };
        let how = rng.below(3);
        let w = rng.log(1e-3, 3.0) * z / r;
        fn arcs<T: StoresFoot + geom_core::Bounds>(s: T, (r, thin, how): (f64, f64, usize), at: [f64; 4], band: Band) -> [Said; 2] {
            let (k, o) = (T::from_f64, T::zero());
            let x = if how == 0 { s } else { o };
            let y = if how == 1 { s } else { o };
            let size = if how == 2 { k(r) * (k(1.0) + s) } else { k(r) };
            let c = if thin == 1.0 {
                Curve3::circle(Point3::new(o, k(0.25), o), Vec3::new(o, o, k(1.0)), Size::fixture(size), Vec3::new(k(1.0), o, o))
            } else {
                Curve3::ellipse(Point3::new(o, k(0.25), o), Vec3::new(o, o, k(1.0)), Size::fixture(size), Size::fixture(size * k(thin)), Vec3::new(k(1.0), o, o)).unwrap()
            };
            let a = Span::new(&c, (k(at[0]), k(at[1]) + x));
            let b = Span::new(&c, (k(at[2]) + y, k(at[3])));
            [say(&a, &b, band), say(&b, &a, band)]
        }
        let at = [p, q, lo, hi];
        let of = (r, thin, how);
        let sym = n % 4 == 0;
        let said = over(w, sym, |s| arcs(s, of, at, band), |s| arcs(s, of, at, band));
        writeln!(text, "{n} box {said:?}").unwrap();
        for i in 0..=4 {
            let member = arcs::<f64>(w * (f64::from(i) / 2.0 - 1.0), of, at, band);
            writeln!(text, "{n} f{i} {member:?}").unwrap();
            for (s, m) in said.into_iter().zip(member) {
                clash += usize::from(against(s, m));
                runs += usize::from(m == Said::Run);
            }
        }
        for s in said {
            if let Said::No { overlap: true, last, logged_last } = s {
                finals += usize::from(last || logged_last);
            }
            *told.entry(format!("{s:?}")).or_default() += 1;
        }
    }
    eprintln!("arcs: clashes {clash}, final by length {finals}, member runs {runs}; {told:?}");
    out("arcs", &text);
}

/// The corner as the kernel states a straight edge (`topo`'s `straight_edge::course`):
/// `line_through` its two vertices, its two planes' direction handed in or not, the
/// shared vertex named to both spans or not (`Span::joined`, the census).
fn rso_corner_through() {
    fn told<T: StoresFoot + geom_core::Bounds>(s: T, angle: f64, back: (bool, bool), planes: bool, joined: bool) -> [Said; 2] {
        let (k, zero) = (T::from_f64, T::zero());
        let (sin, cos) = angle.sin_cos();
        let band = Band::new(1e-9, 1e-8).unwrap();
        let at = |x: T| Point3::new(k(3.0) + k(cos) * x, k(sin) * x, zero);
        let (p, c, q) = (at(zero), at(k(2.0) + s), at(k(5.0)));
        let dir = planes.then(|| UnitVec3::squared(Vec3::new(zero, zero, k(1.0)).cross(Vec3::new(k(sin), k(-cos), zero))));
        let edge = |p, q, back: bool| {
            let read = geom_brep::line_through(dir, if back { (q, p) } else { (p, q) });
            (Curve3::Line(read.line), (zero, read.length))
        };
        let ((e, own), (f, other)) = (edge(p, c, back.0), edge(c, q, back.1));
        let (mut a, mut b) = (Span::new(&e, own), Span::new(&f, other));
        if joined {
            use geom_brep::curve_pair::SpanEnd::{Start, Stop};
            a = a.joined(if back.0 { Start } else { Stop }, c, band);
            b = b.joined(if back.1 { Stop } else { Start }, c, band);
        }
        [say(&a, &b, band), say(&b, &a, band)]
    }
    for planes in [false, true] { for joined in [false, true] { for angle in [0.0, 0.7, 2.1] {
        let mut line = format!("planes {planes} joined {joined} angle {angle}: answers of 8 by width");
        for w in [1e-7, 1e-6, 1e-5, 1e-4, 1e-3, 1e-2, 1e-1, 0.5] {
            for sym in [false, true] {
                let mut yes = 0;
                for back in [(false, false), (true, false), (false, true), (true, true)] {
                    let said = over(w, sym, |s| told(s, angle, back, planes, joined), |s| told(s, angle, back, planes, joined));
                    yes += said.iter().filter(|s| **s == Said::Points(1)).count();
                    if sym && w == 1e-3 && said.iter().any(|s| *s != Said::Points(1)) { write!(line, " [refused back {back:?}]").unwrap(); }
                }
                write!(line, " {}{yes}", if sym { "S" } else { "I" }).unwrap();
            }
        }
        eprintln!("{line}");
    } } }
}

/// Two edges end to end at one stored corner, no box: at `reach` metres along a
/// slanted line, `from` metres off the origin.
fn rso_far_corner() {
    for z in [1e-9, 1.37e-12] {
        let band = Band::new(z, 10.0 * z).unwrap();
        for from in [0.0, 10.0, 100.0, 1000.0] {
            let mut line = format!("eps {z:e}, {from} m from the origin, edges of 1/10/100/1000 m: answers of 60");
            for reach in [1.0, 10.0, 100.0, 1000.0] {
                let mut yes = 0;
                for i in 0..30 {
                    let a = 0.1 + 0.2 * f64::from(i);
                    let at = |x: f64| Point3::new(from + a.cos() * x, 0.7 * from + a.sin() * x, 0.0);
                    let (p, c, q) = (at(0.0), at(reach), at(2.0 * reach));
                    let (e, f) = (geom_brep::line_through(None, (p, c)), geom_brep::line_through(None, (c, q)));
                    let (ec, fc) = (Curve3::Line(e.line), Curve3::Line(f.line));
                    use geom_brep::curve_pair::SpanEnd::{Start, Stop};
                    let (a, b) = (Span::new(&ec, (0.0, e.length)).joined(Stop, c, band), Span::new(&fc, (0.0, f.length)).joined(Start, c, band));
                    yes += [say(&a, &b, band), say(&b, &a, band)].iter().filter(|s| **s == Said::Points(1)).count();
                }
                write!(line, " {yes}").unwrap();
            }
            eprintln!("{line}");
        }
    }
}

/// The boxes a bisection to depth 9 reads, stopping at an answer or a final
/// refusal, on draws whose whole box is refused.
fn rso_splits() {
    let z = 1e-9;
    let band = Band::new(z, 10.0 * z).unwrap();
    for short in [false, true] {
        let mut rng = Rng(4242);
        let (mut pairs, mut nodes, mut shut, mut open) = (0, 0usize, 0usize, 0usize);
        for _ in 0..count() {
            let (d, w) = draw(&mut rng, z, short);
            if !matches!(d.read(Interval::from_bounds(-w, w), band)[0], Said::No { .. }) { continue; }
            pairs += 1;
            let mut todo = vec![(-w, w, 0)];
            while let Some((lo, hi, depth)) = todo.pop() {
                nodes += 1;
                match d.read(Interval::from_bounds(lo, hi), band)[0] {
                    Said::No { last: true, .. } | Said::No { logged_last: true, .. } => shut += 1,
                    Said::No { .. } if depth == 9 => open += 1,
                    Said::No { .. } => { let m = 0.5 * (lo + hi); todo.push((lo, m, depth + 1)); todo.push((m, hi, depth + 1)); }
                    _ => {}
                }
            }
        }
        eprintln!("splits short {short}: pairs {pairs}, boxes read {nodes}, final leaves {shut}, open at the floor {open}");
    }
}

/// A short edge folded back on a long one from the corner `2 + s` they share,
/// `n` eps long: a run past the escalation, none short of it.
fn rso_short_fold() {
    fn told<T: StoresFoot + geom_core::Bounds>(s: T, n: f64, angle: f64, back: (bool, bool), joined: bool) -> [Said; 2] {
        let (k, zero) = (T::from_f64, T::zero());
        let (sin, cos) = angle.sin_cos();
        let band = Band::new(1e-9, 1e-8).unwrap();
        let at = |x: T| Point3::new(k(3.0) + k(cos) * x, k(sin) * x, zero);
        let corner = k(2.0) + s;
        let (p, c, q) = (at(zero), at(corner), at(corner - k(n * 1e-9)));
        let dir = UnitVec3::squared(Vec3::new(zero, zero, k(1.0)).cross(Vec3::new(k(sin), k(-cos), zero)));
        let edge = |p, q, back: bool| {
            let read = geom_brep::line_through(Some(dir), if back { (q, p) } else { (p, q) });
            (Curve3::Line(read.line), (zero, read.length))
        };
        let ((e, own), (f, other)) = (edge(p, c, back.0), edge(c, q, back.1));
        let (mut a, mut b) = (Span::new(&e, own), Span::new(&f, other));
        if joined {
            use geom_brep::curve_pair::SpanEnd::{Start, Stop};
            a = a.joined(if back.0 { Start } else { Stop }, c, band);
            b = b.joined(if back.1 { Stop } else { Start }, c, band);
        }
        [say(&a, &b, band), say(&b, &a, band)]
    }
    for joined in [false, true] { for n in [5.0, 20.0, 100.0] { for w in [0.0, 1e-7, 1e-5, 1e-3, 0.1] {
        let mut tally: BTreeMap<String, usize> = BTreeMap::new();
        for angle in [0.0, 0.7, 2.1] { for back in [(false, false), (true, false), (false, true), (true, true)] {
            let said = if w == 0.0 { told::<f64>(0.0, n, angle, back, joined) }
                else { over(w, true, |s| told(s, n, angle, back, joined), |s| told(s, n, angle, back, joined)) };
            for s in said { *tally.entry(match s { Said::Run => "run", Said::Points(_) => "one meeting", _ => "refused" }.into()).or_default() += 1; }
        } }
        eprintln!("fold of {n} eps, joined {joined}, w {w:e}: {tally:?}");
    } } }
}

fn main() {
    match std::env::args().nth(1).unwrap().as_str() {
        "sa" => rso_short_a(), "sb" => rso_short_b(), "la" => rso_long_a(), "lb" => rso_long_b(),
        "c" => rso_corner_spellings(), "f" => rso_far_corner(), "d" => rso_splits(), "o" => rso_short_fold(), "k" => rso_corner_through(), _ => rso_arcs(),
    }
    eprintln!("false against the drawn overlap: runs missed {}, runs made {}, of them a member's {}", MISSED.load(Relaxed), MADE.load(Relaxed), FALSE.load(Relaxed));
    eprintln!("runs whose middle is outside a span {}, wrong sense {}, no run by meet but run_left_open {} (by the overlap {})",
        MIDOUT.load(Relaxed), SENSE.load(Relaxed), LEFT.load(Relaxed), LEFTF.load(Relaxed));
}
