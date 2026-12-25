//! **The router's questions at both edges of the band**: a box whose
//! members stand on both sides of a question's edge keeps an escalation,
//! and one whose members stand on one side records what they record
//! (ERROR-DESIGN E6; the pose's module docs, "What the router records").

#![allow(clippy::unwrap_used, clippy::panic)]

use crate::curve_pair::pose::EdgePairPose;
use core::f64::consts::TAU;
use geom::Curve3;
use geom_core::k_stats::Bracket;
use geom_core::{Interval, Point3, Predicate, Sign, Size, UnitVec3, Vec3};

use super::meet_rows::{ZERO, band};
use super::pose::pose;
use super::span::Span;

/// The answers of the router's questions, in order, and the questions left
/// open.
type Asked = (Vec<(Predicate, Sign)>, Vec<Predicate>);

/// Whether the spans' own bounds read the pair apart between the router's
/// screens and its tilt (`EdgePairPose::SpanClear`), so that the questions
/// after them are not asked.
fn cleared(asked: &Asked) -> bool {
    asked
        .0
        .iter()
        .any(|v| v.0 == EdgePairPose::SpanClear.erased())
}

fn asked<T: geom::StoresFoot>(a: (&Curve3<T>, (f64, f64)), b: (&Curve3<T>, (f64, f64))) -> Asked {
    let at = |(t0, t1): (f64, f64)| (T::from_f64(t0), T::from_f64(t1));
    let questions = [
        EdgePairPose::StandsApart,
        EdgePairPose::EndToEnd,
        EdgePairPose::RunsLevel,
        EdgePairPose::StandsOff,
        EdgePairPose::SpanClear,
    ]
    .map(EdgePairPose::erased);
    let bracket = Bracket::open();
    let _ = pose(&Span::new(a.0, at(a.1)), &Span::new(b.0, at(b.1)), band());
    let log = bracket.finish();
    let answers = log.verdicts.iter().map(|v| (v.predicate, v.sign));
    let open = log.escalations.iter().map(|e| e.predicate());
    (
        answers.filter(|v| questions.contains(&v.0)).collect(),
        open.filter(|p| questions.contains(p)).collect(),
    )
}

/// A circle of radius `r` about the origin in `z = 0`, whole.
fn circle<T: geom::StoresFoot>(r: f64) -> Curve3<T> {
    let (zero, one) = (T::zero(), T::one());
    let axis = Vec3::new(zero, zero, one);
    let at = Vec3::new(one, zero, zero);
    Curve3::circle(Point3::origin(), axis, Size::fixture(T::from_f64(r)), at)
}

/// A metre of line along a circle of radius 100 where it touches it, at sine
/// `sine` to its plane: the two meet, so nothing reads them apart. The tilt over the nearer span's reach, half a metre,
/// is `sine / 2`, and over the farther's is definite.
fn shallow_crossing<T: geom::StoresFoot>(sine: T) -> Asked {
    let (zero, one) = (T::zero(), T::one());
    let along = UnitVec3::squared(Vec3::new(one, zero, sine));
    let rim = Point3::new(zero, T::from_f64(100.0), zero);
    let a = Curve3::line(rim, along);
    asked((&a, (-0.5, 0.5)), (&circle(100.0), (0.0, TAU)))
}

/// A two-metre line over the middle of a unit circle, at `height` above
/// its plane, leaning by nine tenths of the band's zero over its reach.
fn level_over_a_circle<T: geom::StoresFoot>(height: T) -> Asked {
    let (zero, one) = (T::zero(), T::one());
    let lean = T::from_f64(0.9 * ZERO);
    let a = Curve3::line(
        Point3::new(zero, zero, height),
        UnitVec3::squared(Vec3::new(one, zero, lean)),
    );
    asked((&a, (-1.0, 1.0)), (&circle(1.0), (0.0, TAU)))
}

/// The box's reading beside its two ends', of a pair that every one of them
/// leaves to the router.
fn over(
    (lo, hi): (f64, f64),
    at: impl Fn(f64) -> Asked,
    boxed: impl Fn(Interval) -> Asked,
) -> (Asked, [Asked; 2]) {
    let read = (boxed(Interval::from_bounds(lo, hi)), [at(lo), at(hi)]);
    assert!(![&read.0, &read.1[0], &read.1[1]].into_iter().any(cleared));
    read
}

/// **A tilt in the band's gap at every member is answered "not level"**.
/// Red where a tilt in the gap is left undecided.
#[test]
fn a_box_whose_tilt_lies_in_the_gap_records_what_its_members_do() {
    let (boxed, members) = over(
        (4.0 * ZERO, 18.0 * ZERO),
        shallow_crossing::<f64>,
        shallow_crossing::<Interval>,
    );
    assert!(boxed.1.is_empty(), "{boxed:?}");
    assert_eq!(members, [boxed.clone(), boxed]);
}

/// **A box that holds a level pair and one that is not is undecided.**
/// Red where a tilt that straddles the zero's edge is answered.
#[test]
fn a_box_across_the_tilts_zero_is_left_undecided() {
    let (boxed, [level, not]) = over(
        (1.0 * ZERO, 8.0 * ZERO),
        shallow_crossing::<f64>,
        shallow_crossing::<Interval>,
    );
    let row = EdgePairPose::RunsLevel.erased();
    assert!(level.0.contains(&(row, Sign::Positive)), "{level:?}");
    assert!(not.0.contains(&(row, Sign::Zero)), "{not:?}");
    assert_eq!(boxed.1, [row], "{boxed:?}");
}

/// **A box whose tilt crosses the band's far edge holds no level pair**, so
/// it records what its members do. The question's edge is the zero, and the
/// far edge parts no pairs of it. Red where a tilt that reaches past the
/// gap is left undecided.
#[test]
fn a_box_across_the_tilts_far_edge_records_what_its_members_do() {
    let (boxed, members) = over(
        (10.0 * ZERO, 20.0 * ZERO),
        shallow_crossing::<f64>,
        shallow_crossing::<Interval>,
    );
    assert_eq!(members[0], members[1], "one answer at both ends");
    assert_eq!(boxed, members[0], "and over the box");
}

/// **A box that holds a line level in the plane and one off it is
/// undecided**, the parallel margin short of the far edge at both. Red where
/// a height that straddles the far edge is answered.
#[test]
fn a_box_across_the_heights_far_edge_is_left_undecided() {
    let (boxed, [on, off]) = over(
        (9.5 * ZERO, 10.4 * ZERO),
        level_over_a_circle::<f64>,
        level_over_a_circle::<Interval>,
    );
    let row = EdgePairPose::StandsOff.erased();
    assert!(on.0.contains(&(row, Sign::Zero)), "{on:?}");
    assert!(off.0.contains(&(row, Sign::Positive)), "{off:?}");
    assert_eq!(boxed.1, [row], "{boxed:?}");
}

/// A line of length `long` over a circle of radius `r`, its middle `shift`
/// from the centre and `lift` above the plane, at sine `sine` to it.
fn lifted_crossing<T: geom::StoresFoot>(
    (long, r): (f64, f64),
    [sine, lift, shift]: [T; 3],
) -> Asked {
    let (zero, one) = (T::zero(), T::one());
    let along = UnitVec3::squared(Vec3::new(one, zero, sine));
    let a = Curve3::line(Point3::new(shift, zero, lift), along);
    let half = 0.5 * long;
    asked((&a, (-half, half)), (&circle(r), (0.0, TAU)))
}

/// **Over random boxes that leave the router nothing undecided, every member
/// records what the box does.** The sine, the lift and the shift run at the
/// band's own size as often as past it. A member or a box that the spans' own
/// bounds read apart is not the router's, and is passed over. Red where a question answers a box
/// that straddles its edge (the tilt's zero, the margins' far edge).
#[test]
fn a_box_the_router_answers_records_what_its_members_do() {
    let mut rng = test_utils::fuzz::start("curve_pair::router_question_rows");
    let mut decided = 0;
    for _ in 0..test_utils::fuzz::scaled(120) {
        // Long enough to pass over the rim, where the two come near.
        let long = rng.range(0.01, 2.0);
        let spans = (long, long * rng.range(0.05, 0.49));
        let reach = 0.5 * long;
        let lo = [2.0 / reach, 14.0, 14.0].map(|k| rng.range(0.0, k) * ZERO);
        let hi = lo.map(|x| x + rng.range(0.0, 1.0).powi(3) * 10.0 * ZERO);
        let boxed: [Interval; 3] = core::array::from_fn(|i| Interval::from_bounds(lo[i], hi[i]));
        let over = lifted_crossing(spans, boxed);
        if !over.1.is_empty() || cleared(&over) {
            continue;
        }
        for corner in 0..8u8 {
            let at = core::array::from_fn(|i| if corner >> i & 1 == 0 { lo[i] } else { hi[i] });
            let member = lifted_crossing::<f64>(spans, at);
            if cleared(&member) {
                continue;
            }
            decided += 1;
            assert_eq!(
                member,
                over,
                "{spans:?}, {lo:?} to {hi:?}, at {at:?}; {}",
                test_utils::fuzz::replay()
            );
        }
    }
    assert!(
        decided >= test_utils::fuzz::scaled(120),
        "{decided} members were the router's"
    );
}

/// Audit draw: two segments end to end, leaning by about the band, so that
/// whether the four ends are on one line turns inside the box.
#[test]
fn zz_audit_end_to_end_lines() {
    use super::MeetingKind;
    use geom_core::test_support::members::{Draw, Tally, off, trial};
    use geom_core::{Decide, Tol};
    type Off = (f64, f64, f64);
    fn segment<T: Decide>(p: [Point3<T>; 2]) -> Option<(Curve3<T>, T)> {
        let d = p[1] - p[0];
        Some((Curve3::line(p[0], UnitVec3::squared(d)), d.norm()))
    }
    fn told<T: geom::StoresFoot>(
        p: T,
        (start, y0, y1, long): (Off, Off, Off, f64),
    ) -> Option<String> {
        let zero = T::zero();
        let a = segment([Point3::new(-T::one(), zero, zero), Point3::origin()])?;
        let b = segment([
            Point3::new(off(p, start), off(p, y0), zero),
            Point3::new(T::from_f64(long), off(p, y1), zero),
        ])?;
        let tol = Tol::witness();
        let band = geom_core::Band::linear(tol).unwrap();
        let met = super::meet(
            &Span::new(&a.0, (zero, a.1)),
            &Span::new(&b.0, (zero, b.1)),
            band,
        )
        .ok()?;
        let kinds: Vec<_> = met
            .points
            .iter()
            .map(|m| match m.kind {
                MeetingKind::Crossing => "crossing",
                MeetingKind::Touch { .. } => "touch",
                MeetingKind::AtEnd => "end",
                MeetingKind::Along => "along",
                MeetingKind::Undecided => "undecided",
            })
            .collect();
        Some(format!("shared {:?} {kinds:?}", met.shared))
    }
    let tol = Tol::witness();
    let eps = tol.eps();
    let mut draw = Draw(0x0a0d_1703);
    let mut tally = Tally::default();
    let (mut certifying, mut past) = (0, 0);
    let mut said = std::collections::BTreeMap::new();
    for _ in 0..12_000 {
        let place =
            |draw: &mut Draw, of: &[f64]| (0.0, draw.pick(of) * eps, draw.pick(&[0.0, 1.0, -1.0]));
        let start = place(&mut draw, &[0.0, 0.0, 0.5, -0.5, 5.0, -5.0, 12.0]);
        let y0 = place(&mut draw, &[0.0, 0.0, 0.5, 0.95]);
        let y1 = place(&mut draw, &[0.0, 0.5, 0.95, 1.05, 5.0, 9.5, 10.5, 30.0]);
        let half = draw.pick(&[0.02, 0.2, 2.0, 12.0]) * eps;
        let pose = (start, y0, y1, draw.pick(&[0.5, 1.0, 3.0]));
        let run = |f: &dyn Fn() -> Option<String>| {
            let bracket = Bracket::open();
            let got = f();
            (got, bracket.finish())
        };
        let (got, log) = run(&|| told(Interval::from_bounds(-half, half), pose));
        let (mid, own) = run(&|| told(0.0, pose));
        if got.is_some() && log.escalations.is_empty() && got == mid && log.verdicts == own.verdicts
        {
            certifying += 1;
            let mut odd = None;
            for k in -100..=100 {
                let p = half * f64::from(k) / 100.0;
                let (one, rec) = run(&|| told(p, pose));
                if one != got {
                    odd.get_or_insert((p, one, rec.verdicts == log.verdicts));
                }
            }
            if let Some((p, one, alike)) = odd {
                past += 1;
                if past < 7 {
                    println!(
                        "CERTIFIES PAST {pose:?} ±{half:e}: box {got:?}, at {p:e} {one:?} (record alike: {alike})"
                    );
                }
            }
        }
        trial(
            &mut tally,
            (half, tol),
            |p| {
                let got = told(p, pose);
                *said.entry(got.clone()).or_insert(0) += 1;
                got
            },
            |p| told(p, pose),
            || format!("{pose:?} ±{half:e}"),
        );
    }
    tally.shown.clear();
    println!("certifying {certifying}, past another answer {past}; {said:?} {tally:?}");
}
