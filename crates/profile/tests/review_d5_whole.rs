//! Review probes of `ellipse(c, along, a, b)` (PR 10553). Not for merge:
//! each prints what it measured (`--nocapture`), and asserts only the
//! oracle.
#![allow(
    clippy::unwrap_used,
    clippy::expect_used,
    clippy::panic,
    clippy::print_stdout
)]
use core::f64::consts::{FRAC_PI_2, PI, TAU};
use std::collections::BTreeMap;

use geom_core::sym::{SymBudget, SymRules, with_session_rules};
use geom_core::test_support::RawEnds;
use geom_core::{Decide, Ellipse2, Interval, Point2, Sym, Tol, UnitVec2, Vec2};
use profile::lift::{LiftOutcome, lift_checked};
use profile::{
    ConstructedProfile, ConstructedSegment, ProfileLoop, RawLoop, Segment, SketchPlane, circle,
    ellipse,
};

fn tol() -> Tol {
    Tol::witness()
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
fn cut(s: String) -> String {
    s.chars().take(420).collect()
}

/// Claims 1 and 2: the loop against an oracle, and validation against a
/// circle's of a like size at the same place.
#[test]
fn d5w_oracle_f64() {
    for far in [0.0, 10.0, 1e3, 1e5] {
        let mut r = R(7);
        let (mut drew, mut worst, mut shape) = (0, 0.0_f64, 0.0_f64);
        let mut refused: BTreeMap<String, usize> = BTreeMap::new();
        let mut versus: BTreeMap<String, usize> = BTreeMap::new();
        for _ in 0..4000 {
            let c = Point2::new(r.r(-far, far), r.r(-far, far));
            let (th, len) = (r.r(-PI, PI), r.log(1e-4, 1e6));
            let a = r.log(1e-3, 1e3);
            let b = a * r.log(1e-3, 1e3);
            let (s, k) = th.sin_cos();
            let got = ellipse(c, Vec2::new(len * k, len * s), a, b, tol());
            // The circle through the same far point, and one of the
            // short size.
            let rounds = [a.max(b), a.min(b)].map(|size| {
                circle(c, size, tol()).is_ok_and(|l| {
                    ConstructedProfile::new(SketchPlane::xy(), vec![l.loop_])
                        .validate(tol())
                        .is_ok()
                })
            });
            let closed = match got {
                Ok(closed) => closed,
                Err(e) => {
                    *refused.entry(format!("{:?}", e.kind())).or_default() += 1;
                    *versus
                        .entry(format!("ellipse refuses, circles valid {rounds:?}"))
                        .or_default() += 1;
                    continue;
                }
            };
            drew += 1;
            let [ConstructedSegment::Ellipse { ellipse: e }] = closed.loop_.segments() else {
                panic!("one ellipse")
            };
            let v = closed.loop_.vertices()[0];
            assert_eq!((e.semi_u, e.semi_v, e.sweep), (a, b, TAU));
            for t in [0.0, 0.3, 1.0, FRAC_PI_2, 2.0, PI, 4.0, 6.0] {
                let want = Point2::new(
                    c.x + k * a * t.cos() - s * b * t.sin(),
                    c.y + s * a * t.cos() + k * b * t.sin(),
                );
                let at = e.point_from(v, t / TAU);
                let off = at.distance(want) / (a.max(b) + far);
                worst = worst.max(off);
            }
            let u = e.principal.get();
            shape = shape.max((u.x - k).abs().max((u.y - s).abs()));
            let ok = ConstructedProfile::new(SketchPlane::xy(), vec![closed.loop_])
                .validate(tol())
                .map(|_| ())
                .map_err(|e| cut(e.to_string()));
            let key = match ok {
                Ok(()) => format!("ellipse valid, circles valid {rounds:?}"),
                Err(e) => format!("DRAWN AND INVALID, circles valid {rounds:?}: {e}"),
            };
            *versus.entry(key).or_default() += 1;
        }
        println!(
            "far {far:e}: drew {drew}, worst point / scene {worst:e}, direction {shape:e}, refused {refused:?}"
        );
        for (k, n) in versus {
            println!("    {n} {k}");
        }
    }
}

/// Claim 1 at the other scalars.
#[test]
fn d5w_lanes() {
    fn one<T: Decide + RawEnds>(
        (c, u, a, b): ((f64, f64), (f64, f64), f64, f64),
    ) -> Result<(f64, bool), String> {
        let v = T::from_f64;
        let closed = ellipse(
            Point2::new(v(c.0), v(c.1)),
            Vec2::new(v(u.0), v(u.1)),
            v(a),
            v(b),
            tol(),
        )
        .map_err(|e| format!("draw {:?}", e.kind()))?;
        let at = closed.loop_.vertices()[0];
        let n = u.0.hypot(u.1);
        let want = (c.0 + a * u.0 / n, c.1 + a * u.1 / n);
        let mut wide = 0.0_f64;
        let mut held = true;
        for (got, want) in [
            ((at.x.lo(), at.x.hi()), want.0),
            ((at.y.lo(), at.y.hi()), want.1),
        ] {
            wide = wide.max(got.1 - got.0);
            let slack = 4.0 * f64::EPSILON * want.abs().max(a);
            held &= got.0 <= want + slack && want - slack <= got.1;
        }
        ConstructedProfile::new(SketchPlane::<T>::xy(), vec![closed.loop_])
            .validate(tol())
            .map_err(|e| format!("validate {}", cut(e.to_string())))?;
        Ok((wide, held))
    }
    let mut r = R(3);
    let rows: Vec<_> = (0..300)
        .map(|_| {
            let (th, len, a) = (r.r(-PI, PI), r.log(1e-3, 1e6), r.log(1e-2, 1e2));
            (
                (r.r(-50.0, 50.0), r.r(-50.0, 50.0)),
                (len * th.cos(), len * th.sin()),
                a,
                a * r.log(1e-3, 1e3),
            )
        })
        .collect();
    let say = |name: &str, got: Vec<Result<(f64, bool), String>>| {
        let mut bad: BTreeMap<String, usize> = BTreeMap::new();
        let (mut ok, mut wide) = (0, 0.0_f64);
        for g in got {
            match g {
                Ok((w, held)) => {
                    assert!(held, "{name}: outside");
                    ok += 1;
                    wide = wide.max(w);
                }
                Err(e) => *bad.entry(e).or_default() += 1,
            }
        }
        println!("{name}: ok {ok}, widest {wide:e}, refused {bad:?}");
    };
    say("f64", rows.iter().map(|&x| one::<f64>(x)).collect());
    say(
        "Interval",
        rows.iter().map(|&x| one::<Interval>(x)).collect(),
    );
    let budget = SymBudget {
        max_terms: 4096,
        max_degree: 128,
    };
    let _ = with_session_rules(budget, SymRules::shipped(), || {
        say(
            "Sym<Interval>",
            rows.iter().map(|&x| one::<Sym<Interval>>(x)).collect(),
        );
    });
}

/// Claim 1's bad data, and what each says.
#[test]
fn d5w_messages() {
    let eps = tol().eps();
    let say = |what: &str, along: (f64, f64), a: f64, b: f64| {
        let got = ellipse(
            Point2::new(0.5, 0.25),
            Vec2::new(along.0, along.1),
            a,
            b,
            tol(),
        );
        println!(
            "{what}: {}",
            match got {
                Ok(c) => format!("draws at {:?}", c.loop_.vertices()[0]),
                Err(e) => format!("{:?}: {}", e.kind(), cut(e.to_string())),
            }
        );
    };
    for len in [
        0.0,
        0.5 * eps,
        3.0 * eps,
        20.0 * eps,
        1e-6,
        1e6,
        1e160,
        f64::INFINITY,
        f64::NAN,
    ] {
        say(&format!("along {len:e}"), (0.6 * len, 0.8 * len), 2.0, 1.0);
    }
    for a in [
        0.0,
        -1.0,
        0.5 * eps,
        3.0 * eps,
        f64::NAN,
        f64::INFINITY,
        1e200,
    ] {
        say(&format!("a {a:e}"), (1.0, 0.0), a, 1.0);
        say(&format!("b {a:e}"), (1.0, 0.0), 1.0, a);
    }
    say("round", (1.0, 0.0), 1.0, 1.0);
    say("round in band", (1.0, 0.0), 1.0 + 3.0 * eps, 1.0);
}

fn carried(e: Ellipse2<f64>, v: Point2<f64>, th: f64, to: (f64, f64)) -> ProfileLoop<f64> {
    let (s, k) = th.sin_cos();
    let turn = |x: f64, y: f64| (k * x - s * y, s * x + k * y);
    let point = |p: Point2<f64>| {
        let (x, y) = turn(p.x, p.y);
        Point2::new(x + to.0, y + to.1)
    };
    let u = e.principal.get();
    let (ux, uy) = turn(u.x, u.y);
    RawLoop::new([(
        point(v),
        Segment::Ellipse(Ellipse2 {
            centre: point(e.centre),
            principal: UnitVec2::of_angle(uy.atan2(ux)),
            ..e
        }),
    )])
}

/// Claim 5: a drawn ellipse, moved as a stored table, starting from any of
/// the four axis ends: does it validate, and does it lift?
#[test]
fn d5w_moved_and_lifted() {
    for far in [0.0, 1.0, 10.0, 1e2, 1e3, 1e4, 1e5] {
        for ratio in [1.5, 100.0, 1000.0] {
            let mut r = R(11);
            let mut shortest = f64::INFINITY;
            let mut tally: BTreeMap<String, usize> = BTreeMap::new();
            for i in 0..400 {
                let th = r.r(-PI, PI);
                let size = r.log(0.01, 10.0);
                let (a, b) = if i % 2 == 0 {
                    (size, size * ratio)
                } else {
                    (size * ratio, size)
                };
                let c = Point2::new(r.r(-1.0, 1.0), r.r(-1.0, 1.0));
                let Ok(drawn) = ellipse(c, Vec2::new(th.cos(), th.sin()), a, b, tol()) else {
                    *tally.entry("not drawn".into()).or_default() += 1;
                    continue;
                };
                let [ConstructedSegment::Ellipse { ellipse: e }] = drawn.loop_.segments() else {
                    panic!()
                };
                let start = e.point_from(drawn.loop_.vertices()[0], f64::from(i % 4) / 4.0);
                let lp = carried(*e, start, r.r(-PI, PI), (r.r(-far, far), r.r(-far, far)));
                let valid = profile::Profile::new(SketchPlane::xy(), vec![lp.clone()])
                    .validate(tol())
                    .is_ok();
                let got = match lift_checked(&lp, tol()) {
                    LiftOutcome::Lifted { fidelity, .. } => format!("lifted {fidelity:?}")
                        .chars()
                        .take_while(|c| *c != '{')
                        .collect::<String>(),
                    LiftOutcome::Refused(why) => {
                        let long = a.max(b);
                        shortest = shortest.min(long);
                        format!("refused {why:?}")
                    }
                    other => format!("{other:?}").chars().take(40).collect(),
                };
                *tally.entry(format!("valid {valid}, {got}")).or_default() += 1;
            }
            println!(
                "far {far:e} ratio {ratio}: {tally:?}, shortest long semi-axis refused {shortest:e}"
            );
        }
    }
}

/// Claim 5: what the off-form refusal is reached by.
#[test]
fn d5w_off_form_reasons() {
    let eps = tol().eps();
    let e = |a: f64, b: f64, sweep: f64| Ellipse2 {
        centre: Point2::new(0.5, 0.25),
        principal: UnitVec2::of_angle(0.3),
        semi_u: a,
        semi_v: b,
        sweep,
    };
    let say = |what: &str, lp: ProfileLoop<f64>| {
        let valid = profile::Profile::new(SketchPlane::xy(), vec![lp.clone()])
            .validate(tol())
            .map(|_| ())
            .map_err(|e| cut(e.to_string()));
        let lift = match lift_checked(&lp, tol()) {
            LiftOutcome::Refused(why) => format!("refused {why:?}: {}", cut(why.to_string())),
            other => cut(format!("{other:?}")),
        };
        println!("{what}:\n    valid {valid:?}\n    lift {lift}");
    };
    let x = UnitVec2::exact_x();
    let at = |e: Ellipse2<f64>| RawLoop::new([(e.on_phase(x), Segment::Ellipse(e))]);
    say("plain", at(e(2.0, 1.0, TAU)));
    say("a circle", at(e(1.0, 1.0, TAU)));
    say("nearly a circle, in band", at(e(1.0 + 3.0 * eps, 1.0, TAU)));
    say("flat", at(e(1.0, 0.0, TAU)));
    say("negative", at(e(1.0, -1.0, TAU)));
    say("half a turn", at(e(2.0, 1.0, PI)));
    say("two turns", at(e(2.0, 1.0, 2.0 * TAU)));
    for k in [1e-3, 0.5, 0.9] {
        let q = e(2.0, 1.0, TAU);
        let v = q.on_phase(x);
        say(
            &format!("vertex {k} eps along the tangent"),
            RawLoop::new([(
                v + Vec2::new(-q.principal.get().y, q.principal.get().x) * (k * eps),
                Segment::Ellipse(q),
            )]),
        );
    }
    let mut q = e(2.0, 1.0, TAU);
    q.sweep = TAU * (1.0 + 1e-13);
    say("sweep 1e-13 long", at(q));
    // The drawn loop, reversed by the crate's own door.
    let drawn = ellipse(Point2::new(0.5, 0.25), Vec2::new(3.0, 4.0), 2.0, 1.0, tol()).unwrap();
    let back = drawn.loop_.reversed();
    println!(
        "reversed drawn validates: {:?}",
        ConstructedProfile::new(SketchPlane::xy(), vec![back.clone()])
            .validate(tol())
            .map(|_| ())
            .map_err(|e| cut(e.to_string()))
    );
    say("the drawn one reversed", back.into_loop());
}

/// Claims 4 and 5, by size: does the drawn loop lift bit for bit, and does
/// it still lift once turned about the origin; and the smallest size at
/// which each fails.
#[test]
fn d5w_by_size() {
    for ratio in [2.0, 30.0, 1000.0] {
        for long in [1e-2, 1e-1, 1.0, 10.0, 100.0, 1e3, 1e4] {
            let mut r = R(23);
            let (mut same, mut near, mut off, mut turned_off) = (0, 0, 0, 0);
            let (mut along_worst, mut circle_ok, mut refused) = (0.0_f64, 0, 0);
            for i in 0..1000 {
                let (th, len) = (r.r(-PI, PI), r.log(0.1, 10.0));
                let (a, b) = if i % 2 == 0 {
                    (long / ratio, long)
                } else {
                    (long, long / ratio)
                };
                let c = Point2::new(r.r(-1.0, 1.0) * long, r.r(-1.0, 1.0) * long);
                let written = Vec2::new(len * th.cos(), len * th.sin());
                let Ok(drawn) = ellipse(c, written, a, b, tol()) else {
                    refused += 1;
                    circle_ok += usize::from(circle(c, long, tol()).is_ok());
                    continue;
                };
                let lp = drawn.loop_.clone().into_loop();
                match lift_checked(&lp, tol()) {
                    LiftOutcome::Lifted {
                        fidelity, program, ..
                    } => {
                        if format!("{fidelity:?}").starts_with("Bit") {
                            same += 1;
                        } else {
                            near += 1;
                        }
                        if let [profile::Step::Ellipse { along, .. }] = program[..] {
                            let n = written.norm();
                            along_worst = along_worst.max((along - written * (1.0 / n)).norm());
                        }
                    }
                    _ => off += 1,
                }
                let [ConstructedSegment::Ellipse { ellipse: e }] = drawn.loop_.segments() else {
                    panic!()
                };
                let moved = carried(*e, drawn.loop_.vertices()[0], r.r(-PI, PI), (0.0, 0.0));
                if matches!(lift_checked(&moved, tol()), LiftOutcome::Refused(_)) {
                    turned_off += 1;
                }
            }
            println!(
                "ratio {ratio} long {long:e}: refused {refused} (circle draws {circle_ok}); drawn lifts bit {same} value {near} off {off}, along {along_worst:e}; turned, refused {turned_off}"
            );
        }
    }
}
