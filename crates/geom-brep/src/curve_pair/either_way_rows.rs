//! **Two conics across planes are one question, whichever is read across the
//! other** ([`super::by_either_way`]): a box and a member read one each way
//! answer and record alike, an answer keeps what its own road left open, and
//! a way that refuses leaves nothing beside the other's answer.

#![allow(clippy::unwrap_used, clippy::panic)]

use core::f64::consts::{PI, TAU};
use std::collections::BTreeMap;

use geom::{Curve3, StoresFoot};
use geom_core::k_stats::AttemptEnd;
use geom_core::sym::{ParamSymbol, with_session_retry};
use geom_core::{Band, Interval, Point3, Size, Sym, SymBudget, SymRetry, SymRules, Vec3};
use test_utils::fuzz;

use super::pose::{Coplanarity, EdgePairPose, Way, end_candidates};
use super::{
    Arm, Candidate, Flank, Found, Hit, MeetRefusal, Meeting, MeetingKind, Meetings, Method,
    PairWindowRead, Parting, Span, SpanEnd, by_either_way, meet, method, posed_meetings,
    says_meetings,
};

fn band() -> Band {
    Band::new(1e-9, 1e-8).unwrap()
}

/// An arc: centre, normal, zero direction, semi-axes (`None`, a circle), span.
#[derive(Clone, Copy, Debug)]
struct Arc {
    c: Vec3<f64>,
    n: Vec3<f64>,
    u: Vec3<f64>,
    a: f64,
    b: Option<f64>,
    span: (f64, f64),
}

impl Arc {
    /// Its carrier, `by` along `way` from where it is stated.
    fn at<T: StoresFoot>(&self, way: Vec3<f64>, by: T) -> Curve3<T> {
        let k = T::from_f64;
        let v = |v: Vec3<f64>| Vec3::new(k(v.x), k(v.y), k(v.z));
        let c = Point3::new(k(self.c.x), k(self.c.y), k(self.c.z)) + v(way) * by;
        match self.b {
            None => Curve3::circle(c, v(self.n), Size::fixture(k(self.a)), v(self.u)),
            Some(b) => Curve3::Ellipse(geom::Ellipse::new(
                geom::Frame::new(c, v(self.n), v(self.u)),
                Size::fixture(k(self.a)),
                Size::fixture(k(b)),
            )),
        }
    }
}

/// Two arcs, and the way the box's parameter moves the first.
#[derive(Clone, Copy, Debug)]
struct Pair {
    arcs: [Arc; 2],
    way: Vec3<f64>,
}

/// **What two conics meet at by the pick's way alone**, no question asked: its
/// record holds the readings that the question's leaves out, for a row on one
/// of them.
pub(super) fn by_the_picks_way<T: StoresFoot>(
    a: &Span<'_, T>,
    b: &Span<'_, T>,
    band: Band,
) -> Result<Meetings<T>, MeetRefusal<T>> {
    read_alone((a, b), &Way::alone(), band)
}

/// The meetings by one `way`, its ends read first as [`meet`] reads them.
fn read_alone<T: StoresFoot>(
    (a, b): (&Span<'_, T>, &Span<'_, T>),
    way: &Way,
    band: Band,
) -> Result<Meetings<T>, MeetRefusal<T>> {
    let (arm, found, ends) = ends_read((a, b), band);
    posed_meetings(arm, (a, b), (Coplanarity::Read, way), (found, &ends), band)
}

/// The arm of two conics, and their ends as [`meet`] reads them first.
fn ends_read<T: StoresFoot>(
    (a, b): (&Span<'_, T>, &Span<'_, T>),
    band: Band,
) -> (Arm, Found<T>, Vec<Candidate<T>>) {
    let Method::Closed(arm) = method(a.carrier().kind(), b.carrier().kind()) else {
        panic!("two conics are a closed form")
    };
    let mut found = Found::default();
    let ends = end_candidates(a, b, band);
    for &c in &ends {
        found.read(a, b, c, band);
    }
    (arm, found, ends)
}

/// How a pair is read.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
enum By {
    /// As [`meet`] reads it.
    Meet,
    /// The way the pick passes first, and then the pick's.
    OtherFirst,
    /// One way alone, the pick's or the `other`, its whole record its own.
    Alone { other: bool },
}

/// What a reading left: its answer, the verdicts, and the open readings.
#[derive(Clone, Debug, PartialEq, Eq)]
struct Left {
    /// Whether it is one curve, and how many points; `None` a refusal.
    answer: Option<(bool, usize)>,
    verdicts: Vec<String>,
    open: Vec<String>,
    /// Whether no split decides any of what is open.
    last: bool,
    /// Whether a way read alone came to the pick.
    picked: bool,
}

impl Pair {
    fn read<T: StoresFoot>(&self, by: T, how: By) -> Left {
        let k = T::from_f64;
        let [a, b] = self.arcs;
        let still = Vec3::new(0.0, 0.0, 0.0);
        let (ca, cb) = (a.at(self.way, by), b.at(still, k(0.0)));
        let (a, b) = (
            Span::new(&ca, (k(a.span.0), k(a.span.1))),
            Span::new(&cb, (k(b.span.0), k(b.span.1))),
        );
        let bracket = geom_core::k_stats::Bracket::open();
        let mut picked = false;
        let met = match how {
            By::Meet => meet(&a, &b, band()),
            By::OtherFirst => {
                let (arm, found, ends) = ends_read((&a, &b), band());
                by_either_way(arm, (&a, &b), [true, false], (&found, &ends), band())
            }
            By::Alone { other } => {
                let way = Way::asked(other);
                let met = read_alone((&a, &b), &way, band());
                picked = way.reached();
                way.settle(false);
                met
            }
        };
        let record = bracket.finish();
        let settled = met
            .as_ref()
            .err()
            .is_none_or(|e| matches!(e.fault.ending(), AttemptEnd::Undecided(_)));
        Left {
            answer: met
                .ok()
                .map(|m: Meetings<T>| (m.shared.is_some(), m.points.len())),
            verdicts: (record.verdicts.iter())
                .map(|v| format!("{}:{:?}", v.predicate, v.sign))
                .collect(),
            open: (record.escalations.iter())
                .map(|e| e.predicate().to_string())
                .collect(),
            last: settled && (record.escalations.iter()).all(|e| e.source.terminal_sliver),
            picked,
        }
    }

    /// [`Self::read`] over the symbolic box of `±w`, as the drive reads a leaf.
    fn over(&self, w: f64, how: By) -> Left {
        let budget = SymBudget {
            max_terms: 4096,
            max_degree: 128,
        };
        let read = || {
            let by = Sym::param_over(ParamSymbol::new(1), Interval::from_bounds(-w, w), -w, w);
            self.read::<Sym<Interval>>(by, how)
        };
        with_session_retry(budget, SymRules::shipped(), SymRetry::kept_atom(), read).0
    }
}

fn unit(rng: &mut fuzz::Rng) -> Vec3<f64> {
    loop {
        let v = Vec3::new(
            rng.range(-1.0, 1.0),
            rng.range(-1.0, 1.0),
            rng.range(-1.0, 1.0),
        );
        if (0.1..1.0).contains(&v.norm()) {
            return v.normalize();
        }
    }
}

/// A unit ball's rim and the quarter of its meridian that ends on it, in a
/// drawn frame, moved along the rim's axis.
fn rim_and_meridian(rng: &mut fuzz::Rng, rim_first: bool) -> Pair {
    let (n, c) = (unit(rng), unit(rng) * rng.range(0.0, 10.0));
    let (x, phi) = (n.orthonormal_basis().0, rng.range(-PI, PI));
    let u = x * phi.cos() + n.cross(x) * phi.sin();
    let arc = |n, span| Arc {
        c,
        n,
        u,
        a: 1.0,
        b: None,
        span,
    };
    let (rim, meridian) = (arc(n, (0.0, TAU)), arc(u.cross(n), (0.0, PI / 2.0)));
    let arcs = if rim_first {
        [rim, meridian]
    } else {
        [meridian, rim]
    };
    Pair { arcs, way: n }
}

/// **A turned rim and its meridian leave one record, whichever is read
/// across.** The two cross each other's planes alike, so which is picked is
/// rounding's at `f64` and the first over a box. Each frame is read by the
/// pick and with the pick turned over, its box against its middle: they
/// answer alike, with nothing open, and say where they meet: at the start of
/// both. Red where the readings of the way that answered are on the record.
#[test]
fn a_turned_rim_and_its_meridian_leave_one_record_by_either_way() {
    let mut rng = fuzz::pinned_sweep("turned_rim_and_meridian", 0x5eed);
    for case in 0..fuzz::scaled(60) {
        let pair = rim_and_meridian(&mut rng, case % 2 == 0);
        let point = pair.read::<f64>(0.0, By::Meet);
        assert_eq!(point.answer, Some((false, 1)), "{pair:?}");
        assert!(point.open.is_empty(), "{pair:?}: {:?}", point.open);
        let said = ["Meets:Zero", "OnFirst:Negative", "OnSecond:Negative"]
            .map(|it| format!("geom_brep::MeetRead::{it}"));
        assert!(point.verdicts.ends_with(&said), "{:?}", point.verdicts);
        assert_eq!(pair.read::<f64>(0.0, By::OtherFirst), point, "{pair:?}");
        for how in [By::Meet, By::OtherFirst] {
            assert_eq!(pair.over(1e-10, how), point, "{how:?} over a box, {pair:?}");
        }
    }
}

/// Two conics through about one point: `b` across `a` there, along it or
/// shallow to it, off it by nothing, by some of the band or far past it, each
/// span ending there or running past.
fn drawn(rng: &mut fuzz::Rng) -> Pair {
    let e = band().escalate();
    let p = unit(rng) * rng.log_uniform(0.01, 50.0);
    let na = unit(rng);
    let ua = na.orthonormal_basis().0;
    let ta = na.cross(ua);
    let lean = [
        PI / 2.0,
        0.0,
        rng.log_uniform(1e-8, 1e-1),
        rng.range(0.0, PI),
    ][rng.below(4)];
    let ub = if rng.below(2) == 0 {
        ua * lean.cos() + ta * lean.sin()
    } else {
        unit(rng)
    };
    let tilt = [PI / 2.0, rng.log_uniform(1e-8, 1e-1), rng.range(0.0, PI)][rng.below(3)];
    let square = (na - ub * na.dot(ub)).normalize();
    let nb = square * tilt.cos() + ub.cross(square) * tilt.sin();
    let ra = rng.log_uniform(1e-3, 1e3);
    let rb = [ra, rng.log_uniform(1e-2, 1e2)][rng.below(2)];
    let gap = [
        0.0,
        rng.range(0.0, 0.15) * e,
        rng.range(0.1, 4.0) * e,
        rng.log_uniform(4.0, 1e4) * e,
        rng.log_uniform(1e-5, 1e-1),
    ][rng.below(5)];
    let off = [na, ua, unit(rng)][rng.below(3)];
    let mut arc = |c, n, u, a: f64| Arc {
        c,
        n,
        u,
        a,
        b: (rng.below(4) == 0).then(|| a * rng.range(0.2, 0.999)),
        span: [
            (0.0, rng.range(0.05, PI)),
            (-rng.range(0.05, PI), 0.0),
            (-PI, PI),
            (-rng.range(0.02, 3.0), rng.range(0.02, 3.0)),
        ][rng.below(4)],
    };
    let arcs = [
        arc(p - ua * ra + off * gap, na, ua, ra),
        arc(p - ub * rb, nb, ub, rb),
    ];
    Pair {
        arcs,
        way: [off, unit(rng)][rng.below(2)],
    }
}

/// Whether an open reading is a test's that the question lets go with its
/// answer: the planes' ([`Way::passes`] in `conic_conic`), or the window's.
fn let_go(open: &str) -> bool {
    let window = [
        PairWindowRead::Off,
        PairWindowRead::OffSpan,
        PairWindowRead::On,
        PairWindowRead::Recedes,
        PairWindowRead::Ring,
        PairWindowRead::Width,
    ];
    open == EdgePairPose::PlaneApart.erased().to_string()
        || window.iter().any(|w| open == w.erased().to_string())
}

/// **A box with nothing open answers and records as each member does, read
/// either way, and one whose road left a reading open says so.** Drawn pairs,
/// each over a box of up to a thousand times the band against its ends, its
/// middle and two members between. Red where the readings of either way are
/// on the record, and red where an answer drops a reading its own way left
/// open but the two tests its sites give a reason for.
#[test]
fn a_box_with_nothing_open_records_as_its_members_by_either_way() {
    let mut rng = fuzz::start("a_box_with_nothing_open_records_as_its_members_by_either_way");
    let (mut closed, mut kept, mut gone, mut refused) = (0, 0, 0, 0);
    let mut wrong: BTreeMap<&str, Vec<String>> = BTreeMap::new();
    for _ in 0..fuzz::scaled(400) {
        let pair = drawn(&mut rng);
        let least = pair.arcs[0].a.min(pair.arcs[1].a);
        let w = (rng.log_uniform(1e-4, 1e3) * band().escalate()).min(0.05 * least);
        let over = Interval::from_bounds(-w, w);
        let (left, bare) = (
            pair.read(over, By::Meet),
            pair.read(over, By::Alone { other: false }),
        );
        if left.answer.is_none() {
            // Refused by both ways, the question's one escalation is a split's
            // to decide where any reading of either is, the tests' among them.
            let other = bare
                .picked
                .then(|| pair.read(over, By::Alone { other: true }));
            let last = bare.last && other.as_ref().is_none_or(|other| other.last);
            if left.last != last {
                wrong
                    .entry("a refusal")
                    .or_default()
                    .push(format!("{pair:?} by {w:e}: {left:?}, {bare:?}, {other:?}"));
            }
            refused += 1;
            continue;
        }
        if bare.answer.is_some() {
            let (test, own): (Vec<_>, Vec<_>) = bare.open.iter().partition(|o| let_go(o));
            gone += usize::from(!test.is_empty());
            kept += usize::from(!own.is_empty());
            if left.open.iter().ne(own) {
                wrong
                    .entry("an open reading")
                    .or_default()
                    .push(format!("{pair:?} by {w:e}: {bare:?} and {left:?}"));
            }
        }
        if !left.open.is_empty() {
            continue;
        }
        closed += 1;
        for d in [-w, w, 0.0, rng.range(-w, w), rng.range(-w, w)] {
            for how in [By::Meet, By::OtherFirst] {
                let member = pair.read::<f64>(d, how);
                // A member that refuses, or is open itself, is no claim
                // of the box's that it is read otherwise.
                if member.answer.is_none() || !member.open.is_empty() {
                    continue;
                }
                if (member.answer, &member.verdicts) != (left.answer, &left.verdicts) {
                    wrong
                        .entry("a member")
                        .or_default()
                        .push(format!("{pair:?} by {w:e} at {d:e}, {how:?}: {member:?}"));
                }
            }
        }
    }
    assert!(wrong.is_empty(), "{wrong:#?}; {}", fuzz::replay());
    assert!(
        closed > 0 && kept > 0 && gone > 0 && refused > 0,
        "{closed} closed, {kept} with a reading kept, {gone} with a test let go, {refused} refused"
    );
}

/// The unit circle about the origin, `ends` its span, and a circle of radius
/// `r` that passes through `(1, 0, 0)`, its own plane turned by `tilt` from
/// the first's: about the way it runs there where `about_its_run`, and
/// across it otherwise. `lean` turns that way from the first's. The first is
/// moved along its axis.
fn through_a_point(
    (r, tilt, lean): (f64, f64, f64),
    about_its_run: bool,
    ends: (f64, f64),
) -> Pair {
    let (x, z) = (Vec3::unit_x(), Vec3::unit_z());
    let out = Vec3::new(lean.cos(), lean.sin(), 0.0);
    let (n, u) = if about_its_run {
        (
            z * tilt.cos() + out * tilt.sin(),
            out * tilt.cos() - z * tilt.sin(),
        )
    } else {
        (z * tilt.cos() + z.cross(out) * tilt.sin(), out)
    };
    let arc = |c, n, u, a, span| Arc {
        c,
        n,
        u,
        a,
        b: None,
        span,
    };
    let origin = Vec3::new(0.0, 0.0, 0.0);
    let arcs = [
        arc(origin, z, x, 1.0, ends),
        arc(x - u * r, n, u, r, (-1.0, 1.0)),
    ];
    Pair { arcs, way: z }
}

/// What `pair` leaves over `±1e-10`, as [`meet`] reads it, and by each way
/// alone.
fn over_a_box(pair: &Pair) -> (Left, [Left; 2]) {
    let over = Interval::from_bounds(-1e-10, 1e-10);
    let alone = |other| pair.read(over, By::Alone { other });
    (pair.read(over, By::Meet), [alone(false), alone(true)])
}

/// Which open readings are there, each once.
fn rows(open: &[String]) -> Vec<&str> {
    let mut rows: Vec<_> = open.iter().map(String::as_str).collect();
    rows.sort_unstable();
    rows.dedup();
    rows
}

/// **A test that would have answered and did not goes with the answer**: the
/// planes' over a box that moves the first across the reading, on arcs that
/// meet at the first's end, and the window's on circles that cross square.
/// Red where either stays on the record beside the meeting found.
#[test]
fn a_test_passed_leaves_nothing_beside_the_answer() {
    let end = (-1.0, 0.0);
    let past = (-1.0, 0.7);
    let planes = through_a_point((1.0, 3e-7, 1.5), false, end);
    let window = through_a_point((1.0, PI / 2.0, 0.1), true, past);
    for (pair, test) in [
        (planes, EdgePairPose::PlaneApart.erased().to_string()),
        (window, PairWindowRead::Recedes.erased().to_string()),
    ] {
        let (left, [first, _]) = over_a_box(&pair);
        assert_eq!(rows(&first.open), [test.as_str()], "the way's own record");
        assert_eq!(left.answer, Some((false, 1)), "{test}");
        assert!(left.open.is_empty(), "{test}: {:?}", left.open);
        let member = pair.read::<f64>(0.0, By::Meet);
        assert_eq!(left.verdicts, member.verdicts, "{test}: box and member");
    }
}

/// **An answer keeps what else its way left open**: the height's extreme,
/// over a box that carries it across the band. They meet once all the same,
/// and the box is not closed. Red where an answer drops the open readings of
/// its way.
#[test]
fn an_answer_over_an_open_reading_stays_open() {
    let pair = through_a_point((1.0, 1e-6, 0.1), true, (-1.0, 0.0));
    let (left, [first, _]) = over_a_box(&pair);
    assert_eq!(left.answer, Some((false, 1)));
    assert_eq!(first.answer, left.answer);
    let extreme = EdgePairPose::Extreme.erased().to_string();
    assert!(rows(&first.open).contains(&extreme.as_str()), "{first:?}");
    assert_eq!(rows(&left.open), [extreme.as_str()], "{left:?}");
}

/// **Where the first way refuses, the other answers, and its answer is all
/// the record holds**: two arcs nearly in one plane that meet at the first's
/// end. Red where one way alone is read.
#[test]
fn where_the_first_way_refuses_the_other_answers() {
    let pair = through_a_point((1.0, 3e-7, 1e-3), false, (-1.0, 0.0));
    let (left, [first, other]) = over_a_box(&pair);
    assert_eq!((first.answer, first.picked), (None, true), "{first:?}");
    assert_eq!(other.answer, Some((false, 1)), "{other:?}");
    assert_eq!(left.answer, other.answer);
    assert!(left.open.is_empty(), "{:?}", left.open);
    let member = pair.read::<f64>(0.0, By::Meet);
    assert_eq!(left.verdicts, member.verdicts, "box and member");
}

/// **Two answers that differ say so**: every place on each span, every kind,
/// a touch's sides, and one meeting more or fewer. Red where one of them is
/// left off the record.
#[test]
fn every_difference_between_two_meetings_is_said() {
    let margin = geom_core::k_stats::decide_reported(
        EdgePairPose::SpanClear,
        geom_core::Margin::of(1.0),
        band(),
    )
    .unwrap()
    .margin;
    let on = Hit::On { t: 0.0, margin };
    let hits = [on, Hit::End(SpanEnd::Start), Hit::End(SpanEnd::Stop)];
    let at = |on_a, on_b, kind| Meeting {
        point: Point3::new(0.0, 0.0, 0.0),
        on_a,
        on_b,
        kind,
    };
    let touch = |of_first, of_second| MeetingKind::Touch {
        parting: Parting {
            normal: Vec3::unit_z(),
            of_first,
            of_second,
            ends: [(-1.0, -1.0), (1.0, 1.0)],
        },
    };
    let mut lists: Vec<Vec<Meeting<f64>>> = vec![Vec::new()];
    for a in hits {
        for b in hits {
            let inside = matches!((a, b), (Hit::On { .. }, Hit::On { .. }));
            if !inside {
                lists.push(vec![at(a, b, MeetingKind::AtEnd)]);
            }
        }
    }
    let sides = [Flank::Left, Flank::Right];
    let touches = sides.map(|one| sides.map(|other| touch(one, other)));
    let kinds = [
        MeetingKind::Crossing,
        MeetingKind::Undecided,
        MeetingKind::Along,
    ];
    for kind in kinds.into_iter().chain(touches.into_iter().flatten()) {
        lists.push(vec![at(on, on, kind)]);
    }
    let twice = |kind| vec![at(on, on, kind), at(on, on, kind)];
    lists.push(twice(MeetingKind::Crossing));
    let said: Vec<Vec<_>> = lists
        .iter()
        .map(|list| {
            let bracket = geom_core::k_stats::Bracket::open();
            says_meetings(list);
            let record = bracket.finish();
            record
                .verdicts
                .iter()
                .map(|v| (v.predicate, v.sign))
                .collect()
        })
        .collect();
    for (i, one) in said.iter().enumerate() {
        for (j, other) in said.iter().enumerate().skip(i + 1) {
            assert_ne!(one, other, "{:?} and {:?}", lists[i], lists[j]);
        }
    }
}
