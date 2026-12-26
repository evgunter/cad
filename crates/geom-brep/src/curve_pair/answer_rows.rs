//! **A meeting records its answer** ([`super::MeetAnswer`]) **and not how it
//! was read**, so the answer of a box is held to that of its members: what the
//! record says of each answer, the readings that go on past one left undecided
//! where the answer can still turn on it, and a draw of pairs whose box is set
//! beside a turn of the answer.

#![allow(clippy::unwrap_used, clippy::panic)]

test_utils::gated_to![
    "crates/geom-brep/src/curve_pair/polish.rs",
    "crates/geom-brep/src/curve_pair.rs",
    "crates/geom-brep/src/curve_pair/pose.rs",
    "crates/geom-brep/src/curve_pair/span.rs",
    "crates/geom-brep/src/curve_pair/walk.rs",
];

use core::f64::consts::{FRAC_PI_2, PI, TAU};
use std::sync::Arc;

use geom::{Circle, Curve3, Ellipse, Frame, NurbsCurve3, StoresFoot};
use geom_core::k_stats::Bracket;
use geom_core::spline::{KnotVector, Knots};
use geom_core::sym::with_session_rules;
use geom_core::{
    Band, Interval, MarginDiag, ParamSymbol, Point3, Real, Sign, Size, Sym, SymBudget, SymRules,
    UnitVec3, Vec3,
};
use test_utils::fuzz;

use super::{
    Candidate, Found, Hit, MeetAnswer, Meeting, MeetingKind, Meetings, Root, Span, SpanEnd, meet,
    polish,
};

type Boxed = Sym<Interval>;

const Z: f64 = 1e-9;

fn band() -> Band {
    Band::new(Z, 10.0 * Z).unwrap()
}

/// `f` over the box `c ± h`, as the driver reads a leaf.
fn over_a_box<R>(c: f64, h: f64, f: impl FnOnce(Boxed) -> R) -> R {
    let budget = SymBudget {
        max_terms: 4096,
        max_degree: 128,
    };
    let (lo, hi) = (c - h, c + h);
    let read = || {
        let all = Interval::from_bounds(lo, hi);
        f(Sym::param_over(ParamSymbol::new(1), all, lo, hi))
    };
    with_session_rules(budget, SymRules::shipped(), read).0
}

/// What a pair said: its answer spelled here and not by the record, `None`
/// where it refused, what the record holds, and how much it left open.
#[derive(Debug, PartialEq)]
struct Said {
    answer: Option<String>,
    record: Vec<(geom_core::Predicate, Sign)>,
    open: usize,
}

fn spelled<T: Real>(met: &Meetings<T>) -> String {
    let at = |hit: &Hit<T>| match hit {
        Hit::On { .. } => 'o',
        Hit::End(SpanEnd::Start) => 'S',
        Hit::End(SpanEnd::Stop) => 'T',
    };
    let kind = |kind: &MeetingKind<T>| match kind {
        MeetingKind::Crossing => "crossing".into(),
        MeetingKind::Touch { parting } => format!("{:?}{:?}", parting.of_first, parting.of_second),
        MeetingKind::AtEnd | MeetingKind::Along => String::new(),
        MeetingKind::Undecided => "undecided".into(),
    };
    let list = |list: &[Meeting<T>]| {
        let mut all: Vec<_> = list
            .iter()
            .map(|m| format!("{}{} {}", at(&m.on_a), at(&m.on_b), kind(&m.kind)))
            .collect();
        all.sort();
        all
    };
    let (points, beside) = (list(&met.points), list(&met.beside));
    let open = met.undecided.is_some();
    format!("{:?} {points:?} beside {beside:?} open {open}", met.shared)
}

fn said<T: StoresFoot>(a: &Span<'_, T>, b: &Span<'_, T>) -> Said {
    let bracket = Bracket::open();
    let met = meet(a, b, band());
    let log = bracket.finish();
    Said {
        answer: met.ok().as_ref().map(spelled),
        record: log.verdicts.iter().map(|v| (v.predicate, v.sign)).collect(),
        open: log.escalations.len(),
    }
}

fn circle<T: Real>([x, y, z]: [T; 3], r: T) -> Curve3<T> {
    let frame = Frame::new(Point3::new(x, y, z), Vec3::unit_z(), Vec3::unit_x());
    Curve3::Circle(Circle::new(frame, Size::fixture(r)))
}

fn ellipse<T: Real>([x, y, z]: [T; 3], a: T, b: T) -> Curve3<T> {
    let frame = Frame::new(Point3::new(x, y, z), Vec3::unit_z(), Vec3::unit_x());
    Curve3::Ellipse(Ellipse::new(frame, Size::fixture(a), Size::fixture(b)))
}

fn line<T: Real>(from: [T; 3], turn: T) -> Curve3<T> {
    let [x, y, z] = from;
    let along = UnitVec3::squared(Vec3::new(turn.cos(), turn.sin(), T::zero()));
    Curve3::line(Point3::new(x, y, z), along)
}

/// A straight spline of speed 1 from the origin along `x`.
fn rail<T: StoresFoot>() -> Curve3<T> {
    let knots = Knots::from(KnotVector::clamped(vec![0.0, 0.0, 1.0, 1.0], 1).unwrap());
    let net = vec![Point3::new(0.0, 0.0, 0.0), Point3::new(1.0, 0.0, 0.0)];
    let net = NurbsCurve3::new(knots, net, vec![1.0; 2]).unwrap();
    Curve3::Nurbs(Arc::new(net.fixture_at(T::from_f64)))
}

/// **The record is the answer and none of its route**: spans apart, one
/// crossing, one touch, an end on a span, a shared run each way. Red where a
/// reading of the route is on the log, and where any part of the answer is not.
#[test]
fn the_record_says_the_answer_and_nothing_else() {
    use MeetAnswer::{
        Another, AnotherBeside, Crosses, OnFirst, OnSecond, OpenBeside, Shared, SideOfFirst,
        SideOfSecond,
    };
    use Sign::{Negative, Positive, Zero};
    let unit = circle([0.0; 3], 1.0);
    let x = line([0.0; 3], 0.0);
    let back = line([0.0; 3], PI);
    let top = line([0.0, 1.0, 0.0], 0.0);
    let small = circle([0.0, 0.5, 0.0], 0.5);
    let thin = ellipse([0.0; 3], 1.0, 3e-6);
    let up = line([1.0 - 11.0 * Z, -1.0, 0.0], FRAC_PI_2);
    let half = Span::new(&unit, (0.0, PI));
    let long = Span::new(&x, (-2.0, 2.0));
    let one = |places: [Sign; 2]| {
        let [a, b] = places;
        vec![
            (Shared, Zero),
            (Another, Positive),
            (OnFirst, a),
            (OnSecond, b),
        ]
    };
    let with = |mut said: Vec<_>, more: &[(MeetAnswer, Sign)]| {
        said.extend(more);
        said
    };
    let run = |sense, places: &[[Sign; 2]]| {
        let mut said = vec![(Shared, sense), (OpenBeside, Zero)];
        for &[a, b] in places {
            said.extend([(Another, Positive), (OnFirst, a), (OnSecond, b)]);
        }
        said.extend([(Another, Zero), (AnotherBeside, Zero)]);
        said
    };
    let cases = [
        (
            "apart",
            said(&half, &Span::new(&x, (2.0, 3.0))),
            vec![(Shared, Zero), (Another, Zero)],
        ),
        (
            "a crossing",
            said(&Span::new(&unit, (-1.0, 1.0)), &long),
            with(one([Zero, Zero]), &[(Crosses, Positive), (Another, Zero)]),
        ),
        (
            "a touch",
            said(&half, &Span::new(&top, (-1.0, 1.0))),
            with(
                one([Zero, Zero]),
                &[
                    (Crosses, Zero),
                    (SideOfFirst, Negative),
                    (SideOfSecond, Negative),
                    (Another, Zero),
                ],
            ),
        ),
        (
            "a touch from inside",
            said(&half, &Span::new(&small, (0.0, PI))),
            with(
                one([Zero, Zero]),
                &[
                    (Crosses, Zero),
                    (SideOfFirst, Positive),
                    (SideOfSecond, Negative),
                    (Another, Zero),
                ],
            ),
        ),
        (
            "two crossings that the band cannot part",
            said(&Span::new(&thin, (-1.0, 1.0)), &Span::new(&up, (0.0, 2.0))),
            with(one([Zero, Zero]), &[(Crosses, Negative), (Another, Zero)]),
        ),
        (
            "an end on a span",
            said(&half, &Span::new(&x, (1.0, 2.0))),
            with(one([Negative, Negative]), &[(Another, Zero)]),
        ),
        (
            "a run",
            said(&long, &Span::new(&x, (1.0, 3.0))),
            run(Positive, &[[Zero, Zero]]),
        ),
        (
            "a run back",
            said(&long, &Span::new(&back, (1.0, 3.0))),
            run(Negative, &[[Zero, Zero]]),
        ),
    ];
    for (label, got, want) in cases {
        let want: Vec<_> = want.into_iter().map(|(row, s)| (row.erased(), s)).collect();
        assert_eq!(got.record, want, "{label}");
        assert_eq!(got.open, 0, "{label}");
    }
}

/// **The meetings are handed on in the order of what is said of them**, however
/// they were found, and the record says them in it: a reader that takes the
/// first takes one that a box and its member both list first.
#[test]
fn the_list_is_in_the_order_the_record_says_it() {
    let inside = Hit::On {
        t: 0.5,
        margin: MarginDiag::value(0.0),
    };
    let meeting = |on_a, kind| Meeting {
        point: Point3::<f64>::origin(),
        on_a,
        on_b: inside,
        kind,
    };
    let listed = [
        meeting(Hit::End(SpanEnd::Stop), MeetingKind::AtEnd),
        meeting(inside, MeetingKind::Crossing),
        meeting(inside, MeetingKind::Undecided),
    ];
    let read = |points: Vec<Meeting<f64>>| {
        let bracket = Bracket::open();
        let met = Meetings {
            shared: None,
            points,
            beside: Box::default(),
            undecided: None,
        }
        .in_said_order();
        met.says();
        let said = bracket.finish().verdicts;
        let said: Vec<_> = said.iter().map(|v| (v.predicate, v.sign)).collect();
        (format!("{:?}", met.points), said)
    };
    let forward = read(listed.to_vec());
    assert_eq!(forward, read(listed.into_iter().rev().collect()));
    assert_eq!(forward.1.len(), 1 + 4 + 3 + 4 + 1);
}

/// **A refusal on no margin says that it refused**, or a node that refused and
/// one that was never asked would leave one record: two circles on one sphere,
/// their planes a hundred-thousandth apart, whose crossings no basin proves.
#[test]
fn a_refusal_on_no_margin_is_on_the_record() {
    let (a, b) = super::meet_rows::circles_on_one_sphere(1e-5);
    let whole = (0.05, TAU - 0.05);
    let got = said(&Span::new(&a, whole), &Span::new(&b, whole));
    assert_eq!((&got.answer, got.open), (&None, 0));
    let refused = geom_core::k_stats::DoorRead::Unanswered.erased();
    let nothing_found =
        [MeetAnswer::Shared, MeetAnswer::Another].map(|it| (it.erased(), Sign::Zero));
    assert_eq!(got.record[0], (refused, Sign::Zero));
    assert_eq!(got.record[1..], nothing_found);
}

/// A box and its two ends, which answer otherwise: the box is left open.
fn is_left_open(boxed: &Said, members: &[Said; 2]) {
    let [one, two] = members;
    assert!(one.answer.is_some() && two.answer.is_some());
    assert!(one.answer != two.answer, "{members:?}");
    assert!(boxed.open > 0, "{boxed:?} against {members:?}");
}

/// **Two spans apart on carriers that some member reads as one curve leave
/// that open**: no meeting at any member, and whether they are said to be of
/// one curve is part of the answer. Two circles, one slid. Red where the
/// undecided reading goes with the route: the box then says no and a member
/// says yes, with nothing left open.
#[test]
fn whether_two_circles_apart_are_one_is_left_open_over_a_box() {
    fn slid<T: StoresFoot>(p: T) -> Said {
        let k = T::from_f64;
        let (a, b) = (
            circle([k(0.0); 3], k(1.0)),
            circle([k(0.0), p, k(0.0)], k(1.0)),
        );
        let (a, b) = (
            Span::new(&a, (k(-1.5), k(-1.0))),
            Span::new(&b, (k(0.0), k(1.0))),
        );
        said(&a, &b)
    }
    let boxed = over_a_box(0.0, 30.0 * Z, slid);
    is_left_open(&boxed, &[slid(0.0), slid(30.0 * Z)]);
}

/// **The same of two ellipses, one grown.**
#[test]
fn whether_two_ellipses_apart_are_one_is_left_open_over_a_box() {
    fn grown<T: StoresFoot>(p: T) -> Said {
        let k = T::from_f64;
        let (a, b) = (
            ellipse([k(0.0); 3], k(1.0), k(0.4)),
            ellipse([k(0.0); 3], p, k(0.4)),
        );
        let (a, b) = (
            Span::new(&a, (k(0.0), k(1.0))),
            Span::new(&b, (k(3.0), k(4.0))),
        );
        said(&a, &b)
    }
    let boxed = over_a_box(1.0, 30.0 * Z, grown);
    is_left_open(&boxed, &[grown(1.0), grown(1.0 + 30.0 * Z)]);
}

/// **The same of two lines end to end, one turned.** Red where the reading that
/// two lines are one leaves nothing.
#[test]
fn whether_two_lines_end_to_end_are_one_is_left_open_over_a_box() {
    fn turned<T: StoresFoot>(p: T) -> Said {
        let k = T::from_f64;
        let (a, b) = (line([k(0.0); 3], p), line([k(0.0); 3], k(0.0)));
        let (a, b) = (
            Span::new(&a, (k(0.0), k(1.0))),
            Span::new(&b, (k(-0.7), k(0.0))),
        );
        said(&a, &b)
    }
    let boxed = over_a_box(0.0, 30.0 * Z, turned);
    is_left_open(&boxed, &[turned(0.0), turned(30.0 * Z)]);
}

/// **Two lines whose overlap a box leaves undecided are left open where a
/// member shares a run**: a short span inside a long one, whose start is boxed
/// wider than the short one is long. Every end is read, so the box answers:
/// the lines alike all along, with their ends listed, and the lines that part,
/// with the one meeting that the short span's run joins to its end. A member
/// reads the run. Red where the overlap's reading goes with the route.
#[test]
fn an_overlap_that_may_hold_a_run_is_left_open() {
    for (turn, stop, half) in [(0.0, 6e-8, 5.5e-7), (-1.07e-7, 2.6e-6, 9.1e-6)] {
        fn long<T: StoresFoot>(start: T, turn: f64, stop: f64) -> Said {
            let k = T::from_f64;
            let own = line([k(0.0); 3], k(turn));
            let other = line([k(0.0); 3], k(0.0));
            said(
                &Span::new(&own, (start, k(0.06))),
                &Span::new(&other, (k(-stop), k(0.0))),
            )
        }
        let member = long(-0.72, turn, stop);
        let boxed = over_a_box(-0.72, half, |p| long(p, turn, stop));
        assert_eq!(member.open, 0, "{turn}: the member answers");
        assert!(boxed.answer != member.answer, "{turn}: another way");
        assert!(boxed.open > 0, "{turn}: {boxed:?}");
    }
}

/// **A part past a run that is none at some member is left open**: one spline,
/// a span starting where the other does or up to twice the zero short of it.
/// The cut's place is undecided and is on no log: the part's own pieces, read
/// against the cut, leave it open. Red where their readings go with the route.
#[test]
fn a_part_that_may_be_none_is_left_open() {
    fn cut<T: StoresFoot>(p: T) -> Said {
        let k = T::from_f64;
        let (a, b) = (rail::<T>(), rail::<T>());
        said(
            &Span::new(&a, (k(0.2), k(0.8))),
            &Span::new(&b, (k(0.2) + p, k(0.8))),
        )
    }
    let boxed = over_a_box(Z, 0.9 * Z, cut);
    let members = [cut(0.1 * Z), cut(1.9 * Z)];
    assert!(members[0].answer.is_some(), "{members:?}");
    assert!(boxed.open > 0, "{boxed:?}");
}

/// **A second crossing whose ring is open to a found one is not passed in
/// silence**: at a member in that ring the found one is no crossing, being
/// two, and the box says it is. In another's ring or off a span alike. A
/// candidate of any other root says nothing of the found one, and its open
/// ring is passed.
#[test]
fn an_open_ring_stands_where_a_found_crossing_turns_on_it() {
    let left = |root: fn() -> Root<Boxed>, ringed: bool| {
        over_a_box(10.0 * Z, 5.0 * Z, |p| {
            let k = Boxed::from_f64;
            let x = line([k(0.0); 3], k(0.0));
            let y = line([p, k(0.0), k(if ringed { 0.0 } else { 1.0 })], k(FRAC_PI_2));
            let whole = (k(-1.0), k(1.0));
            let (a, b) = (Span::new(&x, whole), Span::new(&y, whole));
            let on = |t| Hit::On {
                t,
                margin: MarginDiag::value(0.0),
            };
            let crossing = |at| Meeting {
                point: Point3::new(at, k(0.0), k(0.0)),
                on_a: on(at),
                on_b: on(k(0.0)),
                kind: MeetingKind::Crossing,
            };
            let mut found = Found::default();
            found.points.push(crossing(k(0.0)));
            if ringed {
                found.points.push(crossing(p));
            }
            let c = Candidate {
                point: Point3::new(p, k(0.0), k(0.0)),
                ta: p,
                tb: k(0.0),
                bound: None,
                root: root(),
            };
            let bracket = Bracket::open();
            found.read(&a, &b, c, band());
            bracket.finish().escalations.len()
        })
    };
    for ringed in [true, false] {
        assert!(left(|| Root::Crossing, ringed) > 0, "{ringed}: a crossing");
        assert_eq!(left(|| Root::Unread, ringed), 0, "{ringed}: any other");
    }
}

/// **A box that answers with nothing left open answers as each of its
/// members, and each of them answers**, over lines, circles and ellipses that pass near one point, and
/// over two copies of one, with any one quantity boxed. The box is set about
/// a pose so that its edge falls beside a place where the answer turns, short
/// of it or past it: past it, a box that says one thing says it falsely.
#[test]
fn a_box_answers_as_its_members_beside_a_turn() {
    /// The pose's first curve is of `kind`, the second a circle through the
    /// origin along `x`, or a copy of it.
    fn read<T: StoresFoot>(p: T, which: usize, at: &[f64; 8], kind: usize) -> Said {
        let q = |i: usize| if i == which { p } else { T::from_f64(at[i]) };
        let zero = T::zero();
        let (r, turn, off) = (q(0), q(1), q(2));
        let one = circle([zero, T::from_f64(at[7]), zero], T::from_f64(at[7]));
        let (s, c) = (turn.sin(), turn.cos());
        let (cx, cy) = (zero - s * r, off + c * r);
        let own = match kind {
            0 => line([zero, off, zero], turn),
            1 => circle([cx, cy, zero], r),
            2 => ellipse([cx, off + r, zero], r + r, r),
            _ => circle([zero, T::from_f64(at[7]) + off, zero], r),
        };
        said(
            &Span::new(&own, (q(3), q(4))),
            &Span::new(&one, (q(5), q(6))),
        )
    }
    let mut rng = fuzz::start("a_box_answers_as_its_members_beside_a_turn");
    for draw in 0..fuzz::scaled(40) {
        let kind = rng.below(4);
        let size = rng.log_uniform(0.1, 2.0);
        let sign = |r: &mut fuzz::Rng| if r.below(2) == 0 { 1.0 } else { -1.0 };
        let near = |r: &mut fuzz::Rng| match r.below(3) {
            0 => 0.0,
            1 => r.range(-15.0, 15.0) * Z,
            _ => r.range(-1.5, 1.5) * Z,
        };
        let r = match kind {
            3 => size + near(&mut rng),
            _ => rng.log_uniform(0.1, 2.0),
        };
        let turn = match rng.below(3) {
            0 => 0.0,
            1 => sign(&mut rng) * rng.log_uniform(1e-6, 1e-2),
            _ => rng.range(-1.5, 1.5),
        };
        // An arc's angle at the origin is a quarter turn back.
        let foot = if kind == 0 { 0.0 } else { -FRAC_PI_2 };
        let about = |r: &mut fuzz::Rng, foot: f64| {
            let reach = |r: &mut fuzz::Rng| match r.below(3) {
                0 => near(r),
                _ => r.range(0.1, 2.0),
            };
            let (lo, hi) = (foot - reach(r), foot + reach(r));
            if lo + 1e-6 < hi {
                (lo, hi)
            } else {
                (lo, lo + 0.5)
            }
        };
        let own = match kind {
            3 => {
                let from = rng.range(0.0, TAU);
                (from, from + rng.range(0.1, 2.0))
            }
            _ => about(&mut rng, foot),
        };
        let other = about(&mut rng, -FRAC_PI_2);
        let off = near(&mut rng);
        let at = [r, turn, off, own.0, own.1, other.0, other.1, size];
        let which = match kind {
            0 => 1 + rng.below(6),
            2 | 3 => [0, 2, 3, 4, 5, 6][rng.below(6)],
            _ => rng.below(7),
        };
        let c = at[which];
        let member = |x: f64| read(x, which, &at, kind).answer;
        // Out from the pose to where the answer first turns.
        let (first, side) = (member(c), sign(&mut rng));
        let mut step = 1e-11;
        while step < 1e-2 && member(c + side * step) == first {
            step *= 2.0;
        }
        let (mut same, mut turned) = (0.5 * step, step);
        for _ in 0..24 {
            let mid = 0.5 * (same + turned);
            if member(c + side * mid) == first {
                same = mid;
            } else {
                turned = mid;
            }
        }
        let past = rng.below(2) == 0;
        let h = if past { 1.02 * turned } else { 0.98 * same };
        let boxed = over_a_box(c, h, |p| read(p, which, &at, kind));
        if boxed.open > 0 || boxed.answer.is_none() {
            continue;
        }
        for j in 0..=8 {
            let x = c - h + 2.0 * h * f64::from(j) / 8.0;
            let answer = member(x);
            assert!(
                answer == boxed.answer,
                "draw {draw}: kind {kind}, {which} at {x:e} in {c:e} ± {h:e} of {at:?}: \
                 {answer:?} against the box's {:?}; {}",
                boxed.answer,
                fuzz::replay()
            );
        }
    }
}

/// **No answer of a line and a conic rests on where a polish lands**: read
/// again with every held polish at a place drawn at random, a pair says what
/// it said or refuses. A box's polish and its member's end at two places, so
/// an answer that turned on one would part from the other in silence. Two
/// splines can lose a meeting so (`super::joint_rows`).
#[test]
fn a_wild_polish_leaves_a_closed_forms_answer_or_a_refusal() {
    let mut rng = fuzz::start("a_wild_polish_leaves_a_closed_forms_answer_or_a_refusal");
    let (mut same, mut refused) = (0, 0);
    for draw in 0..fuzz::scaled(50) {
        let (r, squash) = (rng.log_uniform(0.1, 2.0), rng.range(0.2, 1.0));
        let conic = match rng.below(2) {
            0 => circle([0.0, r, 0.0], r),
            _ => ellipse([0.0, r * squash, 0.0], r, r * squash),
        };
        let off = [0.0, rng.range(-15.0, 15.0) * Z, rng.log_uniform(1e-6, 1e-2)][rng.below(3)];
        let lift = [0.0, rng.range(-15.0, 15.0) * Z][rng.below(2)];
        let turn = [0.0, rng.log_uniform(1e-6, 1e-2), rng.range(-1.5, 1.5)][rng.below(3)];
        let slant = [0.0, rng.log_uniform(1e-9, 1e-4), rng.range(-1.5, 1.5)][rng.below(3)];
        let (s, c) = (f64::sin(turn), f64::cos(turn));
        let (rise, level) = (f64::sin(slant), f64::cos(slant));
        let own = Curve3::line(
            Point3::new(0.0, off, lift),
            UnitVec3::squared(Vec3::new(c * level, s * level, rise)),
        );
        let (from, to) = (rng.range(0.0, 1.5), rng.range(0.0, 1.5));
        let (back, on) = (rng.range(0.1, 3.0), rng.range(0.1, 3.0));
        let (a, b) = (
            Span::new(&own, (-from, to)),
            Span::new(&conic, (-FRAC_PI_2 - back, -FRAC_PI_2 + on)),
        );
        let ways = if rng.below(2) == 0 {
            (&a, &b)
        } else {
            (&b, &a)
        };
        let first = said(ways.0, ways.1);
        if first.answer.is_none() || first.open > 0 {
            continue;
        }
        for _ in 0..3 {
            let seed = rng.next_u64();
            let wild = polish::wild::during(seed, || said(ways.0, ways.1));
            if wild.answer.is_none() || wild.open > 0 {
                refused += 1;
                continue;
            }
            same += 1;
            assert_eq!(
                wild.answer,
                first.answer,
                "draw {draw}: {own:?} against {conic:?}; {}",
                fuzz::replay()
            );
        }
    }
    assert!(
        same > 0 && refused > 0,
        "{same} said again, {refused} refused"
    );
}

/// **A touch whose way round a box is too wide to say is left open**, and its
/// kind undecided: a member reads the two alike or opposite. Red where the
/// reading leaves nothing: the box says that nothing was decided, and each
/// member a touch.
#[test]
fn a_touch_whose_way_round_is_not_shown_is_left_open() {
    use super::kind::{Flank, Parting};
    let k = Interval::from_f64;
    let read = |along: Interval| {
        let ways = (Vec3::unit_x(), Vec3::new(along, k(1.0), k(0.0)));
        let bracket = Bracket::open();
        let ends = [(k(0.0), k(0.0)); 2];
        let parting = Parting::read(Vec3::unit_z(), Flank::Left, ways, ends);
        let sides = parting.map(|p| (p.of_first, p.of_second));
        (sides, bracket.finish().escalations.len())
    };
    let alike = Some((Flank::Right, Flank::Left));
    let opposite = Some((Flank::Left, Flank::Left));
    assert_eq!(read(k(3.0)), (alike, 0));
    assert_eq!(read(k(-3.0)), (opposite, 0));
    assert_eq!(read(Interval::from_bounds(-3.0, 3.0)), (None, 1));
}

/// **`meet` hands its list on in that order**: a line that ends on a circle
/// inside its arc, and crosses it before. The end is read first, and the
/// crossing is said first.
#[test]
fn a_crossing_is_listed_before_an_end_that_was_read_before_it() {
    let unit = circle([0.0; 3], 1.0);
    let own = line([0.0; 3], 0.0);
    let (a, b) = (Span::new(&unit, (-1.0, 3.5)), Span::new(&own, (-2.0, 1.0)));
    let ends = |met: Meetings<f64>| -> Vec<bool> {
        let at_end = |m: &Meeting<f64>| matches!(m.on_b, Hit::End(_));
        met.points.iter().map(at_end).collect()
    };
    let found = super::meet_by_route(&a, &b, band()).unwrap();
    assert_eq!(ends(found), [true, false]);
    assert_eq!(ends(meet(&a, &b, band()).unwrap()), [false, true]);
}
