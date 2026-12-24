//! **Review rows of PR 10533** (this branch only, never merged). Each search
//! draws its seed and prints it; `R_SEED` replays one.
//!
//! Two rows are red on the reviewed head, each against what the PR says:
//! `over_a_cover_a_box_and_its_member_part_on_the_order_with_no_escalation`
//! and `an_order_one_wholly_in_band`.
use super::*;
use geom_core::k_stats::{Bracket, Recorded};
use geom_core::{Interval, Tol};

fn band() -> Band {
    Band::linear(Tol::witness()).unwrap()
}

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
        (self.next() >> 11) as f64 / (1_u64 << 53) as f64
    }
    fn below(&mut self, n: u64) -> u64 {
        self.next() % n
    }
    /// A coefficient about the band's edges, zero, or large.
    fn coefficient(&mut self) -> f64 {
        let b = band();
        let sign = if self.below(2) == 0 { 1.0 } else { -1.0 };
        sign * match self.below(7) {
            0 | 1 => 0.0,
            2 => b.zero() * self.unit() * 1.2,
            3 => b.zero() * (0.9 + 0.2 * self.unit()),
            4 => b.escalate() * self.unit() * 1.5,
            5 => b.escalate() * (0.9 + 0.2 * self.unit()),
            _ => self.unit(),
        }
    }
}

struct Above<T: Real>(Lever<T>);
impl<T: Real> crate::ReadAbove<T> for Above<T> {
    fn above(&self) -> Option<Lever<T>> {
        Some(self.0)
    }
}

struct Setup {
    end: End,
    least: f64,
    most: f64,
    arm: f64,
    below: f64,
    above: f64,
}

fn ask<T: Decide, R>(
    form: &[T],
    s: &Setup,
    read: impl FnOnce(&Factor<'_, T>, crate::ReachBounds<'_, T>, Norms<T>, End) -> R,
) -> (R, Recorded) {
    let lever = |x: f64| geom_core::test_support::fixture_lever(T::from_f64(x));
    let above = Above(lever(s.above));
    let reach = crate::ReachBounds::lazy(lever(s.below), &above);
    let f = Factor {
        form: Bern(form.to_vec()),
        crossing: CrossingArm::Folded(LazyArm::known(lever(s.arm)), None),
        touching: reach,
        closes: Closes::EitherEnd,
    };
    let norms = Norms {
        least: T::from_f64(s.least),
        most: T::from_f64(s.most),
    };
    let bracket = Bracket::open();
    let got = read(&f, reach, norms, s.end);
    (got, bracket.finish())
}

/// The merge base's `end_read_factor` (1e90b1da10d), word for word.
fn base_end_read_factor<T: Decide>(
    f: &Factor<'_, T>,
    conceding: crate::ReachBounds<'_, T>,
    norms: Norms<T>,
    end: End,
    band: Band,
) -> Option<(NonzeroSign, CloseOrder)> {
    let arm = f.crossing.get()?;
    let coefficients: Vec<T> = match end {
        End::Start => f.form.0.clone(),
        End::Finish => f.form.0.iter().rev().copied().collect(),
    };
    let n = coefficients.len() - 1;
    for (order, named) in [(1, CloseOrder::First), (2, CloseOrder::Second)] {
        if order > n {
            break;
        }
        let lower = coefficients[..order]
            .iter()
            .fold(T::zero(), |m, b| m.max(b.abs()));
        if !matches!(
            touch(norms.magnitude(lower), conceding, band),
            Ok(geom_core::k_stats::Magnitude::Zero)
        ) {
            return None;
        }
        let quotient = Bern(
            (0..=n - order)
                .map(|j| {
                    coefficients[j + order] * binomial::<T>(n, j + order)
                        / binomial::<T>(n - order, j)
                })
                .collect(),
        );
        let (lo, hi) = quotient.hull();
        // The quotient's sign, tried positive (its least bounded off zero)
        // and then negative (its greatest): the reader door's question,
        // which records its answer once. Every `ContactRead::EndOrder`
        // decision is one of its attempts, so the door's name is the
        // decision's.
        let read = geom_core::k_stats::read_in_turn(
            ContactRead::EndOrder,
            [(Sign::Positive, lo), (Sign::Negative, -hi)],
            |(sign, x)| {
                Ok::<_, core::convert::Infallible>(
                    crate::dihedral::decide_positive(
                        ContactRead::EndOrder,
                        Margin::levered(x * norms.least, arm).hull_bound(),
                        band,
                    )
                    .map(|_| sign)
                    .map_err(|cause| geom_core::k_stats::Ended {
                        ending: cause.erased().into(),
                        report: (),
                    }),
                )
            },
        );
        match read {
            Ok(Ok(Sign::Positive)) => return Some((NonzeroSign::Positive, named)),
            Ok(Ok(Sign::Negative)) => return Some((NonzeroSign::Negative, named)),
            Ok(Ok(Sign::Zero)) => {
                unreachable!("an attempt answers the nonzero sign it asked")
            }
            // Neither sign answered at this order: the next order is read,
            // or the piece stays undecided.
            Ok(Err(_)) => {}
            Err(never) => match never {},
        }
    }
    None
}

fn head<T: Decide>(form: &[T], s: &Setup) -> (Option<ClosesAt>, Recorded) {
    ask(form, s, |f, r, n, e| end_read_factor(f, r, n, e, band()))
}
fn base<T: Decide>(form: &[T], s: &Setup) -> (Option<ClosesAt>, Recorded) {
    ask(form, s, |f, r, n, e| {
        base_end_read_factor(f, r, n, e, band()).map(|(sign, order)| ClosesAt { sign, order })
    })
}
/// Order one's two margins, decided bare: those left open.
fn order_one_open<T: Decide>(form: &[T], s: &Setup) -> Vec<Indeterminate> {
    let ((), log) = ask(form, s, |f, _, norms, end| {
        let mut b = f.form.0.clone();
        if end == End::Finish {
            b.reverse();
        }
        let n = b.len() - 1;
        let q = Bern(
            (0..n)
                .map(|j| b[j + 1] * binomial::<T>(n, j + 1) / binomial::<T>(n - 1, j))
                .collect(),
        );
        let (lo, hi) = q.hull();
        for x in [lo, -hi] {
            let _open = geom_core::k_stats::decide_passing(
                ContactRead::EndOrder,
                Margin::levered(x * norms.least, f.crossing.get().unwrap()).hull_bound(),
                band(),
                geom_core::SizedPass::Positive,
            );
        }
    });
    log.escalations.iter().map(|e| e.source).collect()
}

fn setup(r: &mut Rng) -> Setup {
    let least = if r.below(2) == 0 {
        1.0
    } else {
        0.3 + 0.7 * r.unit()
    };
    let arm = if r.below(2) == 0 {
        1.0
    } else {
        0.3 + 0.7 * r.unit()
    };
    Setup {
        end: if r.below(2) == 0 {
            End::Start
        } else {
            End::Finish
        },
        least,
        most: least
            * if r.below(2) == 0 {
                1.0
            } else {
                1.0 + 3.0 * r.unit()
            },
        arm,
        below: arm,
        above: arm
            * if r.below(2) == 0 {
                1.0
            } else {
                1.0 + 3.0 * r.unit()
            },
    }
}
fn form(r: &mut Rng) -> Vec<f64> {
    let n = r.below(13) as usize;
    let one_sign = r.below(4) != 0;
    let flip = if r.below(2) == 0 { 1.0 } else { -1.0 };
    let mut b: Vec<f64> = (0..=n)
        .map(|_| {
            let x = r.coefficient();
            if one_sign { flip * x.abs() } else { x }
        })
        .collect();
    if r.below(2) == 0 {
        b[0] = 0.0;
        b[n] = 0.0;
    }
    // Half the forms close at one end at order one or two, or nearly.
    if n > 1 && r.below(2) == 0 {
        let (z, large) = (band().zero(), 0.1 + r.unit());
        for x in &mut b {
            *x = flip * large * (0.5 + r.unit());
        }
        let near = [0.0, z * r.unit()][r.below(2) as usize];
        let next = flip * z * [0.0, r.unit(), 1.5 * r.unit(), 30.0 * r.unit()][r.below(4) as usize];
        (b[0], b[1]) = (near, next);
        if r.below(2) == 0 {
            b.reverse();
        }
    }
    b
}

fn seed() -> u64 {
    let s = std::env::var("R_SEED")
        .ok()
        .and_then(|s| s.parse().ok())
        .unwrap_or_else(|| {
            std::time::SystemTime::now()
                .duration_since(std::time::UNIX_EPOCH)
                .unwrap()
                .as_nanos() as u64
        });
    println!("R_SEED={s}");
    s
}
const DRAWS: usize = 250_000;

/// Claims 1 and 2: the answer is the base's, and an answer at order two holds
/// order one's open readings and nothing else.
#[test]
fn the_answer_is_the_bases_and_order_two_keeps_order_ones_open_readings() {
    fn check<T: Decide + core::fmt::Debug>(b: &[T], s: &Setup, count: &mut [usize; 6]) {
        let ((new, log), (old, _)) = (head(b, s), base(b, s));
        assert_eq!(new, old, "{b:?}");
        let margins = |e: Vec<Indeterminate>| format!("{:?}", e);
        let left: Vec<_> = log.escalations.iter().map(|e| e.source).collect();
        match new {
            Some(ClosesAt {
                order: CloseOrder::First,
                ..
            }) => {
                count[0] += 1;
                assert!(left.is_empty(), "{b:?}: {left:?}");
                assert_eq!(log.verdicts.len(), 2);
            }
            Some(ClosesAt {
                order: CloseOrder::Second,
                ..
            }) => {
                let open = order_one_open(b, s);
                count[if open.is_empty() { 1 } else { 2 }] += 1;
                if left.iter().any(|e| e.terminal_sliver) {
                    count[5] += 1;
                }
                assert_eq!(margins(left), margins(open), "{b:?}");
                assert_eq!(log.verdicts.len(), 2);
            }
            None => {
                count[if left.is_empty() { 3 } else { 4 }] += 1;
                assert!(left.len() <= 1 && log.verdicts.is_empty());
            }
        }
    }
    let mut r = Rng(seed());
    let (mut f, mut p, mut w) = ([0; 6], [0; 6], [0; 6]);
    for _ in 0..DRAWS {
        let (b, s) = (form(&mut r), setup(&mut r));
        check::<f64>(&b, &s, &mut f);
        let at: Vec<_> = b.iter().map(|&x| Interval::from_bounds(x, x)).collect();
        check::<Interval>(&at, &s, &mut p);
        let wide: Vec<_> = b
            .iter()
            .map(|&x| {
                let d = [0.0, 0.1 * x.abs(), band().zero() * r.unit()][r.below(3) as usize];
                Interval::from_bounds(x - d, x + d)
            })
            .collect();
        check::<Interval>(&wide, &s, &mut w);
    }
    println!("first / second clean / second open / none clean / none open / second terminal");
    println!("f64 {f:?}\npoint {p:?}\nbox {w:?}");
}

/// Claim 3 at one piece: a box and its member differ in order only where the
/// box holds an escalation.
#[test]
fn over_one_piece_a_box_that_differs_from_its_member_holds_an_escalation() {
    let mut r = Rng(seed());
    let (mut differ, mut both) = (0, 0);
    for _ in 0..DRAWS {
        let (b, s) = (form(&mut r), setup(&mut r));
        let (mut wide, mut member) = (vec![], vec![]);
        for &x in &b {
            let d = [0.0, 0.3 * x.abs(), band().zero() * r.unit()][r.below(3) as usize];
            let (lo, hi) = (x - d, x + d);
            wide.push(Interval::from_bounds(lo, hi));
            member.push([lo, hi, x][r.below(3) as usize]);
        }
        let (whole, log) = head(&wide, &s);
        let at: Vec<_> = member
            .iter()
            .map(|&x| Interval::from_bounds(x, x))
            .collect();
        for one in [head(&member, &s).0, head(&at, &s).0] {
            if let (Some(a), Some(c)) = (whole, one) {
                both += 1;
                if a != c {
                    differ += 1;
                    assert_eq!(a.sign, c.sign);
                    assert!(!log.escalations.is_empty(), "{wide:?} {member:?}");
                }
            }
        }
    }
    println!("both answered {both}, differed {differ}");
}

/// Claim 3 over a cover: the box settles its end piece deeper than its
/// member does, so the orders differ and neither holds an escalation.
#[test]
fn over_a_cover_a_box_and_its_member_part_on_the_order_with_no_escalation() {
    fn read<T: Decide + core::fmt::Debug>(
        c2: T,
    ) -> (
        String,
        Vec<(geom_core::Predicate, Sign)>,
        Vec<Indeterminate>,
    ) {
        let c = |x: f64| T::from_f64(x);
        let lever = |x: f64| geom_core::test_support::fixture_lever(c(x));
        let above = Above(lever(4.0));
        let arms = ContactArms {
            crossing: LazyArm::known(lever(1.0)),
            touching: crate::ReachBounds::lazy(lever(1.0), &above),
        };
        let one = || vec![Bern::constant(T::one())];
        // f = x·q, q of Bernstein coefficients (1.5·escalate, 1, c2, 1).
        let q = [c(1.5 * band().escalate()), c(1.0), c2, c(1.0)];
        let mut form = vec![T::zero()];
        for (j, &q) in q.iter().enumerate() {
            form.push(q * binomial::<T>(3, j) / binomial::<T>(4, j + 1));
        }
        let first = Piece::first(
            0,
            ParamMap::Affine(T::one(), T::zero()),
            Bern(form),
            (one(), one()),
            Regular::ByConstruction,
        );
        let next = Piece::first(
            1,
            ParamMap::Affine(T::one(), T::one()),
            Bern::constant(c(0.01)),
            (one(), one()),
            Regular::ByConstruction,
        );
        let bracket = Bracket::open();
        let got = decide_cover(vec![first, next], arms, None, band());
        let log = bracket.finish();
        (
            format!("{got:?}"),
            log.verdicts.iter().map(|v| (v.predicate, v.sign)).collect(),
            log.escalations.iter().map(|e| e.source).collect(),
        )
    }
    let member = read::<f64>(0.2);
    let point = read(Interval::from_bounds(0.2, 0.2));
    let whole = read(Interval::from_bounds(-0.2, 0.2));
    let half = read(Interval::from_bounds(0.1, 0.2));
    println!("member {member:?}\npoint {point:?}\nbox {whole:?}\nhalf {half:?}");
    assert_eq!(member.1, point.1, "the witness's two lanes");
    assert_eq!(
        member.1, half.1,
        "half the box records what its member does"
    );
    assert!(
        whole.1 == member.1 || !whole.2.is_empty(),
        "the box parts from its member with no escalation, so it is refused and not split"
    );
}

/// Where the whole of order one's margin lies in the band, what the base and
/// the head leave.
#[test]
fn an_order_one_wholly_in_band() {
    let z = band().zero();
    let s = Setup {
        end: End::Start,
        least: 1.0,
        most: 1.0,
        arm: 1.0,
        below: 1.0,
        above: 1.0,
    };
    let mut b = vec![Interval::from_bounds(1.0, 1.0); 13];
    b[0] = Interval::from_bounds(0.0, 0.0);
    b[1] = Interval::from_bounds(0.2 * z, 0.3 * z);
    for (name, (got, log)) in [("base", base(&b, &s)), ("head", head(&b, &s))] {
        println!("{name} {got:?} {:?}", log.escalations);
        assert_eq!(log.escalations.len(), 1, "{name}");
        assert!(
            !log.escalations[0].source.terminal_sliver,
            "{name}: refused as final"
        );
    }
}

/// An answer at order two for one sign leaves order one decided against the
/// other, over the same piece: its greatest coefficient is no less than order
/// two's least, since both hold the form's last.
#[test]
fn order_two_never_answers_where_order_one_may_say_the_other_sign() {
    let mut r = Rng(seed());
    let mut seen = 0;
    for _ in 0..DRAWS {
        let (b, s) = (form(&mut r), setup(&mut r));
        let wide: Vec<_> = b
            .iter()
            .map(|&x| {
                let d = [0.0, 0.5 * x.abs(), band().zero() * r.unit()][r.below(3) as usize];
                Interval::from_bounds(x - d, x + d)
            })
            .collect();
        let Some(ClosesAt {
            sign,
            order: CloseOrder::Second,
        }) = head(&wide, &s).0
        else {
            continue;
        };
        seen += 1;
        let ((), log) = ask(&wide, &s, |f, _, norms, end| {
            let mut b = f.form.0.clone();
            if end == End::Finish {
                b.reverse();
            }
            let n = b.len() - 1;
            let q = Bern(
                (0..n)
                    .map(|j| {
                        b[j + 1] * binomial::<Interval>(n, j + 1) / binomial::<Interval>(n - 1, j)
                    })
                    .collect(),
            );
            let (lo, hi) = q.hull();
            let other = match sign {
                NonzeroSign::Positive => -hi,
                NonzeroSign::Negative => lo,
            };
            let arm = f.crossing.get().unwrap();
            let _read = geom_core::k_stats::decide(
                ContactRead::EndOrder,
                Margin::levered(other * norms.least, arm).hull_bound(),
                band(),
            );
        });
        assert_eq!(log.verdicts.len(), 1, "{wide:?}: left open");
        assert_eq!(log.verdicts[0].sign, Sign::Negative, "{wide:?}");
    }
    println!("order two answered {seen}");
}

/// The same edge settled whole by the member and halved by the box: the
/// verdict's record holds a crossing piece for the one and not the other.
#[test]
fn a_lone_closing_piece_records_what_its_halved_box_does() {
    fn read<T: Decide>(c2: T) -> (Vec<(geom_core::Predicate, Sign)>, usize) {
        let c = |x: f64| T::from_f64(x);
        let arm = geom_core::test_support::fixture_lever(T::one());
        let arms = ContactArms {
            crossing: LazyArm::known(arm),
            touching: crate::ReachBounds::exact(arm),
        };
        let one = || vec![Bern::constant(T::one())];
        // A slope far off the band, so both answer at order one.
        let mut form = vec![T::zero()];
        for (j, &q) in [c(0.1), c(1.0), c2, c(1.0)].iter().enumerate() {
            form.push(q * binomial::<T>(3, j) / binomial::<T>(4, j + 1));
        }
        let piece = Piece::first(
            0,
            ParamMap::Affine(T::one(), T::zero()),
            Bern(form),
            (one(), one()),
            Regular::ByConstruction,
        );
        let bracket = Bracket::open();
        let got = decide_cover(vec![piece], arms, None, band());
        assert!(matches!(got, Ok(Contact::Crossing(_))));
        let log = bracket.finish();
        (
            log.verdicts.iter().map(|v| (v.predicate, v.sign)).collect(),
            log.escalations.len(),
        )
    }
    let member = read::<f64>(0.2);
    let whole = read(Interval::from_bounds(-0.2, 0.2));
    println!("member {member:?}\nbox {whole:?}");
    assert!(
        member.0 == whole.0 || whole.1 > 0,
        "parted with no escalation"
    );
}
