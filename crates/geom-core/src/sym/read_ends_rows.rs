//! **A moving value's one view of its ends**: what each read of a
//! bracket at `Sym` answers over a box, against the members of the box,
//! and where a value's own number is its read.

use super::super::super::Sym;
use super::{Counts, S, bound, brackets, eval, fuzz_seed, members, program, session};
use crate::predicate::{Band, Decide as _, Sign};
use crate::real::{Bounds as _, CertifiedEnclosure as _, Real};
use crate::spline::SpanLocate as _;
use crate::test_support::RawEnds as _;
use crate::tolerance::Tol;
use crate::{Interval, RestsOn, size::le_zero};

fn lit(x: f64) -> S {
    S::from_f64(x)
}

fn bits(x: Option<(f64, f64)>) -> Option<(u64, u64)> {
    x.map(|(lo, hi)| (lo.to_bits(), hi.to_bits()))
}

/// The ends as each certified read answers them, in bits.
fn certified_reads(x: S) -> [Option<(u64, u64)>; 4] {
    let lifted = Interval::from_certified(x);
    [
        bits(x.ends().map(crate::Ends::pair)),
        bits(x.certified_bracket().map(crate::Ends::pair)),
        bits(x.structure_ends().map(crate::Ends::pair)),
        bits(lifted.ends().map(crate::Ends::pair)),
    ]
}

/// Every read of a bracket or of validity, in one word per answer.
fn every_read(x: S) -> String {
    #[expect(clippy::disallowed_methods, reason = "a row: every read, compared")]
    let raw = bits(x.unasked_ends());
    let lifted = x.bracket_read();
    format!(
        "{:?} {raw:?} {:?} {:?} {} {} {} {:?} {:?} {:?}",
        certified_reads(x),
        (lifted.lo().to_bits(), lifted.hi().to_bits()),
        lifted.is_certified(),
        x.is_poison(),
        x.is_bounded(),
        x.structure_positive(),
        x.point_value().map(f64::to_bits),
        x.middle().map(f64::to_bits),
        x.told_reading(),
    )
}

/// [`every_read`] of a value's own number, at the lane's scalar.
fn every_read_of_the_number(x: Interval) -> String {
    let lifted = Interval::from_certified(x);
    let ends = bits(x.ends().map(crate::Ends::pair));
    #[expect(clippy::disallowed_methods, reason = "a row: every read, compared")]
    let raw = bits(x.unasked_ends());
    format!(
        "{:?} {raw:?} {:?} {:?} {} {} {} {:?} {:?} {:?}",
        [ends; 4],
        (lifted.lo().to_bits(), lifted.hi().to_bits()),
        lifted.is_certified(),
        x.is_poison(),
        x.is_bounded(),
        x.structure_positive(),
        x.point_value().map(f64::to_bits),
        x.middle().map(f64::to_bits),
        x.told_reading(),
    )
}

/// **A moving value's ends are its expression's.** `y = x − x/2` over
/// `[0, 1]`: the value channel holds `[−½, 1]`, every member lies in
/// `[0, ½]`, and each read of the bracket answers that: the ends, the
/// certified ones, the structure read, the certifying lanes' lift, the
/// raw ends, the middle and the sign of every member. Red on the value
/// channel.
#[test]
fn a_moving_values_ends_are_its_expressions() {
    let (own, reads, raw, middle, above, told) = session(|| {
        let x = bound("ends_x", 0.0, 1.0);
        let y = x - x * lit(0.5);
        let above = (y + lit(0.25)).structure_positive();
        #[expect(clippy::disallowed_methods, reason = "a row: every read, compared")]
        let raw = y.unasked_ends();
        let lifted = y.bracket_read();
        (
            y.value(),
            [
                y.ends().unwrap().pair(),
                y.certified_bracket().unwrap().pair(),
                y.structure_ends().unwrap().pair(),
                (lifted.lo(), lifted.hi()),
            ],
            raw.unwrap(),
            y.middle().unwrap(),
            above,
            y.told_reading(),
        )
    });
    assert_eq!((own.lo(), own.hi()), (-0.5, 1.0), "the value channel");
    for (lo, hi) in reads.into_iter().chain([raw]) {
        assert!(lo >= -1e-12 && hi <= 0.5 + 1e-12, "the ends: [{lo}, {hi}]");
        for member in [0.0, 0.25, 0.5, 0.75, 1.0] {
            let at = member - member * 0.5;
            assert!(
                lo <= at && at <= hi,
                "member {member}: {at} in [{lo}, {hi}]"
            );
        }
    }
    assert!((middle - 0.25).abs() < 1e-12, "the middle: {middle}");
    assert!(above, "`y + ¼` is above zero at every member");
    assert_ne!(told, own.told_reading(), "the reading told is the ends'");
}

/// **A value invalid at its interval and shown defined at every member
/// certifies, at the door's ends.** `r = x² − x + 0.3` over
/// `[0.4, 0.6]` lies in `[0.05, 0.06]` at every member; its interval
/// straddles zero, so the interval's root is clamped and refuses. Every
/// certified read of `√r` answers, and holds each member's. Red on the
/// value channel.
#[test]
fn a_value_invalid_at_its_interval_certifies_where_its_expression_is_defined() {
    let (own, reads) = session(|| {
        let x = bound("ends_v", 0.4, 0.6);
        let root = (x.powi(2) - x + lit(0.3)).sqrt();
        assert!(root.bracket_read().is_certified(), "the lanes' lift");
        (root.value(), certified_reads(root))
    });
    assert!(!own.is_certified(), "the interval's root refuses: {own:?}");
    for read in reads {
        let (lo, hi) = read.expect("the ends certify");
        let (lo, hi) = (f64::from_bits(lo), f64::from_bits(hi));
        for k in 0..=16 {
            let x = 0.4 + 0.2 * f64::from(k) / 16.0;
            let at = (x.powi(2) - x + 0.3_f64).sqrt();
            assert!(lo <= at && at <= hi, "member {x}: {at} in [{lo}, {hi}]");
        }
    }
}

/// **A member outside the domain keeps the refusal.** `√(x² − x + ¼ −
/// 10⁻³)` over `[0.4, 0.6]` is undefined about `x = ½`: no read
/// certifies. Red where the door's ends are taken without its domain
/// check.
#[test]
fn a_value_with_an_undefined_member_refuses_every_certified_read() {
    session(|| {
        let x = bound("ends_u", 0.4, 0.6);
        let root = (x.powi(2) - x + lit(0.249)).sqrt();
        assert_eq!(certified_reads(root), [None; 4]);
        assert!(!root.bracket_read().is_certified());
        assert_eq!(every_read(root), every_read_of_the_number(root.value()));
    });
}

/// **A selection's arm is read where its value is** (ERROR-DESIGN E12).
/// `t = (x + ½) − x` over `[0, 1]` is `½` at every member and `[−½, 3/2]`
/// on its number, so each selection below takes one arm at every member
/// and is made of both, `100` or an undefined root among them (`max`, `min`
/// and `abs` less `x`, which cancels in the one arm alone). The one arm is
/// what every certified read answers, the value is valid, and a number ¼
/// above the arm decides above the value. Red where the walk takes a
/// selection's arm from the number, or reads both.
#[test]
fn a_selections_arm_is_read_where_its_value_is() {
    session(|| {
        let x = bound("arm_x", 0.0, 1.0);
        let t = (x + lit(0.5)) - x;
        let own = t.value();
        assert!(own.lo() < 0.0 && own.hi() > 1.0, "open on its number");
        let nowhere = (-x - lit(1.0)).sqrt();
        for (what, value, arm) in [
            (
                "at most zero",
                (t - lit(1.0)).select_le_zero(x, lit(100.0)),
                (0.0, 1.0),
            ),
            ("above zero", t.select_le_zero(lit(100.0), x), (0.0, 1.0)),
            (
                "beside an undefined arm",
                t.select_le_zero(nowhere, x),
                (0.0, 1.0),
            ),
            ("the larger", Real::max(x, x + t) - x, (0.5, 0.5)),
            ("the larger, first", Real::max(x + t, x) - x, (0.5, 0.5)),
            ("the smaller", Real::min(x, x + t) - x, (0.0, 0.0)),
            ("abs", (x + t).abs() - x, (0.5, 0.5)),
            ("abs, negated", (-x - t).abs() - x, (0.5, 0.5)),
            ("copysign", (x + lit(1.0)).copysign(t), (1.0, 2.0)),
            (
                "copysign, negated",
                (x + lit(1.0)).copysign(-t),
                (-2.0, -1.0),
            ),
        ] {
            let made = value.value();
            assert!(
                !made.is_certified() || made.lo() < arm.0 - 0.25 || made.hi() > arm.1 + 0.25,
                "{what}: made of both arms, {made:?}"
            );
            assert!(!value.is_poison(), "{what}: every member has a value");
            for read in certified_reads(value) {
                let (lo, hi) = read.expect("the arm certifies");
                let (lo, hi) = (f64::from_bits(lo), f64::from_bits(hi));
                assert!(
                    lo <= arm.0 && arm.1 <= hi && lo > arm.0 - 1e-12 && hi < arm.1 + 1e-12,
                    "{what}: [{lo}, {hi}] is not the arm {arm:?}"
                );
            }
            let band = Band::linear(Tol::witness()).expect("a linear band");
            let above = (lit(arm.1 + 0.25) - value).sign_within(band);
            assert_eq!(above.map(|d| d.sign), Ok(Sign::Positive), "{what}");
        }
    });
}

/// **What a rule leaves out is bounded by the arm every member takes.**
/// `t = (x + ½) − x` over `[0, 1]` picks `x` at every member, and the
/// number of the selection holds `100` besides. A remainder is an unknown of
/// its own, so no later read narrows it: its ends are `[−1, 1]`, which hold it at every
/// member. A bound with no value at any member is still refused. Red where
/// the remainder is made from the bound's own number.
#[test]
fn a_remainder_is_bounded_by_the_arm_every_member_takes() {
    session(|| {
        let x = bound("rest_x", 0.0, 1.0);
        let t = (x + lit(0.5)) - x;
        let most = t.select_le_zero(lit(100.0), x);
        assert!(most.value().hi() >= 100.0, "made of both arms");
        for read in certified_reads(most.left_out(|| RestsOn::unbounded([x]))) {
            let (lo, hi) = read.expect("a bounded remainder certifies");
            let (lo, hi) = (f64::from_bits(lo), f64::from_bits(hi));
            assert!(lo <= -1.0 && 1.0 <= hi, "[{lo}, {hi}] holds each member's");
            assert!(lo > -1.0 - 1e-12 && hi < 1.0 + 1e-12, "[{lo}, {hi}]");
        }
        let nowhere = (-x - lit(1.0)).sqrt();
        assert_eq!(
            certified_reads(nowhere.left_out(|| RestsOn::unbounded([x]))),
            [None; 4]
        );
    });
}

/// **A sum with a remainder in it is still read by its expression**:
/// `(x − x)·(x + x) + x + o`, `o` what is left out of a bound of `1e-3`,
/// over `[0, 1]`, reads `x` and `o`'s range, and its number reads `±2`
/// besides. So it does whether or not the box moves the bound. The sum less
/// `x` is no zero: it reads `o`'s whole range. Red where a remainder is
/// opaque, which the door declines.
#[test]
fn a_sum_with_a_remainder_is_read_by_its_expression() {
    session(|| {
        let x = bound("left_x", 0.0, 1.0);
        for most in [lit(1e-3), (x - x) * x + lit(1e-3)] {
            let left = most.left_out(|| RestsOn::unbounded([x]));
            let sum = (x - x) * (x + x) + x + left;
            assert!(sum.value().hi() >= 3.0, "its number has both");
            for (what, read, want) in [
                ("sum", sum, (-1e-3, 1.0 + 1e-3)),
                ("rest", sum - x, (-1e-3, 1e-3)),
            ] {
                for read in certified_reads(read) {
                    let (lo, hi) = read.expect("the sum certifies");
                    let (lo, hi) = (f64::from_bits(lo), f64::from_bits(hi));
                    assert!(lo <= want.0 && want.1 <= hi, "{what}: [{lo}, {hi}]");
                    assert!(
                        lo > want.0 - 1e-12 && hi < want.1 + 1e-12,
                        "{what}: [{lo}, {hi}]"
                    );
                }
            }
        }
    });
}

/// **A run round a period takes the way every member takes**, where the
/// numbers of its two ends leave open which comes first: `to` half a radian
/// ahead of `from` runs that, and half a radian behind runs the rest of the
/// turn. The choice leaves the value world ([`crate::period::Period`]
/// branches on it) and is a pick, which reads the door in full and is on no
/// record. Red where the pick reads its margin's number alone: both ways are
/// then joined.
#[test]
fn a_run_takes_the_way_every_member_takes() {
    use crate::period::Period;
    use core::f64::consts::TAU;
    let (runs, log) = crate::k_stats::detached(|| {
        session(|| {
            let from = bound("run_from", 0.0, 1.0);
            [0.5, -0.5].map(|by| {
                let to = from + lit(by);
                let ahead = (to - from).value();
                assert!(ahead.lo() < 0.0 && ahead.hi() > 0.0, "open on the numbers");
                let run = Period::<S>::angle().run_from(from, to);
                run.ends().expect("a run certifies").pair()
            })
        })
    });
    for ((lo, hi), run) in runs.into_iter().zip([0.5, TAU - 0.5]) {
        assert!(
            lo <= run && run <= hi && hi - lo < 1e-12,
            "[{lo}, {hi}] for a run of {run}"
        );
    }
    let recorded = log.recorded();
    assert!(recorded.verdicts.is_empty() && recorded.escalations.is_empty());
}

/// **Whether two values are one is read off their expressions** (the
/// contract on `Real::same_number`), each pair both ways. Over a box a
/// value is itself, and neither what shares its ends (`(x + x) − x`) nor
/// what shares its whole bracket (a second parameter) is it. Red where the
/// identity is read off the ends, or off the brackets. A constant is
/// itself however it was computed, a refusal is another refusal and no
/// number, and a dual answers as its value part.
#[test]
fn one_value_is_one_expression_or_one_point() {
    fn both<T: Real>(a: T, b: T, one: bool, what: &str) {
        assert!(a.same_number(a) && b.same_number(b), "{what}: itself");
        assert_eq!((a.same_number(b), b.same_number(a)), (one, one), "{what}");
    }
    session(|| {
        let x = bound("ends_n", 1.0, 2.0);
        let (again, other) = ((x + x) - x, bound("ends_m", 1.0, 2.0));
        assert_eq!(certified_reads(x), certified_reads(again));
        assert_eq!(x.value().ends(), other.value().ends());
        both(x, again, false, "one pair of ends");
        both(x, other, false, "one bracket");
        both(x + lit(3.0), x + lit(3.0), true, "one expression");
        both(x + lit(3.0), lit(3.0) + x, true, "one real, proven");
        both(x + lit(3.0), other + lit(3.0), false, "one bracket, moved");
        both(lit(0.5) + lit(0.5), lit(1.0), true, "one point");
        both(lit(1.0), lit(2.0), false, "two points");
        both(lit(0.0), lit(-0.0), true, "zero");
        both(lit(f64::NAN), -lit(f64::NAN), true, "two refusals");
        both(lit(f64::NAN), lit(1.0), false, "a refusal and a number");
    });
    both(0.0, -0.0, true, "zero at f64");
    both(f64::NAN, -f64::NAN, true, "NaN at f64");
    both(1.0, f64::NAN, false, "a number and NaN at f64");
    let along = |value, deriv| crate::Dual { value, deriv };
    both(along(1.0, 1.0), along(1.0, 0.0), true, "two tangents");
    both(along(1.0, 1.0), along(2.0, 1.0), false, "one tangent");
    let wide = Interval::from_bounds(1.0, 2.0);
    let kept = Interval::from_bounds(1.0, 4.0).sqrt();
    assert_eq!(wide.ends(), kept.ends(), "one pair of ends, two histories");
    both(wide, kept, true, "a decoration");
    let left = (Interval::from_bounds(-1.0, 4.0)).sqrt();
    both(left, Interval::from_f64(-1.0).sqrt(), true, "two refusals");
    both(
        left,
        Interval::from_bounds(0.0, 2.0),
        false,
        "a refusal's ends",
    );
}

/// **Poison and boundedness agree with the ends.** Over `x` in `[0, 1]`:
/// `1/(x − x/2 + ¼)` divides by an interval that holds zero, where its
/// expression's does not, so its number is not bounded and its ends are;
/// and `x − x/2 − 0.6`, negative at every member with an interval that
/// straddles, is read at or below zero by the exact read that selects a
/// poison for the arm it does not take. Red on the value channel.
#[test]
fn poison_and_boundedness_are_read_with_the_ends() {
    session(|| {
        let x = bound("ends_p", 0.0, 1.0);
        let quotient = S::one() / (x - x * lit(0.5) + lit(0.25));
        assert!(!quotient.value().is_bounded(), "{:?}", quotient.value());
        assert!(quotient.is_bounded() && !quotient.is_poison());
        assert!(quotient.ends().is_some());

        let below = x - x * lit(0.5) - lit(0.6);
        assert_eq!(le_zero(below.value()), None, "its interval straddles");
        assert_eq!(le_zero(below), Some(true));
        assert_eq!(le_zero(-below), Some(false));
        let straddles = x - x * lit(0.5) - lit(0.25);
        assert_eq!(le_zero(straddles), None, "members lie on both sides");
        // A value undefined at every member is still poison.
        let undefined = (x - x * lit(0.5) - lit(0.6)).sqrt();
        assert_eq!(undefined.ends(), None);
    });
}

/// **The number a value is stays its own**: `(x + ½) − x` over `[0, 1]`
/// is ½ at every member and its ends say so, but no build computed ½
/// exactly (its interval is wide), so no structure read off the number
/// a value is takes it for the point. Red where `point_value` reads the
/// door.
#[test]
fn the_number_a_value_is_is_its_own() {
    session(|| {
        let x = bound("ends_n", 0.0, 1.0);
        let half = (x + lit(0.5)) - x;
        assert_eq!(half.ends().and_then(crate::Ends::point), Some(0.5));
        assert_eq!(half.point_value(), None);
        assert!(half.value_channel().is_nan());
    });
}

/// **Where a value's own number is its read, every read is the number's,
/// bit for bit**: every program over a zero-width box, at the box lane
/// and at `f64`; and over a wide one, a value nothing in which moves, an
/// opaque value, a value once a bracket the session held was moved, a
/// value read after its session closed, and any value with the door
/// shut by rule.
#[test]
fn a_value_the_door_is_shut_for_reads_as_its_own_number() {
    let mut rng = super::Rng(fuzz_seed("read door ends: shut"));
    for it in 0..test_utils::fuzz::scaled(3000) {
        let np = 1 + rng.below(4);
        let prog = program(&mut rng, np, true);
        let at: Vec<f64> = brackets(&mut rng, np).iter().map(|b| b.0).collect();
        session(|| {
            let p: Vec<S> = at
                .iter()
                .enumerate()
                .map(|(i, &x)| bound(&format!("shut{i}"), x, x))
                .collect();
            let v = eval(&prog, &p, &|a, b| a.hull(b));
            assert_eq!(
                every_read(v),
                every_read_of_the_number(v.value()),
                "{it}: {prog:?} at {at:?}"
            );
            // The point lane speaks for no box, a parameter's own
            // bracket wide or not.
            let points: Vec<Sym<f64>> = at
                .iter()
                .enumerate()
                .map(|(i, &x)| {
                    let name = crate::ParamSymbol::new(test_utils::symbol_id(&format!("point{i}")));
                    Sym::param_over(name, x, x - 1.0, x + 1.0)
                })
                .collect();
            let v = eval(&prog, &points, &|a, b| a.hull(b));
            assert_eq!(v.ends(), v.value().ends());
            assert_eq!(v.is_poison(), v.value().is_poison());
            assert_eq!(v.is_bounded(), v.value().is_bounded());
        });
    }
    let own = |x: S| assert_eq!(every_read(x), every_read_of_the_number(x.value()));
    let spread = |x: S| x - x * lit(0.5);
    let kept = session(|| {
        let _wide = bound("shut_w", 0.0, 1.0);
        own(spread(lit(0.3)));
        own(spread(S::opaque(Interval::from_bounds(0.0, 1.0))));
        spread(bound("shut_k", 0.0, 1.0))
    });
    own(kept);
    session(|| {
        let x = bound("shut_m", 0.0, 1.0);
        let _moved = bound("shut_m", -1.0, 0.5);
        own(spread(x));
    });
    let mut rules = super::SymRules::shipped();
    rules.read_door = false;
    let budget = super::SymBudget {
        max_terms: 4096,
        max_degree: 128,
    };
    let _ = super::with_session_rules(budget, rules, || {
        own(spread(bound("shut_r", 0.0, 1.0)));
    });
}

/// **A selector that a member's rounding leaves open shows no member
/// undefined**: `(b − a) − (b − a)` is 0 and picks the arm that is
/// defined, where a point's enclosure of it straddles 0 and is hulled with
/// the root of a negative. A root of a negative that is reached is shown.
/// Red where every point enclosure that holds no real is.
#[test]
fn an_open_selector_shows_no_member_undefined() {
    use super::Node;
    let (a, b, neg) = (Node::P(0), Node::P(1), Node::P(2));
    let open = [
        a,
        b,
        neg,
        Node::Sub(1, 0),
        Node::Sub(3, 3),
        Node::Sqrt(2),
        Node::Select(4, 4, 5),
    ];
    // from_f64: concrete — a member's coordinates
    let at = [2.0, -3.3486389412419864, -499.5].map(Interval::from_f64);
    let shown = |prog: &[Node]| {
        let read = eval(prog, &at, &|a, b| a.enclosure_hull(b));
        assert!(!read.is_certified(), "{read:?}");
        (read.lo() <= read.hi(), super::undefined_at(prog, &at, read))
    };
    assert_eq!(shown(&open), (false, false));
    assert_eq!(shown(&open[..6]), (false, true));
}

/// **Random programs' ends hold every member**, whatever was read
/// before: over each program's box, the four certified reads are one
/// pair; a value with ends has no undefined member, and each member's
/// point enclosure meets them; the ends lie inside a certified number's
/// own; a definite sign inside the ends is the sign the decision reads;
/// and a session that first asks every sub-value's sign and ends answers
/// the same bits as one that asks the root alone.
#[test]
fn random_programs_ends_hold_every_member() {
    let band = Band::linear(Tol::witness()).expect("a linear band");
    let mut rng = super::Rng(fuzz_seed("read door ends: programs"));
    let (mut certified, mut upgraded, mut narrower) = (0u64, 0u64, 0u64);
    let mut k = Counts::default();
    for it in 0..test_utils::fuzz::scaled(12_000) {
        let np = 1 + rng.below(4);
        let prog = program(&mut rng, np, false);
        let br = brackets(&mut rng, np);
        let ms = members(&mut rng, &br);
        let params = || -> Vec<S> {
            br.iter()
                .enumerate()
                .map(|(i, &(lo, hi))| bound(&format!("e{i}"), lo, hi))
                .collect()
        };
        let what = || format!("{it}: {prog:?} over {br:?}");
        let (own, reads, sign, alone) = session(|| {
            let v = eval(&prog, &params(), &|a, b| a.hull(b));
            let alone = every_read(v);
            (v.value(), certified_reads(v), v.sign_within(band), alone)
        });
        let after = session(|| {
            let p = params();
            for n in 1..=prog.len() {
                let sub = eval(&prog[..n], &p, &|a, b| a.hull(b));
                let _ = (sub.sign_within(band), every_read(sub));
            }
            every_read(eval(&prog, &p, &|a, b| a.hull(b)))
        });
        assert_eq!(
            alone,
            after,
            "the ends of {} depend on what was asked",
            what()
        );
        assert!(
            reads.iter().all(|r| *r == reads[0]),
            "{}: {reads:?}",
            what()
        );
        let Some((lo, hi)) = reads[0] else {
            assert!(
                !own.is_certified(),
                "{}: a certified number has ends",
                what()
            );
            continue;
        };
        let (lo, hi) = (f64::from_bits(lo), f64::from_bits(hi));
        certified += 1;
        if let Some(e) = own.ends() {
            assert!(
                e.lo() <= lo && hi <= e.hi(),
                "{}: wider than its number",
                what()
            );
            narrower += u64::from(e.lo() < lo || hi < e.hi());
        } else {
            upgraded += 1;
        }
        if let Ok(d) = sign {
            let against = match d.sign {
                Sign::Positive => hi < 0.0,
                Sign::Negative => lo > 0.0,
                Sign::Zero => lo > band.escalate() || hi < -band.escalate(),
            };
            assert!(!against, "{}: {d:?} against [{lo:e}, {hi:e}]", what());
        }
        for m in &ms {
            // from_f64: concrete — a member of the box, exactly
            let at: Vec<Interval> = m.iter().map(|&x| Interval::from_f64(x)).collect();
            let p = eval(&prog, &at, &|a, b| a.enclosure_hull(b));
            k.members += 1;
            assert!(
                !super::undefined_at(&prog, &at, p),
                "{} at {m:?}: undefined under ends [{lo:e}, {hi:e}]",
                what()
            );
            if !p.is_certified() {
                k.member_unverified += 1;
                continue;
            }
            assert!(
                p.lo() <= hi && lo <= p.hi(),
                "{} at {m:?}: [{:e}, {:e}] outside [{lo:e}, {hi:e}]",
                what(),
                p.lo(),
                p.hi()
            );
        }
    }
    println!(
        "ends: {certified} certified, {narrower} narrower than the number, {upgraded} where the \
         number refuses; {} members, {} unverified",
        k.members, k.member_unverified
    );
    assert!(narrower > 500 && upgraded > 20, "the rows read the door");
    assert!(k.member_unverified * 1000 <= k.members, "{k:?}");
}
