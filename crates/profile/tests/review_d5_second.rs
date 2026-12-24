//! Review probes, second read of PR 10480 (`review/report.md`). They print.
#![allow(
    clippy::all,
    clippy::pedantic,
    clippy::print_stdout,
    clippy::unwrap_used,
    dead_code
)]
use core::f64::consts::{PI, TAU};
use std::collections::BTreeMap;

use geom_core::{ArcSweep, Ellipse2, Point2, Tol, UnitVec2, Vec2};
use profile::lift::{LiftOutcome, lift_checked};
use profile::{
    Center, ConstructedProfile, Open, PathError, PathErrorKind, ProfileError, RawLoop, Segment,
    SketchPlane, Start, Stretched,
};

fn tol() -> Tol {
    Tol::witness()
}
fn p(x: f64, y: f64) -> Point2<f64> {
    Point2::new(x, y)
}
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
    fn log(&mut self, a: f64, b: f64) -> f64 {
        self.r(a.ln(), b.ln()).exp()
    }
}

type Tip = profile::PartialPath<
    f64,
    profile::path::HasPos<profile::path::WithIncoming>,
    profile::path::NoAng,
>;

/// An ellipse arc through `j` whose travel tangent there is at `ang`; `s`
/// its signed sweep. `ends` says `j` is its end, else its start.
#[derive(Clone, Copy)]
struct Arc {
    c: Point2<f64>,
    th: f64,
    a: f64,
    b: f64,
    t0: f64,
    s: f64,
}
impl Arc {
    fn new(j: Point2<f64>, ang: f64, a: f64, b: f64, t: f64, s: f64, ends: bool) -> Self {
        let g = s.signum();
        let local = (g * b * t.cos()).atan2(-g * a * t.sin());
        let th = ang - local;
        let (x, y) = (a * t.cos(), b * t.sin());
        let c = p(
            j.x - (th.cos() * x - th.sin() * y),
            j.y - (th.sin() * x + th.cos() * y),
        );
        Self {
            c,
            th,
            a,
            b,
            t0: if ends { t - s } else { t },
            s,
        }
    }
    fn at(&self, t: f64) -> Point2<f64> {
        let (x, y) = (self.a * t.cos(), self.b * t.sin());
        p(
            self.c.x + self.th.cos() * x - self.th.sin() * y,
            self.c.y + self.th.sin() * x + self.th.cos() * y,
        )
    }
    fn arm(&self, t: f64) -> f64 {
        (self.a * t.sin())
            .hypot(self.b * t.cos())
            .min(self.at(self.t0).distance(self.at(self.t0 + self.s)))
    }
    fn spec(&self, to: Point2<f64>) -> Stretched<f64, Point2<f64>> {
        Stretched {
            c: self.c,
            along: Vec2::new(self.th.cos(), self.th.sin()),
            factor: self.a / self.b,
            winding: if self.s > 0.0 {
                ArcSweep::Ccw
            } else {
                ArcSweep::Cw
            },
            p: to,
        }
    }
    fn random(r: &mut R, j: Point2<f64>, ang: f64, size: f64, ends: bool) -> Self {
        let f = r.log(0.02, 50.0);
        let s = r.r(0.2, 5.5) * if r.u() < 0.5 { 1.0 } else { -1.0 };
        let t = r.r(-PI, PI);
        Self::new(j, ang, size * f.max(1.0), size * f.max(1.0) / f, t, s, ends)
    }
}

/// The leg before: a line, an arc or an ellipse arc, arriving at `j` along `ang`.
fn before(r: &mut R, j: Point2<f64>, ang: f64) -> Option<(Tip, f64, &'static str)> {
    let size = r.log(1e-3, 10.0);
    match (r.u() * 3.0) as u32 {
        0 => {
            let from = p(j.x - size * ang.cos(), j.y - size * ang.sin());
            Some((Open.at(from).line_to(j, tol()).ok()?, size, "line"))
        }
        1 => {
            let s = r.r(0.2, 5.5) * if r.u() < 0.5 { 1.0 } else { -1.0 };
            let q = Arc::new(j, ang, size, size, r.r(-PI, PI), s, true);
            let spec = Center {
                c: q.c,
                winding: if s > 0.0 { ArcSweep::Ccw } else { ArcSweep::Cw },
                p: j,
            };
            Some((
                Open.at(q.at(q.t0)).arc_to(spec, tol()).ok()?,
                q.arm(q.t0 + q.s),
                "arc",
            ))
        }
        _ => {
            let q = Arc::random(r, j, ang, size, true);
            Some((
                Open.at(q.at(q.t0)).ellipse_to(q.spec(j), tol()).ok()?,
                q.arm(q.t0 + q.s),
                "ellipse",
            ))
        }
    }
}

/// What `tip` closed by two lines says at validation, and its lift.
fn closed(r: &mut R, tip: Tip) -> String {
    let far = p(r.r(-40.0, 40.0), r.r(-40.0, 40.0));
    let lp = match tip
        .line_to(far, tol())
        .and_then(|t| t.line_to(Start, tol()))
    {
        Ok(lp) => lp.loop_,
        Err(e) => return format!("close:{:?}", e.kind()),
    };
    let v = match ConstructedProfile::new(SketchPlane::xy(), vec![lp.clone()]).validate(tol()) {
        Err(ProfileError::EllipsePairUnbuilt { .. }) => "pair".to_owned(),
        Err(e) => format!("INVALID {:.60}", format!("{e:?}")),
        Ok(_) => "valid".to_owned(),
    };
    let raw = RawLoop::new(
        lp.vertices()
            .iter()
            .copied()
            .zip(lp.segments().iter().map(|s| s.segment())),
    );
    let l = match lift_checked(&raw, tol()) {
        LiftOutcome::Lifted { .. } => "lifts".to_owned(),
        LiftOutcome::ReplayRefused { error, .. } => format!("LIFT {:.80}", format!("{:?}", error)),
        LiftOutcome::Refused(e) => format!("LIFT REFUSED {:.80}", format!("{e:?}")),
        LiftOutcome::Mismatch { .. } => "LIFT MISMATCH".to_owned(),
    };
    format!("{v}, {l}")
}

fn kind(r: &Result<Tip, PathError<f64>>) -> Option<PathErrorKind> {
    r.as_ref().err().map(|e| e.kind())
}

/// 1. Every joint, bare and declared, by the turn over the lesser arm.
#[test]
fn d5s_joints() {
    let eps = tol().eps();
    for cusp in [false, true] {
        for k in [0.0, 0.5, 0.95, 1.05, 3.0, 9.0, 10.5, 11.5, 30.0, 300.0, 1e4] {
            let mut r = R(77);
            let mut said: BTreeMap<String, (usize, String)> = BTreeMap::new();
            for n in 0..1500 {
                let j = p(r.r(-5.0, 5.0), r.r(-5.0, 5.0));
                let ang = r.r(-PI, PI);
                let keep = r.0;
                let Some((bare, arm, what)) = before(&mut r, j, ang) else {
                    continue;
                };
                let after = r.0;
                r.0 = keep;
                let (declared, ..) = before(&mut r, j, ang).unwrap();
                assert_eq!(after, r.0);
                let size = r.log(1e-3, 10.0);
                let back = if cusp { PI } else { 0.0 };
                let q0 = Arc::random(&mut r, j, ang + back, size, false);
                let lesser = arm.min(q0.arm(q0.t0));
                let tilt = k * eps / lesser * if n % 2 == 0 { 1.0 } else { -1.0 };
                if tilt.abs() > 0.3 {
                    continue;
                }
                let q = Arc::new(j, ang + back + tilt, q0.a, q0.b, q0.t0, q0.s, false);
                let to = q.at(q.t0 + q.s);
                let b = bare.ellipse_to(q.spec(to), tol());
                let d = if cusp {
                    declared.cusp().ellipse_to(q.spec(to), tol())
                } else {
                    declared.tangent().ellipse_to(q.spec(to), tol())
                };
                let (kb, kd) = (kind(&b), kind(&d));
                let more = match (b, d) {
                    (Ok(t), Err(_)) | (Err(_), Ok(t)) => closed(&mut r, t),
                    (Ok(_), Ok(_)) => "BOTH DRAW".to_owned(),
                    (Err(_), Err(_)) => "NEITHER".to_owned(),
                };
                let key = format!("bare {kb:?}, declared {kd:?}: {more}");
                let row = said.entry(key).or_insert((0, String::new()));
                row.0 += 1;
                if row.0 == 1 {
                    row.1 = format!(
                        "after a {what} of arm {arm:.3e}, own {:.3e}, a {:.3e} b {:.3e}",
                        q.arm(q.t0),
                        q.a,
                        q.b
                    );
                }
            }
            println!("== cusp {cusp} turn {k} eps");
            for (key, (n, eg)) in said {
                println!("  {n:5} {key}  [{eg}]");
            }
        }
    }
}

fn dist(a: f64, b: f64, q: Point2<f64>) -> f64 {
    let (x, y) = (q.x.abs(), q.y.abs());
    let at = |t: f64| (a * t.cos() - x).hypot(b * t.sin() - y);
    let mut best = f64::INFINITY;
    // Several starts: an inside point has more than one local least.
    for s in 0..8 {
        let (mut lo, mut hi) = (PI / 2.0 * s as f64 / 8.0, PI / 2.0 * (s + 1) as f64 / 8.0);
        for _ in 0..45 {
            let h = (hi - lo) / 16.0;
            let i = (0..=16)
                .min_by(|&i, &j| at(lo + h * i as f64).total_cmp(&at(lo + h * j as f64)))
                .unwrap();
            let m = lo + h * i as f64;
            (lo, hi) = ((m - h).max(0.0), (m + h).min(PI / 2.0));
        }
        best = best.min(at((lo + hi) / 2.0));
    }
    best
}

/// 2. Ends by true distance: accepted beyond it, refused within it, and where the arc lands.
#[test]
fn d5s_ends() {
    let eps = tol().eps();
    for ratio in [2.0, 10.0, 1e2, 1e3, 1e4, 1e5] {
        for a in [100.0, 1.0, 0.1, 0.01] {
            let b = a / ratio;
            if b < 20.0 * eps {
                continue;
            }
            let mut r = R(5);
            let (mut worst, mut land, mut refused_near, mut near, mut leg) =
                (0.0f64, 0.0f64, 0, 0, String::new());
            let mut least_refused = f64::INFINITY;
            let mut told_under = 0.0f64;
            for _ in 0..4000 {
                let t = r.log(1e-9, 1.5) * if r.u() < 0.5 { 1.0 } else { -1.0 };
                let d = r.log(0.05, 1e3) * eps;
                let w = r.r(-PI, PI);
                let e = p(a * t.cos() + d * w.cos(), b * t.sin() + d * w.sin());
                let from = p(-a, 0.0);
                if e.x < 0.0 {
                    continue;
                }
                let far = dist(a, b, e) / eps;
                near += usize::from(far <= 0.9);
                let spec = Stretched {
                    c: p(0.0, 0.0),
                    along: Vec2::new(1.0, 0.0),
                    factor: ratio,
                    winding: ArcSweep::Ccw,
                    p: e,
                };
                match Open.at(from).ellipse_to(spec, tol()) {
                    Ok(tip) => {
                        worst = worst.max(far);
                        match tip
                            .line_to(p(-3.0 * a, -7.0 * a), tol())
                            .and_then(|t| t.line_to(Start, tol()))
                        {
                            Ok(lp) => {
                                let Segment::Ellipse(s) = lp.loop_.segments()[0].segment() else {
                                    panic!()
                                };
                                land = land.max(s.landing(from).distance(e) / eps);
                            }
                            Err(x) => leg = format!("close {:?}", x.kind()),
                        }
                    }
                    Err(x) => {
                        if far <= 0.9 {
                            refused_near += 1;
                            leg = format!("{:?} at t {t:e}", x.kind());
                        }
                        least_refused = least_refused.min(far);
                        if let PathError::StretchEndOffEllipse { ref off, .. } = x {
                            told_under = told_under.max(far * eps / crate::common::told(off));
                        }
                    }
                }
            }
            println!(
                "eps {eps:e} {ratio:e}:1 a {a}: worst accepted {worst:.4}, lands {land:.4}, refused within 0.9: {refused_near} of {near}, least refused {least_refused:.4}, true/told at most {told_under:.4} {leg}"
            );
        }
    }
}

/// 4. Tables whose start stands off the carrier, by less than the tolerance: what the lift calls equal.
#[test]
fn d5s_differing_ellipses_that_lift_equal() {
    let eps = tol().eps();
    for (a, b) in [(0.01, 1.0), (0.1, 1.0), (1.0, 2.0), (2.0, 1.0)] {
        for gap in [1e-1, 1e-3, 1e-5, 100.0 * eps, 30.0 * eps] {
            for off in [0.0, 0.5, 0.9] {
                let e = Ellipse2 {
                    centre: p(0.0, 0.0),
                    principal: UnitVec2::of_angle(0.0),
                    semi_u: a,
                    semi_v: b,
                    sweep: TAU - gap / b.min(a).max(b),
                };
                let from = p(a + off * eps, 0.0);
                let to = e.on_phase(UnitVec2::of_angle(e.sweep));
                let raw = RawLoop::new([(from, Segment::Ellipse(e)), (to, Segment::Line)]);
                let said = match lift_checked(&raw, tol()) {
                    LiftOutcome::Lifted {
                        fidelity,
                        worst_abs,
                        ..
                    } => format!("LIFTED {fidelity:?}, worst {:.2} eps", worst_abs / eps),
                    LiftOutcome::Mismatch { .. } => "mismatch".into(),
                    LiftOutcome::ReplayRefused { error, .. } => {
                        format!("refused {:.90}", format!("{error:?}"))
                    }
                    LiftOutcome::Refused(x) => format!("structural {:.90}", format!("{x:?}")),
                };
                println!("eps {eps:e} {a} x {b} gap {gap:e} start {off} eps off: {said}");
            }
        }
    }
}

/// 3. The refusals' words, off a direction and at the edges of each datum.
#[test]
fn d5s_words() {
    let q = Stretched {
        c: p(0.0, 0.0),
        along: Vec2::new(1.0, 0.0),
        factor: 2.0,
        winding: ArcSweep::Ccw,
        p: p(0.0, 1.0),
    };
    let eps = tol().eps();
    for (name, s) in [
        (
            "factor inf",
            Stretched {
                factor: f64::INFINITY,
                ..q
            },
        ),
        (
            "factor nan",
            Stretched {
                factor: f64::NAN,
                ..q
            },
        ),
        ("factor 1e-10", Stretched { factor: 1e-10, ..q }),
        ("factor -0", Stretched { factor: -0.0, ..q }),
        (
            "factor 5e-324",
            Stretched {
                factor: 5e-324,
                ..q
            },
        ),
        ("factor 1e300", Stretched { factor: 1e300, ..q }),
        (
            "in-band thin",
            Stretched {
                factor: 2.0 / (5.0 * eps),
                p: p(-2.0, 0.0),
                ..q
            },
        ),
        (
            "along 40 eps long",
            Stretched {
                along: Vec2::new(1.0 + 40.0 * eps, 0.0),
                ..q
            },
        ),
        (
            "along 3 eps long",
            Stretched {
                along: Vec2::new(1.0 + 3.0 * eps, 0.0),
                ..q
            },
        ),
        (
            "centre on end",
            Stretched {
                p: p(0.0, 0.0),
                ..q
            },
        ),
        (
            "near circle",
            Stretched {
                factor: 1.0,
                p: p(0.0, 2.0),
                ..q
            },
        ),
        (
            "off",
            Stretched {
                p: p(0.0, 1.2),
                ..q
            },
        ),
        (
            "off in band",
            Stretched {
                p: p(0.0, 1.0 + 4.0 * eps),
                ..q
            },
        ),
        (
            "itself",
            Stretched {
                p: p(2.0, 0.0),
                ..q
            },
        ),
    ] {
        match Open.at(p(2.0, 0.0)).ellipse_to(s, tol()) {
            Ok(_) => println!("## {name}: DRAWS"),
            Err(e) => println!("## {name}: {:?}: {e}", e.kind()),
        }
    }
    // The near-circle way out off a bound direction.
    let from = || Open.at(p(2.0, -1.0)).line_to(p(2.0, 0.0), tol()).unwrap();
    let round = Stretched {
        factor: 1.0,
        p: p(0.0, 2.0),
        ..q
    };
    println!(
        "## near circle after .tangent(): {}",
        from()
            .tangent()
            .ellipse_to(round, tol())
            .map(|_| ())
            .unwrap_err()
    );
    println!(
        "   bare: {:?}",
        from()
            .ellipse_to(round, tol())
            .map(|_| ())
            .map_err(|e| e.kind())
    );
    println!(
        "   arc_to bare: {:?}",
        from()
            .arc_to(
                Center {
                    c: round.c,
                    winding: round.winding,
                    p: round.p
                },
                tol()
            )
            .map(|_| ())
            .map_err(|e| e.to_string())
    );
    // Off its bound direction, in the band.
    let t = 5.0 * eps;
    let c = p(2.0 - 2.0 * t.cos(), -2.0 * t.sin());
    let tilted = Stretched {
        c,
        along: Vec2::new(t.cos(), t.sin()),
        p: p(c.x - t.sin(), c.y + t.cos()),
        ..q
    };
    println!(
        "## 5 eps off .tangent(): {}",
        from()
            .tangent()
            .ellipse_to(tilted, tol())
            .map(|_| ())
            .unwrap_err()
    );
    println!(
        "   bare: {}",
        from().ellipse_to(tilted, tol()).map(|_| ()).unwrap_err()
    );
}

/// What the joints that surprised say, in full.
#[test]
fn d5s_joints_in_full() {
    let eps = tol().eps();
    let (mut shown, mut bad) = (BTreeMap::<String, usize>::new(), 0);
    for k in [0.0, 0.5] {
        let mut r = R(77);
        for n in 0..1500 {
            let j = p(r.r(-5.0, 5.0), r.r(-5.0, 5.0));
            let ang = r.r(-PI, PI);
            let keep = r.0;
            let Some((bare, arm, what)) = before(&mut r, j, ang) else {
                continue;
            };
            r.0 = keep;
            let (declared, ..) = before(&mut r, j, ang).unwrap();
            let size = r.log(1e-3, 10.0);
            let q0 = Arc::random(&mut r, j, ang, size, false);
            let lesser = arm.min(q0.arm(q0.t0));
            let tilt = k * eps / lesser * if n % 2 == 0 { 1.0 } else { -1.0 };
            let q = Arc::new(j, ang + tilt, q0.a, q0.b, q0.t0, q0.s, false);
            let to = q.at(q.t0 + q.s);
            if let Err(e) = bare.ellipse_to(q.spec(to), tol()) {
                if e.kind() == PathErrorKind::Escalated {
                    let c = shown.entry(what.into()).or_default();
                    *c += 1;
                    if *c <= 2 {
                        println!(
                            "{k} eps after a {what} of arm {arm:e}, own {:e} ({:e} x {:e}): {e}",
                            q.arm(q.t0),
                            q.a,
                            q.b
                        );
                    }
                }
            }
            if let Ok(t) = declared.tangent().ellipse_to(q.spec(to), tol()) {
                let far = p(r.r(-40.0, 40.0), r.r(-40.0, 40.0));
                match t.line_to(far, tol()).and_then(|t| t.line_to(Start, tol())) {
                    Err(e) => {
                        bad += 1;
                        if bad < 6 {
                            println!(
                                "close: {e}  [{:e} x {:e} after a {what} arm {arm:e}]",
                                q.a, q.b
                            )
                        }
                    }
                    Ok(lp) => {
                        let v = ConstructedProfile::new(SketchPlane::xy(), vec![lp.loop_.clone()])
                            .validate(tol());
                        if !matches!(v, Err(ProfileError::EllipsePairUnbuilt { .. })) {
                            bad += 1;
                            if bad < 6 {
                                println!("validation: {:?}\n   {:?}", v.err(), lp.loop_.segments())
                            }
                        }
                    }
                }
            }
        }
    }
    println!("{shown:?}");
    // A cusp in a stored loop, onto an ellipse arc and onto a circle's.
    let wall = || Open.at(p(2.0, 0.0)).line_to(p(2.0, 5.0), tol()).unwrap();
    let e = wall()
        .cusp()
        .ellipse_to(
            Stretched {
                c: p(0.0, 5.0),
                along: Vec2::new(1.0, 0.0),
                factor: 2.0,
                winding: ArcSweep::Cw,
                p: p(0.0, 4.0),
            },
            tol(),
        )
        .unwrap();
    println!("a cusp onto an ellipse: {}", closed(&mut R(1), e));
    let c = wall().cusp().tangent_arc_to(p(0.0, 3.0), tol()).unwrap();
    println!("a cusp onto a circle: {}", closed(&mut R(1), c));
    for (a, b, t, d) in [
        (0.01, 1e-7, 1.4e-3, 0.5),
        (0.01, 1e-7, 1.4e-3, -0.05),
        (0.01, 1e-7, 0.05, 0.8),
        (0.1, 1e-6, 1.4e-3, 0.1),
        (0.1, 1e-6, 1e-5, 0.1),
        (1.0, 1e-4, 1e-3, 0.5),
        (0.1, 1e-4, 1.8e-5, 0.5),
    ] {
        let e = p(a * f64::cos(t), b * f64::sin(t) + d * eps);
        let got = Open
            .at(p(-a, 0.0))
            .ellipse_to(
                Stretched {
                    c: p(0.0, 0.0),
                    along: Vec2::new(1.0, 0.0),
                    factor: a / b,
                    winding: ArcSweep::Ccw,
                    p: e,
                },
                tol(),
            )
            .map(|_| ());
        println!(
            "{a} x {b}, end {:.4} eps off: {}",
            dist(a, b, e) / eps,
            got.map_or_else(|e| e.to_string(), |()| "draws".into())
        );
        let e = p(a * f64::cos(t) - d * eps, b * f64::sin(t));
        let got = Open
            .at(p(-a, 0.0))
            .ellipse_to(
                Stretched {
                    c: p(0.0, 0.0),
                    along: Vec2::new(1.0, 0.0),
                    factor: a / b,
                    winding: ArcSweep::Ccw,
                    p: e,
                },
                tol(),
            )
            .map(|_| ());
        println!(
            "{a} x {b}, end {:.4} eps off: {}",
            dist(a, b, e) / eps,
            got.map_or_else(|e| e.to_string(), |()| "draws".into())
        );
    }
}

/// Last check, 2: the two readings against the distance, on ellipses from 2:1 to 1e6:1.
#[test]
fn d5l_readings() {
    use geom_core::{Interval, Real as _};
    use geom_core::test_support::RawEnds;
    for far in [0.0, 1e3] {
        for ratio in [2.0, 1e2, 1e3, 1e4, 1e6] {
            let mut r = R(3);
            let (mut over, mut under, mut iv, mut iva, mut loose) = (f64::MIN, f64::MIN, f64::MIN, f64::MIN, 0.0f64);
            for n in 0..6000 {
                let a = r.log(1e-2, 1e2);
                let b = a / ratio;
                let th = if far == 0.0 { 0.0 } else { r.r(-PI, PI) };
                let c = p(r.r(-far, far), r.r(-far, far));
                let e = Ellipse2 { centre: c, principal: UnitVec2::of_angle(th), semi_u: if n % 2 == 0 { a } else { b }, semi_v: if n % 2 == 0 { b } else { a }, sweep: 1.0 };
                // A phase of any size off either axis, and a point off it by up to the ellipse's own size.
                let t = r.log(1e-9, 1.57);
                let d = r.log(1e-10, 0.9 * a);
                let w = r.r(-PI, PI);
                let (x, y) = (a * t.cos() + d * w.cos(), b * t.sin() + d * w.sin());
                let far_off = dist(a, b, p(x, y));
                let (lx, ly) = if n % 2 == 0 { (x, y) } else { (y, x) };
                let u = e.principal.get();
                let q = p(c.x + lx * u.x - ly * u.y, c.y + lx * u.y + ly * u.x);
                let slack = 1e-15 * a + 4.0 * f64::EPSILON * far;
                let (lo, hi) = (e.off_carrier_at_least(q), e.off_carrier(q));
                over = over.max((lo - far_off - slack) / far_off.max(1e-10));
                under = under.max((far_off - hi - slack) / far_off.max(1e-10));
                loose = loose.max(hi / lo.max(1e-300));
                let f = Interval::from_f64;
                let ie = Ellipse2 { centre: Point2::new(f(c.x), f(c.y)), principal: UnitVec2::of_angle(f(th)), semi_u: f(e.semi_u), semi_v: f(e.semi_v), sweep: f(1.0) };
                let iq = Point2::new(f(q.x), f(q.y));
                iv = iv.max((ie.off_carrier_at_least(iq).lo() - far_off - slack) / far_off.max(1e-10));
                iva = iva.max((far_off - ie.off_carrier(iq).hi() - slack) / far_off.max(1e-10));
            }
            println!("{ratio:e}:1 centre {far:e}: from below over the distance by {over:.2e} of it, from above under by {under:.2e}; at Interval {iv:.2e}, {iva:.2e}; hi/lo up to {loose:.1e}");
        }
    }
}

/// Last check, 2: the arc and its two feet, ends within the band: where the stored arc is against the exact one.
#[test]
fn d5l_sweep_between_feet() {
    let eps = tol().eps();
    for ratio in [2.0, 1e3, 1e5] {
        let mut r = R(8);
        let (mut drawn, mut und, mut refused_near, mut worst, mut off) = (0, 0, 0, 0.0f64, 0.0f64);
        for _ in 0..4000 {
            let a = r.log(0.05, 10.0);
            let b = a / ratio;
            if b < 20.0 * eps { continue; }
            let (t0, t1) = (PI + r.r(-1.0, 1.0), r.log(1e-9, 1.5));
            let d = r.log(1e-2, 20.0) * eps;
            let w = r.r(-PI, PI);
            let e = p(a * t1.cos() + d * w.cos(), b * t1.sin() + d * w.sin());
            let from = p(a * t0.cos(), b * t0.sin());
            let far = dist(a, b, e) / eps;
            match Open.at(from).ellipse_to(Stretched { c: p(0.0, 0.0), along: Vec2::new(1.0, 0.0), factor: ratio, winding: ArcSweep::Ccw, p: e }, tol()) {
                Ok(t) => {
                    drawn += 1;
                    off = off.max(far);
                    if let Ok(lp) = t.line_to(p(-3.0 * a, -7.0 * a), tol()).and_then(|t| t.line_to(Start, tol())) {
                        let Segment::Ellipse(s) = lp.loop_.segments()[0].segment() else { panic!() };
                        worst = worst.max(s.landing(from).distance(e) / eps);
                    }
                }
                Err(x) if x.kind() == PathErrorKind::StretchEndOffEllipse => refused_near += usize::from(far <= 10.0 * (1.0 - 1e-6)),
                Err(_) => und += usize::from(far <= 0.99),
            }
        }
        println!("eps {eps:e} {ratio:e}:1 drew {drawn}, farthest {off:.4}, lands {worst:.4}; REFUSED as off within the band {refused_near}; undecided within eps {und}");
    }
}

/// Last check, 1: how far a size may be off and read as equal, by distance and ratio.
#[test]
fn d5l_size_read_as_equal() {
    let eps = tol().eps();
    for far in [0.0, 10.0, 1e3] {
        for ratio in [2.0, 1e2, 1e3] {
            let mut r = R(21);
            let (mut worst, mut n, mut inside) = (0.0f64, 0, 0.0f64);
            for _ in 0..40000 {
                let long = r.log(0.1, 10.0);
                let (a, b) = (long / ratio, long);
                if a < 20.0 * eps { continue; }
                let th = r.r(-PI, PI);
                let c = p(r.r(-far, far), r.r(-far, far));
                let e = Ellipse2 { centre: c, principal: UnitVec2::of_angle(th), semi_u: a, semi_v: b, sweep: r.r(0.5, 6.2) };
                let t = UnitVec2::of_angle(r.r(-1.5, 1.5) * if r.u() < 0.5 { 1e-3 } else { 1.0 });
                let q = e.on_phase(t);
                let off = r.log(1e-14, 0.9 * eps.min(1e-8));
                let from = p(q.x + off * r.r(-1.0, 1.0), q.y + off * r.r(-1.0, 1.0));
                let to = e.landing(from);
                let raw = RawLoop::new([(from, Segment::Ellipse(e)), (to, Segment::Line)]);
                if let LiftOutcome::Lifted { program, .. } = lift_checked(&raw, tol()) {
                    n += 1;
                    let again = profile::replay(&program, tol()).unwrap();
                    let Segment::Ellipse(g) = again.segments()[0].segment() else { panic!() };
                    let size = (g.semi_u - a).abs().max((g.semi_v - b).abs());
                    worst = worst.max(size);
                    if far == 1e3 && c.x.hypot(c.y) < 1000.0 { inside = inside.max(size) }
                }
            }
            println!("eps {eps:e} centre {far:e} {ratio}:1: {n} equal, a semi-axis off by at most {worst:.2e} m, {inside:.2e} within 1 km");
        }
    }
}

/// Last check, 1: every loop the verbs draw lifts, either way round.
#[test]
fn d5l_drawn_loops_lift() {
    for far in [0.0, 10.0, 1e3, 1e4] {
        let mut r = R(31);
        let mut said = BTreeMap::<String, usize>::new();
        for _ in 0..3000 {
            let q = Arc::random(&mut r, p(0.0, 0.0), 0.0, 0.5, false);
            let q = Arc { c: p(r.r(-far, far), r.r(-far, far)), s: if r.u() < 0.3 { q.s.signum() * (TAU - r.log(1e-6, 0.1)) } else { q.s }, ..q };
            let (from, to) = (q.at(q.t0), q.at(q.t0 + q.s));
            let k = r.log(1e-6, 1e6);
            let mut s = q.spec(to);
            s.along = Vec2::new(s.along.x * k, s.along.y * k);
            let Ok(lp) = Open.at(from).ellipse_to(s, tol()).and_then(|t| t.line_to(Start, tol())) else { *said.entry("not drawn".into()).or_default() += 1; continue };
            let Segment::Ellipse(e) = lp.loop_.segments()[0].segment() else { panic!() };
            for (way, raw) in [("forward", RawLoop::new([(from, Segment::Ellipse(e)), (to, Segment::Line)])), ("back", RawLoop::new([(to, Segment::Ellipse(e.reversed())), (from, Segment::Line)]))] {
                let k = match lift_checked(&raw, tol()) {
                    LiftOutcome::Lifted { .. } => "lifts".to_owned(),
                    LiftOutcome::Mismatch { .. } => "MISMATCH".into(),
                    LiftOutcome::ReplayRefused { error, .. } => format!("replay {:.70}", error.to_string()),
                    LiftOutcome::Refused(x) => format!("refused {:.110}", x.to_string()),
                };
                *said.entry(format!("{way} {k}")).or_default() += 1;
            }
        }
        println!("centre {far:e}: {said:?}");
    }
}

/// Last check, 3: `along` of every length, against its unit.
#[test]
fn d5l_along() {
    let eps = tol().eps();
    let leg = |v: Vec2<f64>| {
        let lp = Open.at(p(1.7, 1.85)).ellipse_to(Stretched { c: p(0.5, 0.25), along: v, factor: 2.0, winding: ArcSweep::Ccw, p: p(0.5 - 0.8, 0.25 + 0.6) }, tol())?;
        lp.line_to(p(-3.0, -7.0), tol())?.line_to(Start, tol()).map(|l| l.loop_.segments()[0].segment())
    };
    let unit = leg(Vec2::new(0.6, 0.8)).unwrap();
    println!("eps {eps:e} unit {unit:?}");
    for k in [0.0, 0.5 * eps, 3.0 * eps, 9.9 * eps, 10.1 * eps, 1e-6, 1e-5, 1e-3, 3.0, 5.0, 7.3, 1e6, 1e150, 1e160, f64::INFINITY, f64::NAN, -1.0, -5.0] {
        let got = leg(Vec2::new(0.6 * k, 0.8 * k));
        println!("{k:e}: {}", match got { Ok(s) if format!("{s:?}") == format!("{unit:?}") => "the unit's, bit for bit".into(), Ok(Segment::Ellipse(s)) => format!("draws {:?} sweep {:e}", s.principal, s.sweep), Ok(_) => "?".into(), Err(e) => format!("{:?}", e.kind()) });
    }
}

/// Last check, 2: ends a few bands from the start, at the tip and off it: which way round the sweep goes, against the exact phases.
#[test]
fn d5l_near_ends() {
    let eps = tol().eps();
    for ratio in [2.0, 1e3, 1e5] {
        let mut r = R(77);
        let (mut drawn, mut wrong, mut worst) = (0, 0, 0.0f64);
        for _ in 0..8000 {
            let a = r.log(0.05, 10.0);
            let b = a / ratio;
            if b < 20.0 * eps { continue; }
            // Phases whose points stand 1 to 300 eps apart, astride the tip or to one side of it.
            let t0 = r.r(-1.0, 1.0) * r.log(1e-6, 1.0);
            let speed = (a * t0.sin()).hypot(b * t0.cos());
            let dt = r.log(1.0, 300.0) * eps / speed * if r.u() < 0.5 { 1.0 } else { -1.0 };
            if dt.abs() > 1.0 { continue; }
            let t1 = t0 + dt;
            let (d, w) = (r.log(1e-3, 0.9) * eps, r.r(-PI, PI));
            let from = p(a * t0.cos(), b * t0.sin());
            let e = p(a * t1.cos() + d * w.cos(), b * t1.sin() + d * w.sin());
            let want = if dt > 0.0 { dt } else { dt + TAU };
            let Ok(t) = Open.at(from).ellipse_to(Stretched { c: p(0.0, 0.0), along: Vec2::new(1.0, 0.0), factor: ratio, winding: ArcSweep::Ccw, p: e }, tol()) else { continue };
            let Ok(lp) = t.line_to(p(30.0 * a, 7.0 * a), tol()).and_then(|t| t.line_to(Start, tol())) else { continue };
            let Segment::Ellipse(s) = lp.loop_.segments()[0].segment() else { panic!() };
            drawn += 1;
            wrong += usize::from((s.sweep - want).abs() > PI);
            worst = worst.max(s.landing(from).distance(e) / eps);
        }
        println!("eps {eps:e} {ratio:e}:1 near ends drew {drawn}, the wrong way round {wrong}, lands {worst:.4}");
    }
}
