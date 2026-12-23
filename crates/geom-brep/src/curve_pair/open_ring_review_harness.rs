//! **The review's differentials. Never merge.** Overlaps of two spans of one
//! curve against the lengths they are drawn from, and boxes against their
//! members. Each prints a `TALLY`; none asserts. To compare two trees, copy
//! this file into each and give each its OWN target directory.
//!
//! Run: `RUST_MIN_STACK=8388608 RV_N=40000 RV_SEED=7 cargo test -p geom-brep --lib rv_overlap -- --ignored --nocapture`
//!
//! `RV_ALL=1` prints every read (`OV <draw> <order> <class> Ok(<meetings>)`).
//! `rv_box_members` takes `RV_N=12 RV_SEED=<n> RV_KINDS=4 RV_TERMS=16`
//! (`RV_KINDS=5` adds a cubic): run many seeds, each under `timeout 6`, since a
//! few draws hang the symbolic tier. A box that disagrees prints `COUNT` or
//! `PLACE`. `rv_boxed_overlap` takes nothing.
#![allow(
    clippy::all,
    clippy::pedantic,
    clippy::unwrap_used,
    clippy::panic,
    dead_code
)]
use super::{Hit, Span, meet};
use geom::Curve3;
use geom_core::{Band, Point3, Size, Vec3};

const E: f64 = 1e-9;
fn band() -> Band {
    Band::new(1e-9, 1e-8).unwrap()
}
fn say(met: &Result<super::Meetings<f64>, super::MeetRefusal<f64>>) -> String {
    match met {
        Err(r) => format!(
            "refused {}",
            match r.fault {
                super::MeetFault::Escalated(d) => d.predicate.unwrap_or("?"),
                _ => "other",
            }
        ),
        Ok(m) => {
            let run = m
                .points
                .iter()
                .any(|m| matches!((m.on_a, m.on_b), (Hit::On { .. }, Hit::On { .. })));
            format!(
                "Ok shared={} run={} n={}",
                m.shared.is_some(),
                run,
                m.points.len()
            )
        }
    }
}
use super::{MeetFault, MeetRefusal, Meetings};
use geom::curves::NurbsCurve3;
use geom::{Circle, Ellipse, Frame, StoresFoot};
use geom_core::spline::{KnotVector, Knots};
use geom_core::sym::with_session_rules;
use geom_core::{Interval, ParamSymbol, Real, Sym, SymBudget, SymRules, UnitVec3};
use std::collections::BTreeMap;
use std::f64::consts::{PI, TAU};

type Boxed = Sym<Interval>;
type Met<T> = Result<Meetings<T>, MeetRefusal<T>>;

struct R(u64);
impl R {
    fn u(&mut self) -> f64 {
        self.0 = self.0.wrapping_add(0x9e37_79b9_7f4a_7c15);
        let mut z = self.0;
        z = (z ^ (z >> 30)).wrapping_mul(0xbf58_476d_1ce4_e5b9);
        z = (z ^ (z >> 27)).wrapping_mul(0x94d0_49bb_1331_11eb);
        ((z ^ (z >> 31)) >> 11) as f64 / (1u64 << 53) as f64
    }
    fn r(&mut self, a: f64, b: f64) -> f64 {
        a + (b - a) * self.u()
    }
    fn n(&mut self, k: usize) -> usize {
        (self.u() * k as f64) as usize
    }
    fn l(&mut self, a: f64, b: f64) -> f64 {
        (self.r(a.ln(), b.ln())).exp()
    }
    fn s(&mut self) -> f64 {
        if self.u() < 0.5 { 1.0 } else { -1.0 }
    }
}
fn envn(k: &str, d: usize) -> usize {
    std::env::var(k)
        .ok()
        .and_then(|s| s.parse().ok())
        .unwrap_or(d)
}

fn both_on<T: Real>(m: &super::Meeting<T>) -> bool {
    matches!((m.on_a, m.on_b), (Hit::On { .. }, Hit::On { .. }))
}

/// Overlap components (metres) of [0,la] and [b0,b0+lb] on a curve of length p (None open).
fn comps(la: f64, b0: f64, lb: f64, p: Option<f64>) -> Vec<f64> {
    let ks: Vec<f64> = match p {
        None => vec![0.0],
        Some(p) => (-3..=3).map(|k| k as f64 * p).collect(),
    };
    ks.iter()
        .map(|k| (la.min(b0 + lb + k)) - (0f64.max(b0 + k)))
        .filter(|d| *d > -30.0 * E)
        .collect()
}

/// Claim 2 and 3: overlaps of two spans of one curve, against the components.
#[test]
#[ignore = "a differential, run by hand"]
fn rv_overlap() {
    let n = envn("RV_N", 40000);
    let mut rng = R(envn("RV_SEED", 7) as u64);
    let mut tally: BTreeMap<String, usize> = BTreeMap::new();
    let mut shown: BTreeMap<String, usize> = BTreeMap::new();
    for i in 0..n {
        let round = rng.n(3) > 0;
        let r = rng.l(0.3, 5.0);
        let p = round.then_some(TAU * r);
        let whole = p.unwrap_or(4.0);
        let len = |rng: &mut R| match rng.n(6) {
            0 => whole,
            1 => whole - rng.l(0.3 * E, 1e6 * E),
            2 => rng.l(1.0 * E, 200.0 * E),
            _ => rng.r(0.1, 0.95) * whole,
        };
        let (la, lb) = (len(&mut rng), len(&mut rng));
        let off = |rng: &mut R| match rng.n(5) {
            0 => 0.0,
            1 => rng.s() * rng.r(0.0, 1.0) * E,
            2 => rng.s() * rng.r(1.0, 25.0) * E,
            3 => rng.s() * rng.l(20.0 * E, 1e-3),
            _ => rng.r(-1.0, 1.0) * whole,
        };
        let o = off(&mut rng);
        let b0 = match rng.n(5) {
            0 => o,
            1 => la + o,
            2 => o - lb,
            3 => la - lb + o,
            _ => la / 2.0 + o - lb / 2.0,
        };
        let rev = rng.u() < 0.5;
        let ph = [rng.r(-3.0, 3.0), rng.r(-3.0, 3.0)];
        let mk = |ph: f64, rev: bool| -> Curve3<f64> {
            if round {
                let x = Vec3::new(ph.cos(), ph.sin(), 0.0);
                let ax = if rev {
                    Vec3::new(0.0, 0.0, -1.0)
                } else {
                    Vec3::new(0.0, 0.0, 1.0)
                };
                Curve3::circle(Point3::origin(), ax, Size::fixture(r), x)
            } else {
                Curve3::line(
                    Point3::new(ph, 0.0, 0.0),
                    UnitVec3::squared(Vec3::new(if rev { -1.0 } else { 1.0 }, 0.0, 0.0)),
                )
            }
        };
        // metre s on the curve -> parameter
        let par = |ph: f64, rev: bool, s: f64| {
            let v = if round { s / r - ph } else { s - ph };
            if rev { -v } else { v }
        };
        let (ca, cb) = (mk(ph[0], false), mk(ph[1], rev));
        let sa = (par(ph[0], false, 0.0), par(ph[0], false, la));
        let (x, y) = (par(ph[1], rev, b0), par(ph[1], rev, b0 + lb));
        let sb = if rev { (y, x) } else { (x, y) };
        let (a, b) = (Span::new(&ca, sa), Span::new(&cb, sb));
        let cs = comps(la, b0, lb, p);
        let big = cs.iter().cloned().fold(f64::MIN, f64::max);
        // end distances
        let wrap = |d: f64| match p {
            None => d.abs(),
            Some(p) => {
                let m = d.rem_euclid(p);
                m.min(p - m)
            }
        };
        let ends = [0.0, la, b0, b0 + lb];
        let mut gap = false;
        let mut twenty = false;
        for i in 0..4 {
            for j in 0..i {
                let d = wrap(ends[i] - ends[j]) / E;
                gap |= d > 0.98 && d < 10.05;
                twenty |= d >= 10.05 && d < 20.1;
            }
        }
        for (o, (s, t)) in [(&a, &b), (&b, &a)].into_iter().enumerate() {
            let met = meet(s, t, band());
            let key = match &met {
                Err(_) => format!("refused gap={gap} twenty={}", twenty),
                Ok(m) => {
                    let run = m.points.iter().any(both_on);
                    if !m.shared.is_some() {
                        "ok-notshared".into()
                    } else if run && big < 0.98 * E {
                        "PHANTOM".into()
                    } else if !run && big > 20.05 * E {
                        "MISSED>20".into()
                    } else if !run && big > 10.05 * E {
                        format!("SILENT 10..20 gap={gap}")
                    } else if !run && big > 1.02 * E {
                        format!("SILENT 1..10")
                    } else if !run && big > -0.98 * E && m.points.is_empty() {
                        "LOSTTOUCH".into()
                    } else if !run && big < -1.02 * E && !m.points.is_empty() {
                        "touch-at-gap".into()
                    } else {
                        format!("right run={run}")
                    }
                }
            };
            *tally.entry(key.clone()).or_default() += 1;
            if std::env::var("RV_ALL").is_ok() {
                println!(
                    "OV {i} {o} {key} {:?}",
                    met.as_ref().map(|m| m.points.len()).map_err(|_| ())
                );
            }
            let c = shown.entry(key.clone()).or_default();
            *c += 1;
            if *c <= 4 && !key.starts_with("right") {
                println!(
                    "  {key}: i={i}.{o} round={round} r={r:.3} la={:.3}E lb={:.3}E b0={:.3}E comps={:?} whole={:.3}E -> {}",
                    la / E,
                    lb / E,
                    b0 / E,
                    cs.iter().map(|c| c / E).collect::<Vec<_>>(),
                    whole / E,
                    say(&met)
                );
            }
        }
    }
    for (k, v) in &tally {
        println!("TALLY {k}: {v}");
    }
}

/// Shape through `j`, tangent `tan`, bending toward `nrm`, with its parameter at `j`.
fn shape<T: StoresFoot>(
    kind: usize,
    j: Point3<T>,
    tan: Vec3<T>,
    nrm: Vec3<T>,
    d: &[f64; 4],
) -> (Curve3<T>, f64) {
    let k = T::from_f64;
    let size = |x: f64| Size::fixture(k(x));
    match kind {
        0 => (Curve3::line(j, UnitVec3::squared(tan)), 0.0),
        1 => {
            let phi = (d[1] - 0.5) * 2.0;
            let e = nrm * k(-1.0);
            let u = e * k(phi.cos()) - tan * k(phi.sin());
            (
                Curve3::Circle(Circle::new(
                    Frame::new(j + nrm * k(d[0]), e.cross(tan), u),
                    size(d[0]),
                )),
                phi,
            )
        }
        2 => (
            Curve3::Ellipse(Ellipse::new(
                Frame::new(j + nrm * k(d[0]), (nrm * k(-1.0)).cross(tan), nrm * k(-1.0)),
                size(d[0]),
                size(d[2]),
            )),
            0.0,
        ),
        3 => {
            // a point at pi/2: u = -tan, v = -nrm
            (
                Curve3::Ellipse(Ellipse::new(
                    Frame::new(j + nrm * k(d[2]), tan.cross(nrm), tan * k(-1.0)),
                    size(d[0]),
                    size(d[2]),
                )),
                PI / 2.0,
            )
        }
        _ => {
            let c = vec![
                j,
                j + tan * k(0.2 * d[0]),
                j + tan * k(0.5 * d[0]) + nrm * k(0.4 * d[2]),
                j + tan * k((d[1] - 0.3) * d[0]) + nrm * k(d[2]),
            ];
            let kn = Knots::from(
                KnotVector::clamped(vec![0.0, 0.0, 0.0, 0.0, 1.0, 1.0, 1.0, 1.0], 3).unwrap(),
            )
            .fixture_at(T::from_f64);
            (
                Curve3::Nurbs(std::sync::Arc::new(
                    NurbsCurve3::new(kn, c, vec![k(1.0); 4]).unwrap(),
                )),
                0.0,
            )
        }
    }
}

#[derive(Clone, Debug)]
struct Pair {
    ka: usize,
    kb: usize,
    da: [f64; 4],
    db: [f64; 4],
    j: [f64; 3],
    turn: f64,
    tilt: f64,
    motion: usize,
    dir: [f64; 3],
    sa: (f64, f64),
    sb: (f64, f64),
    round: bool,
    flip: bool,
}

fn build<T: StoresFoot, X>(p: &Pair, t: T, f: impl FnOnce(&Span<'_, T>, &Span<'_, T>) -> X) -> X {
    let k = T::from_f64;
    let (one, z) = (T::one(), T::zero());
    let j = Point3::new(k(p.j[0]), k(p.j[1]), k(p.j[2]));
    let (tan, nrm) = (Vec3::new(z, one, z), Vec3::new(one, z, z));
    let (ca, pa) = shape(p.ka, j, tan, nrm, &p.da);
    // b's frame: tilt about the tangent, then turn about z.
    let ang = if p.motion == 0 {
        k(p.turn) + t
    } else {
        k(p.turn)
    };
    let til = if p.motion == 1 {
        k(p.tilt) + t
    } else {
        k(p.tilt)
    };
    let (s, c) = (ang.sin(), ang.cos());
    let (st, ct) = (til.sin(), til.cos());
    let fl = if p.flip { k(-1.0) } else { one };
    let rot = |v: Vec3<T>| Vec3::new(v.x * c - v.y * s, v.x * s + v.y * c, v.z);
    let tb = rot(Vec3::new(z, one, z));
    let nb = rot(Vec3::new(ct * fl, z, st));
    let jb = if p.motion == 2 {
        j + Vec3::new(k(p.dir[0]), k(p.dir[1]), k(p.dir[2])) * t
    } else {
        j
    };
    let (cb, pb) = shape(p.kb, jb, tb, nb, &p.db);
    let mut sa = (k(pa + p.sa.0), k(pa + p.sa.1));
    if p.round {
        sa.1 = k(pa + p.sa.0 + TAU) - k(p.sa.1);
        if p.motion == 3 {
            sa.1 = sa.1 - t;
        }
    }
    let mut sb = (k(pb + p.sb.0), k(pb + p.sb.1));
    if p.motion == 4 {
        sb.0 = sb.0 + t;
    }
    f(&Span::new(&ca, sa), &Span::new(&cb, sb))
}

fn pts(m: &Met<f64>) -> Option<Vec<Point3<f64>>> {
    m.as_ref().ok().map(|m| {
        m.points
            .iter()
            .chain(m.beside.iter())
            .map(|m| m.point)
            .collect()
    })
}

/// Claim 1: a box that answers has each member's meetings.
#[test]
#[ignore = "a differential, run by hand"]
fn rv_box_members() {
    let n = envn("RV_N", 3000);
    let mut rng = R(envn("RV_SEED", 11) as u64);
    let maxk = envn("RV_KINDS", 4);
    let mut tally: BTreeMap<String, usize> = BTreeMap::new();
    let mut shown: BTreeMap<String, usize> = BTreeMap::new();
    for i in 0..n {
        let kinds = [
            rng.n(maxk),
            if maxk > 4 && rng.u() < 0.6 {
                4
            } else {
                rng.n(maxk)
            },
        ];
        let mut dims = || {
            let q = |rng: &mut R| (1 + rng.n(24)) as f64 / 8.0;
            let mut d = [
                q(&mut rng),
                if rng.u() < 0.8 { 0.5 } else { 0.75 },
                q(&mut rng),
                0.5,
            ];
            if d[0] == d[2] {
                d[2] += 0.25;
            }
            d
        };
        let (da, db) = (dims(), dims());
        let turn = match rng.n(4) {
            0 | 1 => 0.0,
            2 => rng.s() * rng.l(1e-9, 1e-1),
            _ => rng.r(-PI, PI),
        } + if rng.u() < 0.3 { PI } else { 0.0 };
        let tilt = match rng.n(4) {
            0 | 1 => 0.0,
            2 => rng.s() * rng.l(1e-8, 1e-1),
            _ => rng.r(-1.5, 1.5),
        };
        let round = (1..4).contains(&kinds[0]) && rng.u() < 0.4;
        let motion = if round && rng.u() < 0.7 {
            3
        } else {
            [0, 0, 1, 2, 4][rng.n(5)]
        };
        let v = [
            rng.r(-1.0, 1.0),
            rng.r(-1.0, 1.0),
            if tilt == 0.0 { 0.0 } else { rng.r(-1.0, 1.0) },
        ];
        let nv = (v[0] * v[0] + v[1] * v[1] + v[2] * v[2]).sqrt();
        let span = |rng: &mut R, kind: usize| {
            let top = match kind {
                0 => 2.0,
                4 => 1.0,
                _ => 3.0,
            };
            let hi = rng.r(0.3, 1.0) * top;
            if kind == 4 {
                (0.0, hi)
            } else {
                match rng.n(3) {
                    0 => (0.0, hi),
                    1 => (-hi, 0.0),
                    _ => (-rng.r(0.0, 1.0) * hi, hi),
                }
            }
        };
        let mut sa = span(&mut rng, kinds[0]);
        if round {
            sa = (0.0, if motion == 3 { 0.0 } else { rng.l(1e-9, 1e-6) });
        }
        let sb = span(&mut rng, kinds[1]);
        let p = Pair {
            ka: kinds[0],
            kb: kinds[1],
            da,
            db,
            j: if rng.u() < 0.6 {
                [0.0; 3]
            } else {
                [0.5, -0.25, 0.75]
            },
            turn,
            tilt,
            motion,
            dir: v.map(|x| x / nv),
            sa,
            sb,
            round,
            flip: rng.u() < 0.5,
        };
        let lo = if rng.u() < 0.4 {
            0.0
        } else {
            rng.l(1e-10, 1e-3)
        };
        let hi = lo + rng.l(1e-10, 0.1);
        let budget = SymBudget {
            max_terms: envn("RV_TERMS", 96),
            max_degree: 12,
        };
        for o in 0..2 {
            let read = |t: f64| {
                build(&p, t, |a, b| {
                    if o == 0 {
                        meet(a, b, band())
                    } else {
                        meet(b, a, band())
                    }
                })
            };
            type Out = Result<(bool, Vec<[(f64, f64); 3]>), String>;
            let boxed: Out = with_session_rules(budget, SymRules::shipped(), || {
                let t = Sym::param_over(ParamSymbol::new(1), Interval::from_bounds(lo, hi), lo, hi);
                build(&p, t, |a, b| {
                    let met: Met<Boxed> = if o == 0 {
                        meet(a, b, band())
                    } else {
                        meet(b, a, band())
                    };
                    met.map(|m| {
                        (
                            m.shared.is_some(),
                            m.points
                                .iter()
                                .chain(m.beside.iter())
                                .map(|m| {
                                    [m.point.x, m.point.y, m.point.z].map(|c| {
                                        use geom_core::Bounds;
                                        (c.lo(), c.hi())
                                    })
                                })
                                .collect(),
                        )
                    })
                    .map_err(|r| match r.fault {
                        MeetFault::Escalated(d) => format!("esc {}", d.predicate.unwrap_or("?")),
                        MeetFault::Touch(_) => "touch".into(),
                        f => format!("{f:?}").chars().take(60).collect(),
                    })
                })
            })
            .0;
            let key = match &boxed {
                Err(_) => "box refused".to_string(),
                Ok((_, pb)) => {
                    let mut key = format!("box ok n={}", pb.len());
                    for s in 0..=12 {
                        let t = if s == 0 {
                            lo
                        } else if s == 12 {
                            hi
                        } else if s % 2 == 0 {
                            lo + (hi - lo) * s as f64 / 12.0
                        } else {
                            lo + (hi - lo) * 10f64.powf(-(s as f64) * 0.8)
                        };
                        let m = read(t);
                        match pts(&m) {
                            None => {
                                key = format!("member refuses n={}", pb.len());
                                if s != 0 {
                                    continue;
                                }
                            }
                            Some(q) => {
                                // every member meeting is within E of the box's point
                                let near = q.iter().all(|q| {
                                    pb.iter().any(|b| {
                                        [q.x, q.y, q.z]
                                            .iter()
                                            .zip(b)
                                            .all(|(c, (l, h))| *c > l - 1.1e-8 && *c < h + 1.1e-8)
                                    })
                                });
                                if q.len() != pb.len() {
                                    key = format!("COUNT box {} member {} ", pb.len(), q.len());
                                    println!(
                                        "  COUNT i={i}.{o} t={t:e} box [{lo:e},{hi:e}] {p:?} box {pb:?} member {q:?}"
                                    );
                                    break;
                                }
                                if !near {
                                    key = "PLACE".into();
                                    println!("  PLACE i={i}.{o} t={t:e} {p:?} {pb:?} {q:?}");
                                    break;
                                }
                            }
                        }
                    }
                    key
                }
            };
            println!(
                "BX {i} {o} {} {}",
                key,
                boxed.as_ref().err().cloned().unwrap_or_default()
            );
            *tally.entry(key.clone()).or_default() += 1;
        }
    }
    let _ = shown;
    for (k, v) in &tally {
        println!("TALLY {k}: {v}");
    }
}

/// Claim 1 and 2 over a box: an overlap whose length is boxed. No answer without a run where a member's
/// overlap is longer than the escalation.
#[test]
#[ignore = "a differential, run by hand"]
fn rv_boxed_overlap() {
    let budget = SymBudget {
        max_terms: 256,
        max_degree: 16,
    };
    for kind in ["line", "circle"] {
        for (lo, hi) in [
            (0.0, 0.5),
            (0.0, 15.0),
            (0.5, 19.0),
            (2.0, 5.0),
            (11.0, 14.0),
            (11.0, 19.0),
            (12.0, 30.0),
            (15.0, 1e6),
            (21.0, 40.0),
            (0.0, 1e6),
            (-1e6, 0.0),
            (-1e6, 1e6),
            (-5.0, 5.0),
        ] {
            let (l, h) = (lo * E, hi * E);
            let say = with_session_rules(budget, SymRules::shipped(), || {
                let t = Sym::param_over(ParamSymbol::new(1), Interval::from_bounds(l, h), l, h);
                let k = Boxed::from_f64;
                let c: Curve3<Boxed> = if kind == "line" {
                    Curve3::line(Point3::origin(), UnitVec3::exact_x())
                } else {
                    Curve3::circle(
                        Point3::origin(),
                        Vec3::unit_z(),
                        Size::fixture(k(1.0)),
                        Vec3::unit_x(),
                    )
                };
                let a = Span::new(&c, (k(0.0), k(1.0)));
                let b = Span::new(&c, (k(1.0) - t, k(2.0)));
                [(&a, &b), (&b, &a)].map(|(a, b)| match meet(a, b, band()) {
                    Ok(m) => format!(
                        "Ok n={} run={}",
                        m.points.len(),
                        m.points.iter().any(both_on)
                    ),
                    Err(_) => "refused".into(),
                })
            })
            .0;
            println!("BO {kind} [{lo}, {hi}]E {say:?}");
        }
    }
}
