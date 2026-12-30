//! **A meeting records its answer** ([`super::said`]) **and not how it was
//! read**, so the answer of a box is held to that of its members: what the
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

use geom::{Circle, Curve3, Ellipse, Frame, NurbsCurve3, RingTorus, StoresFoot};
use geom_core::k_stats::Bracket;
use geom_core::spline::{KnotVector, Knots};
use geom_core::sym::with_session_rules;
use geom_core::{
    Arc2, Band, Interval, MarginDiag, ParamSymbol, Point2, Point3, Real, Sign, Size, Sym,
    SymBudget, SymRules, Tol, UnitVec3, Vec2, Vec3,
};
use test_utils::fuzz;

use crate::SketchLine;

use super::{
    Candidate, Found, Hit, InOnePlane, MeetFault, MeetRead, MeetRefusal, Meeting, MeetingKind,
    Meetings, Root, Sense, SketchSpan, Span, SpanEnd, meet, said as asked,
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
#[derive(Clone, Debug, PartialEq)]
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
    // Every field is named, so that a new one is spelled or left out by choice.
    let Meetings {
        shared,
        points,
        beside,
        undecided,
        took_in,
    } = met;
    let (points, beside) = (list(points), list(beside));
    let taken: Vec<_> = took_in.iter().map(|&(_, m)| m).collect();
    let (taken, open) = (list(&taken), undecided.is_some());
    format!("{shared:?} {points:?} beside {beside:?} took in {taken:?} open {open}")
}

fn said<T: StoresFoot>(a: &Span<'_, T>, b: &Span<'_, T>) -> Said {
    heard(|| meet(a, b, band()))
}

/// What the pair that `meet` reads said.
fn heard<T: Real>(meet: impl FnOnce() -> Result<Meetings<T>, MeetRefusal<T>>) -> Said {
    let bracket = Bracket::open();
    let met = meet();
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
    let along = UnitVec3::along(Vec3::new(turn.cos(), turn.sin(), T::zero()));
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
    use MeetRead::{Alike, Crosses, FirstFlank, Meets, OnFirst, OnSecond, SecondFlank, Whole};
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
    let inside = [(Meets, Zero), (OnFirst, Positive), (OnSecond, Positive)];
    let with = |more: &[(MeetRead, Sign)]| [&inside[..], more].concat();
    let touch = |first| {
        with(&[
            (Crosses, Negative),
            (FirstFlank, first),
            (SecondFlank, Negative),
        ])
    };
    let run = |alike| {
        let (first, more) = (
            [(Meets, Positive), (Alike, alike), (Whole, Positive)],
            &inside[1..],
        );
        [&first[..], more].concat()
    };
    let cases = [
        (
            "apart",
            said(&half, &Span::new(&x, (2.0, 3.0))),
            vec![(Meets, Negative)],
        ),
        (
            "a crossing",
            said(&Span::new(&unit, (-1.0, 1.0)), &long),
            with(&[(Crosses, Positive)]),
        ),
        (
            "a touch",
            said(&half, &Span::new(&top, (-1.0, 1.0))),
            touch(Negative),
        ),
        (
            "a touch from inside",
            said(&half, &Span::new(&small, (0.0, PI))),
            touch(Positive),
        ),
        (
            "two crossings that the band cannot part",
            said(&Span::new(&thin, (-1.0, 1.0)), &Span::new(&up, (0.0, 2.0))),
            with(&[(Crosses, Zero)]),
        ),
        (
            "an end on a span",
            said(&half, &Span::new(&x, (1.0, 2.0))),
            vec![(Meets, Zero), (OnFirst, Negative), (OnSecond, Negative)],
        ),
        (
            "a run",
            said(&long, &Span::new(&x, (1.0, 3.0))),
            run(Positive),
        ),
        (
            "a run back",
            said(&long, &Span::new(&back, (1.0, 3.0))),
            run(Negative),
        ),
    ];
    for (label, got, want) in cases {
        let want: Vec<_> = want.into_iter().map(|(row, s)| (row.erased(), s)).collect();
        assert_eq!(got.record, want, "{label}");
        assert_eq!(got.open, 0, "{label}");
    }
}

/// Meetings at two ends and two places inside, in the order the record says them.
fn listed() -> [Meeting<f64>; 4] {
    let inside = Hit::On {
        t: 0.5,
        margin: MarginDiag::value(0.0),
        members: crate::curve_pair::Members::Enclosed,
    };
    let meeting = |on_a, kind| Meeting {
        point: Point3::origin(),
        on_a,
        on_b: inside,
        kind,
    };
    [
        meeting(Hit::End(SpanEnd::Start), MeetingKind::AtEnd),
        meeting(Hit::End(SpanEnd::Stop), MeetingKind::AtEnd),
        meeting(inside, MeetingKind::Crossing),
        meeting(inside, MeetingKind::Undecided),
    ]
}

/// What `met` is handed out as, and its record.
fn handed_out(met: Meetings<f64>) -> (Meetings<f64>, Vec<(geom_core::Predicate, Sign)>) {
    let bracket = Bracket::open();
    let met = asked(|| Ok(met)).unwrap();
    let record = bracket.finish().verdicts;
    (met, record.iter().map(|v| (v.predicate, v.sign)).collect())
}

/// **The meetings are handed on in the order of what is said of them**, however
/// they were found, and the record says them in it: a reader that takes the
/// first takes one that a box and its member both list first. A place that one
/// took in stays with it.
#[test]
fn the_list_is_in_the_order_the_record_says_it() {
    let read = |points: Vec<Meeting<f64>>| {
        let stop = |m: &Meeting<f64>| matches!(m.on_a, Hit::End(SpanEnd::Stop));
        let of = points.iter().position(stop).unwrap();
        let (met, record) = handed_out(Meetings {
            shared: None,
            took_in: Box::new([(of, listed()[2])]),
            points,
            beside: Box::default(),
            undecided: None,
        });
        assert_eq!(met.took_in[0].0, 1, "the stop's place");
        (format!("{:?}", met.points), record)
    };
    let forward = read(listed().to_vec());
    assert_eq!(forward.0, format!("{:?}", listed()));
    assert_eq!(forward, read(listed().into_iter().rev().collect()));
}

/// **What was found before a refusal is handed on in that order too**, on the
/// points and beside a run: a reader may name the contact by its first.
#[test]
fn what_a_refusal_found_is_in_the_order_the_record_says_it() {
    let read = |found: Vec<Meeting<f64>>| {
        let bracket = Bracket::open();
        let refused = MeetRefusal {
            fault: MeetFault::Unsettled(crate::roots::Unsettled::Exhausted),
            unplaced: false,
            shared: None,
            beside: found.clone().into(),
            found,
        };
        let refusal = asked(|| Err::<Meetings<f64>, _>(refused)).unwrap_err();
        let record = bracket.finish().verdicts;
        let record: Vec<_> = record.iter().map(|v| (v.predicate, v.sign)).collect();
        assert_eq!(format!("{:?}", refusal.found), format!("{:?}", listed()));
        assert_eq!(format!("{:?}", refusal.beside), format!("{:?}", listed()));
        record
    };
    let forward = read(listed().to_vec());
    assert_eq!(forward, read(listed().into_iter().rev().collect()));
}

/// **Which list a meeting is in is said**: a point of the answer, a place that
/// one took in and of which, a meeting beside a run. Red where two of them leave
/// one record.
#[test]
fn which_list_a_meeting_is_in_is_said() {
    let [start, stop, crossing, _] = listed();
    let met = |points: &[_], beside: &[_], took_in: &[_]| {
        handed_out(Meetings {
            shared: Some(Sense::Same),
            points: points.to_vec(),
            beside: beside.into(),
            undecided: None,
            took_in: took_in.into(),
        })
        .1
    };
    let records = [
        met(&[start, stop, crossing], &[], &[]),
        met(&[start, stop], &[crossing], &[]),
        met(&[start, stop], &[], &[(0, crossing)]),
        met(&[start, stop], &[], &[(1, crossing)]),
    ];
    for (k, one) in records.iter().enumerate() {
        assert!(!records[..k].contains(one), "{one:?}");
    }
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
    assert_eq!(got.record, [(refused, Sign::Zero)], "and nothing was found");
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

/// **The same of two arcs of one sketch, which the carriers refuse and the spans
/// answer**: two that follow one another round a circle with a hair past the
/// escalation between, one slid square to the gap. Red where the answer that the
/// spans give leaves the carriers' refusal behind it unsaid.
#[test]
fn whether_two_arcs_that_the_spans_part_are_one_is_left_open_over_a_box() {
    fn slid<T: StoresFoot>(p: T) -> Said {
        let k = T::from_f64;
        let arc = |x: T, (from, to): (f64, f64)| {
            let centre = Point2::new(x, k(0.0));
            let round = Arc2 {
                centre,
                radius: k(0.14),
                sweep: k(to) - k(from),
            };
            let at = |t: f64| centre + Vec2::new(k(t).cos(), k(t).sin()) * k(0.14);
            SketchSpan::arc(at(from), at(to), round).unwrap()
        };
        let gap = 10.2 * Z / 0.14;
        let pair = InOnePlane::in_sketch(arc(k(0.0), (-0.5, 0.0)), arc(p, (gap, 0.5)));
        heard(|| pair.meet(band()))
    }
    let boxed = over_a_box(0.0, 3.0 * Z, slid);
    is_left_open(&boxed, &[slid(0.0), slid(3.0 * Z)]);
}

/// **The same of two arcs about one centre, one grown about a zero past the
/// other**: apart along the circle, in space and given in one plane, and end to
/// end at one vertex, where the carriers refuse and the spans answer. Red where
/// either answer drops the one-curve reading: in space where the spans are shown
/// clear, and in the plane where they are read apart past their vertex.
#[test]
fn whether_two_arcs_about_one_centre_are_one_is_left_open_over_a_box() {
    #[derive(Clone, Copy, Debug)]
    enum Held {
        InSpace,
        InOnePlane,
        AtAVertex,
    }
    fn grown<T: StoresFoot>(p: T, held: Held, eps: f64) -> Said {
        let k = T::from_f64;
        let band = Band::new(eps, 10.0 * eps).unwrap();
        let radius = k(1.0 + 1.1 * eps) + p;
        let from = if matches!(held, Held::AtAVertex) {
            0.5
        } else {
            1.0
        };
        if matches!(held, Held::InSpace) {
            let (a, b) = (circle([k(0.0); 3], k(1.0)), circle([k(0.0); 3], radius));
            let a = Span::new(&a, (k(0.0), k(0.5)));
            let b = Span::new(&b, (k(from), k(from + 0.5)));
            return heard(|| meet(&a, &b, band));
        }
        let centre = Point2::new(k(0.0), k(0.0));
        let at = |r: T, t: f64| centre + Vec2::new(k(t).cos(), k(t).sin()) * r;
        let arc = |r, start, from: f64| {
            let round = Arc2 {
                centre,
                radius: r,
                sweep: k(0.5),
            };
            SketchSpan::arc(start, at(r, from + 0.5), round).unwrap()
        };
        let one = arc(k(1.0), at(k(1.0), 0.0), 0.0);
        if matches!(held, Held::AtAVertex) {
            // The vertex is the first's end, a zero off the second's circle.
            let other = arc(radius, at(k(1.0), 0.5), from);
            let shared = [(SpanEnd::Stop, SpanEnd::Start)];
            let pair = InOnePlane::in_sketch(one, other).sharing(&shared, band);
            return heard(|| pair.meet(band));
        }
        let other = arc(radius, at(radius, from), from);
        heard(|| InOnePlane::in_sketch(one, other).meet(band))
    }
    for eps in [1e-9, 1e-6] {
        for held in [Held::InSpace, Held::InOnePlane, Held::AtAVertex] {
            let half = 0.2 * eps;
            let boxed = over_a_box(0.0, half, |p| grown(p, held, eps));
            let wide = grown(Interval::from_bounds(-half, half), held, eps);
            let members = [-half, half].map(|p| grown(p, held, eps));
            for (over, said) in [("a leaf", boxed), ("a box", wide)] {
                assert!(members[0].answer != members[1].answer, "{members:?}");
                assert!(members.iter().all(|m| m.answer.is_some()), "{members:?}");
                assert!(said.open > 0, "{held:?}, ε {eps}, {over}: {said:?}");
            }
        }
    }
}

/// **The same of two segments of one sketch line with a gap between that a box
/// carries past the escalation**: past it the two stand apart, and nothing asks
/// whether they are one line; short of it they are one. The one starts nearly a
/// zero beside the other's line, so that the spans part them at every member. Red
/// where the box says that they are one with nothing open.
#[test]
fn whether_two_segments_that_the_spans_part_are_one_is_left_open_over_a_box() {
    fn gap<T: StoresFoot>(p: T) -> Said {
        let k = T::from_f64;
        let segment = |(from, to): (T, T), y: f64| {
            let (from, to) = (Point2::new(from, k(y)), Point2::new(to, k(y)));
            SketchSpan::line(&SketchLine::through(from, to).unwrap(), to)
        };
        let one = segment((k(0.0), k(1e-4)), 0.0);
        let other = segment((k(1e-4) + p, k(1e-3)), 0.9 * Z);
        heard(|| InOnePlane::in_sketch(one, other).meet(band()))
    }
    // Past the escalation from each other, along the line or not.
    let (short, past) = (9.97 * Z, 17.0 * Z);
    let boxed = over_a_box(0.5 * (short + past), 0.5 * (past - short), gap);
    is_left_open(&boxed, &[gap(short), gap(past)]);
}

/// **And where the box says that the two are not one line**: the gap short of the
/// escalation at every member, and the one's start lifted off the other's line, so
/// that the lower edge reads one line and the box does not. Red where
/// [`super::pose::whether_one_left_open`] asks nothing of two lines not said to be one.
#[test]
fn whether_two_segments_not_said_to_be_one_are_is_left_open_over_a_box() {
    fn lifted<T: StoresFoot>(p: T) -> Said {
        let k = T::from_f64;
        let segment = |(from, to): (f64, f64), y: T| {
            let (from, to) = (Point2::new(k(from), y), Point2::new(k(to), y));
            SketchSpan::line(&SketchLine::through(from, to).unwrap(), to)
        };
        let one = segment((0.0, 1e-4), k(0.0));
        let other = segment((1e-4 + 9.97 * Z, 1e-3), p);
        heard(|| InOnePlane::in_sketch(one, other).meet(band()))
    }
    let (on, off) = (0.9 * Z, 3.0 * Z);
    let boxed = over_a_box(0.5 * (on + off), 0.5 * (off - on), lifted);
    let members = [lifted(on), lifted(off)];
    assert!(
        boxed.answer.as_ref().unwrap().starts_with("None"),
        "{boxed:?}"
    );
    is_left_open(&boxed, &members);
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

/// **The same of two spans of one spiric, one slid**: with a stretch of the oval
/// between them, a hair, and none, where the second runs the oval back. Red where
/// the reading that the two ovals are one goes with the walk's route: it is looked for
/// by name, since the walk can leave readings of its own beside it.
#[test]
fn whether_two_spirics_are_one_is_left_open_over_a_box() {
    /// A pose: the ring's two radii and the plane's offset, whether the second is
    /// stated the other way round, and the two spans.
    type Pose = ([f64; 3], bool, (f64, f64), (f64, f64));
    /// The first slid by `p` zeros along its own way at the parameter zero, its
    /// plane `out` zeros farther off than the second's: what the pair answers, and
    /// whether that they are one oval is left open.
    fn read<T: StoresFoot>(
        p: T,
        out: f64,
        ([major, minor, offset], back, s, t): Pose,
    ) -> (String, bool) {
        let k = T::from_f64;
        let placed = |at: Point3<T>, out: f64, back: bool| {
            let way = k(if back { -1.0 } else { 1.0 });
            Curve3::Spiric {
                frame: Frame::new(at, Vec3::unit_z() * way, Vec3::unit_x() * way),
                ring: RingTorus::fixture(k(major), k(minor), Tol::witness()),
                offset: k(offset + out * Z) * way,
            }
        };
        let own = placed(Point3::origin(), out, false);
        let along = own.deriv(k(0.0)).normalize();
        let slid = placed(Point3::origin() + along * (p * k(Z)), out, false);
        let bracket = Bracket::open();
        let met = meet(
            &Span::new(&slid, (k(s.0), k(s.1))),
            &Span::new(&placed(Point3::origin(), 0.0, back), (k(t.0), k(t.1))),
            band(),
        );
        let open = bracket.finish().escalations;
        let one = super::walk::PairWalkRead::OneSpiric.erased();
        let left = open.iter().any(|e| e.predicate() == one);
        (spelled(&met.unwrap()), left)
    }
    let r = 0.1668854678831881;
    let ring = [2.0, 1.0, 0.25];
    let apart = (ring, false, (1.5, 2.0), (0.0, 0.5));
    let hair = (
        [3.0 * r, r, -0.5 * r],
        false,
        (-0.5147398468400634, -0.5049894303358289),
        (-0.5049302780367869, -0.5014375730401751),
    );
    let end_to_end = (
        [
            0.36683788387829347,
            0.13451595603850938,
            0.05796298614167425,
        ],
        true,
        (1.28650235853594, 1.5153129454674736),
        (-1.6007336451288692, -1.5153129454674736),
    );
    for (what, pose, out, lo, hi, one) in [
        ("apart", apart, 0.0, 0.0, 30.0, 0.0),
        ("a hair apart", hair, 0.0, -1.02, 1.02, -0.816),
        ("end to end", end_to_end, 0.679, 0.0, 0.55, 0.0),
    ] {
        let (answer, open) = read(Interval::from_bounds(lo, hi), out, pose);
        let (one, _) = read(one, out, pose);
        assert!(answer.starts_with("None"), "{what}: {answer}");
        assert!(one.starts_with("Some"), "{what}: {one}");
        assert!(open, "{what}: {answer}");
    }
    // Slid past the zero throughout, no member is one, and that is not left open.
    let (answer, open) = read(Interval::from_bounds(4.0, 26.0), 0.0, apart);
    assert!(answer.starts_with("None") && !open, "{answer}");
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
                members: crate::curve_pair::Members::Enclosed,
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
                members: [crate::curve_pair::Members::Enclosed; 2],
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

/// **A root whose place slides across the ring of a found meeting is left
/// open**: a line that starts beside a circle and leaves its plane at a shallow
/// slant, lifted, so that where it crosses is nearer to its start than the
/// escalation at some members and past it at others. Nearer, the crossing is the
/// meeting at the start, and past it a place that the meeting took in. Red where
/// the ring is asked about the box's own place alone once that is past it.
#[test]
fn a_root_that_slides_across_a_found_meetings_ring_is_left_open() {
    let slant = 2.8e-3_f64;
    fn lifted<T: StoresFoot>(p: T, slant: f64) -> Said {
        let k = T::from_f64;
        let along = UnitVec3::along(Vec3::new(k(slant.cos()), k(0.0), k(slant.sin())));
        let own = Curve3::line(Point3::new(k(0.0), k(0.0), p), along);
        let round = circle([k(0.0), k(0.157), k(0.0)], k(0.157));
        let start = -FRAC_PI_2;
        said(
            &Span::new(&own, (k(-10.3 * Z), k(0.8))),
            &Span::new(&round, (k(start - 1.7), k(start + 0.5))),
        )
    }
    let half = 0.5 * Z * slant;
    let boxed = over_a_box(0.0, half, |p| lifted(p, slant));
    is_left_open(&boxed, &[lifted(-half, slant), lifted(half, slant)]);
}

/// **A box that answers with nothing left open answers as each of its members,
/// each of them answers, and they leave one record**, over lines, circles and
/// ellipses that pass near one point, and over two copies of one, with any one
/// quantity boxed, at the run's own tolerance. The box is set about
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
        let (a, b) = (Span::new(&own, (q(3), q(4))), Span::new(&one, (q(5), q(6))));
        heard(|| meet(&a, &b, Band::linear(Tol::witness()).unwrap()))
    }
    let z = Band::linear(Tol::witness()).unwrap().zero();
    let mut compared = 0;
    let mut rng = fuzz::start("a_box_answers_as_its_members_beside_a_turn");
    for draw in 0..fuzz::scaled(40) {
        let kind = rng.below(4);
        let size = rng.log_uniform(0.1, 2.0);
        let sign = |r: &mut fuzz::Rng| if r.below(2) == 0 { 1.0 } else { -1.0 };
        let near = |r: &mut fuzz::Rng| match r.below(3) {
            0 => 0.0,
            1 => r.range(-15.0, 15.0) * z,
            _ => r.range(-1.5, 1.5) * z,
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
            if lo + 1e3 * z < hi {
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
        let member = |x: f64| read(x, which, &at, kind);
        // Out from the pose to where the answer first turns.
        let (first, side) = (member(c).answer, sign(&mut rng));
        let mut step = 1e-2 * z;
        while step < 1e-2 && member(c + side * step).answer == first {
            step *= 2.0;
        }
        let (mut same, mut turned) = (0.5 * step, step);
        for _ in 0..24 {
            let mid = 0.5 * (same + turned);
            if member(c + side * mid).answer == first {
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
        compared += 1;
        for j in 0..=8 {
            let x = c - h + 2.0 * h * f64::from(j) / 8.0;
            let Said { answer, record, .. } = member(x);
            assert!(
                answer == boxed.answer && record == boxed.record,
                "draw {draw}: kind {kind}, {which} at {x:e} in {c:e} ± {h:e} of {at:?}: \
                 {answer:?} against the box's {:?}; {}",
                boxed.answer,
                fuzz::replay()
            );
        }
    }
    let draws = fuzz::scaled(40);
    assert!(
        16 * compared > draws,
        "{compared} of {draws} boxes compared"
    );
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
            UnitVec3::along(Vec3::new(c * level, s * level, rise)),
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
            let wild = super::polish::wild::during(seed, || said(ways.0, ways.1));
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
    let k = Interval::from_f64;
    let read = |along: Interval| {
        let ways = (Vec3::unit_x(), Vec3::new(along, k(1.0), k(0.0)));
        let bracket = Bracket::open();
        let alike = super::pose::same_way(ways.0, ways.1);
        (alike, bracket.finish().escalations.len())
    };
    assert_eq!(read(k(3.0)), (Some(true), 0));
    assert_eq!(read(k(-3.0)), (Some(false), 0));
    assert_eq!(read(Interval::from_bounds(-3.0, 3.0)), (None, 1));
}

/// **Both doors hand their list on in that order**: a half circle and the
/// chord that closes it, whose shared vertices are named with the arc's stop
/// first. They are found as they were named, and handed out start first.
#[test]
fn a_loops_two_vertices_are_listed_start_first_however_they_are_named() {
    let (right, left) = (Point2::new(1.0, 0.0), Point2::new(-1.0, 0.0));
    let round = Arc2 {
        centre: Point2::new(0.0, 0.0),
        radius: 1.0,
        sweep: PI,
    };
    let arc = SketchSpan::arc(right, left, round).unwrap();
    let chord = SketchLine::through(left, right).unwrap();
    let chord = SketchSpan::line(&chord, right);
    let (start, stop) = (SpanEnd::Start, SpanEnd::Stop);
    let named = [(stop, start), (start, stop)];
    let pair = InOnePlane::in_sketch(arc, chord).sharing(&named, band());
    let ends = |met: Meetings<f64>| -> Vec<bool> {
        let starts = |m: &Meeting<f64>| matches!(m.on_a, Hit::End(SpanEnd::Start));
        met.points.iter().map(starts).collect()
    };
    assert_eq!(ends(pair.meet_by_route(band()).unwrap()), [false, true]);
    assert_eq!(ends(pair.meet(band()).unwrap()), [true, false]);
}
