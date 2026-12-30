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

use super::pose::{Coplanarity, EdgePairPose, Way, end_candidates, feet};
use super::{
    Arm, Candidate, Flank, Found, Hit, MeetFault, MeetRefusal, Meeting, MeetingKind, Meetings,
    Method, PairWindowRead, Parting, Span, SpanEnd, by_either_way, meet, method, posed_meetings,
    said,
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
    read_alone((a, b), &Way::new(false), band)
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
    let ends = end_candidates(a, b, &[], band);
    for end in &ends {
        found.read_end(a, b, end, band);
    }
    (arm, found, feet(&ends))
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
            By::OtherFirst => said(|| {
                let (arm, found, ends) = ends_read((&a, &b), band());
                by_either_way(arm, (&a, &b), [true, false], (&found, &ends), band())
            }),
            By::Alone { other } => {
                let way = Way::new(other);
                let met = read_alone((&a, &b), &way, band());
                picked = way.reached();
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

    /// Whether the member `d` leaves a reading of its spans' ends open, which
    /// come before the question.
    fn ends_open(&self, d: f64) -> bool {
        let still = Vec3::new(0.0, 0.0, 0.0);
        let [a, b] = self.arcs;
        let (ca, cb) = (a.at(self.way, d), b.at(still, 0.0));
        let (a, b) = (Span::new(&ca, a.span), Span::new(&cb, b.span));
        let bracket = geom_core::k_stats::Bracket::open();
        let _ = ends_read((&a, &b), band());
        !bracket.finish().escalations.is_empty()
    }

    /// The pair in the other order. The parameter moves the arc that is first
    /// now.
    fn swapped(self) -> Self {
        let [a, b] = self.arcs;
        Self {
            arcs: [b, a],
            ..self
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
        assert_eq!(point.verdicts, said, "{pair:?}");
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

/// The parameter of `p`, which stands on `arc`'s conic.
fn param(arc: &Arc, p: Vec3<f64>) -> f64 {
    let (v, w) = (arc.n.cross(arc.u), p - arc.c);
    (w.dot(v) / arc.b.unwrap_or(arc.a)).atan2(w.dot(arc.u) / arc.a)
}

/// A conic in the plane of normal `n` through `q + d·h`, and through `q − d·h`
/// too where one of its axes is along `d`: a circle, or an ellipse as thin as
/// one in ten thousand. Its zero direction is at neither point, but by the
/// draw, and its span starts, ends or runs on at one of them.
fn through(rng: &mut fuzz::Rng, (q, d, n): (Vec3<f64>, Vec3<f64>, Vec3<f64>), h: f64) -> Arc {
    let a = rng.log_uniform(1e-3, 10.0).max(2.0 * h);
    let b = [a, a * rng.range(0.2, 0.999), a * rng.log_uniform(1e-4, 0.3)][rng.below(3)];
    let out = n.cross(d) * [1.0, -1.0][rng.below(2)];
    let turned = |phi: f64| out * phi.cos() + n.cross(out) * phi.sin();
    let (phi, t) = (rng.range(-PI, PI), rng.range(-PI, PI));
    let (c, u) = match rng.below(3) {
        // The minor axis along the chord, the major, and neither.
        0 if h < 0.9 * b => (q - out * (a * (1.0 - (h / b).powi(2)).sqrt()), out),
        1 => (q - out * (b * (1.0 - (h / a).powi(2)).sqrt()), d),
        _ => {
            let u = turned(phi);
            (
                q + d * h - u * (a * t.cos()) - n.cross(u) * (b * t.sin()),
                u,
            )
        }
    };
    let mut arc = Arc {
        c,
        n,
        u,
        a,
        b: (b < a).then_some(b),
        span: (0.0, 0.0),
    };
    let (at, other) = (param(&arc, q + d * h), param(&arc, q - d * h));
    let run = [rng.range(0.05, 3.0), rng.log_uniform(1e-4, 3.0)][rng.below(2)];
    arc.span = [
        (at, at + run),
        (at - run, at),
        (at - run, at + rng.range(0.05, 3.0)),
        (at, at + TAU),
        (-PI, PI),
        (other, other + run),
    ][rng.below(6)];
    arc
}

/// Two conics through two common points, or one, on the line where their
/// planes meet. The planes stand square, at any angle, or within a hair of
/// one, and the chord between the points is of any length, or so short that
/// each conic rises over the other's plane by about the band.
fn drawn_through_a_chord(rng: &mut fuzz::Rng) -> Pair {
    let (z, e) = (band().zero(), band().escalate());
    let (q, na) = (unit(rng) * rng.log_uniform(0.01, 10.0), unit(rng));
    let d = na.orthonormal_basis().0;
    let tilt = [
        PI / 2.0,
        rng.log_uniform(1e-7, 1.0),
        rng.range(0.05, PI - 0.05),
    ][rng.below(3)];
    let nb = na * tilt.cos() + d.cross(na) * tilt.sin();
    let h = [
        (rng.log_uniform(1e-4 * z, e) / tilt.sin()).sqrt().min(1.0),
        rng.log_uniform(1e-9, 1.0),
        rng.range(0.0, 1.0),
    ][rng.below(3)];
    let (mut a, b) = (through(rng, (q, d, na), h), through(rng, (q, d, nb), h));
    let off = [na, d, unit(rng)][rng.below(3)];
    a.c = a.c + off * [0.0, rng.range(0.0, 2.0) * e, rng.log_uniform(e, 1e-3)][rng.below(3)];
    let arcs = if rng.below(2) == 0 { [a, b] } else { [b, a] };
    Pair {
        arcs,
        way: [off, unit(rng)][rng.below(2)],
    }
}

/// **A box with nothing open answers and records as each member does, read
/// either way, and one whose road left a reading open says so.** Drawn pairs,
/// each over a box of up to a thousand times the band against its ends, its
/// middle and two members between; none of them refuses, and none is open by
/// its own pick.
///
/// **A member left open by its ends is passed whole**, and so is what it
/// refuses on later: an end left undecided is not divided out of the pose, so
/// the question that follows is another than its box's. The ends are read
/// before the question, and `f64` can bound a foot far out less closely than a
/// box does
/// (`work/leafrecord/an-end-far-out-reads-in-the-gap-at-f64-where-its-box-decides-it.md`).
///
/// **A member is held to its box by the way that the box answered by.** Where
/// the box refuses by the first way and answers by the other, a member can
/// answer by the first over a reading it leaves open, and is passed where by
/// the other it answers alike and leaves nothing open, its own verdicts the
/// box's
/// ([`the_way_a_box_closes_by_closes_its_members`]).
///
/// Red where the readings of either way are on the record, and where an answer
/// drops a reading its own way left open.
#[test]
fn a_box_with_nothing_open_records_as_its_members_by_either_way() {
    let mut rng = fuzz::start("a_box_with_nothing_open_records_as_its_members_by_either_way");
    let mut read = Boxes::default();
    read.draw(&mut rng, fuzz::scaled(600));
    read.hold(&fuzz::replay());
}

/// **The same of four fixed draws**, each of which holds a box that is red
/// where a window's turn that may reach the span is passed over
/// (`PairWindowRead::Width`): it then answers that there is no meeting where
/// members cross or refuse. A fresh draw misses such a box about every second
/// time.
#[test]
fn fixed_draws_of_boxes_record_as_their_members_by_either_way() {
    let mut read = Boxes::default();
    for seed in [2498, 2529, 2531, 2590] {
        read.draw(&mut fuzz::Rng::from_seed(seed), 10);
    }
    read.hold("the seeds are fixed");
}

/// Boxes read against their members: how many closed, kept a reading open and
/// refused, and what is wrong.
#[derive(Default)]
struct Boxes {
    counts: (usize, usize, usize),
    wrong: BTreeMap<&'static str, Vec<String>>,
}

impl Boxes {
    fn draw(&mut self, rng: &mut fuzz::Rng, cases: usize) {
        let Self {
            counts: (closed, kept, refused),
            wrong,
        } = self;
        for case in 0..cases {
            let pair = if case % 2 == 0 {
                drawn(rng)
            } else {
                drawn_through_a_chord(rng)
            };
            let least =
                (pair.arcs.iter()).fold(f64::MAX, |least, arc| least.min(arc.b.unwrap_or(arc.a)));
            let w = (rng.log_uniform(1e-5, 1e3) * band().escalate()).min(0.05 * least);
            let over = Interval::from_bounds(-w, w);
            let (left, bare) = (
                pair.read(over, By::Meet),
                pair.read(over, By::Alone { other: false }),
            );
            if left.answer.is_none() {
                // Refused by both ways, the question's one escalation is a split's
                // to decide where any reading of either is.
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
                *refused += 1;
                continue;
            }
            if bare.answer.is_some() && left.open != bare.open {
                wrong
                    .entry("an open reading")
                    .or_default()
                    .push(format!("{pair:?} by {w:e}: {bare:?} and {left:?}"));
            }
            if !left.open.is_empty() {
                *kept += 1;
                continue;
            }
            *closed += 1;
            for d in [-w, w, 0.0, rng.range(-w, w), rng.range(-w, w)] {
                if pair.ends_open(d) {
                    continue;
                }
                for how in [By::Meet, By::OtherFirst] {
                    let member = pair.read::<f64>(d, how);
                    let what = if member.answer.is_none() {
                        "a member that refuses"
                    } else if !member.open.is_empty() {
                        // The way the member's own pick passes is not its record.
                        if how == By::OtherFirst {
                            continue;
                        }
                        if bare.answer.is_none() {
                            let by_its_way = pair.read::<f64>(d, By::Alone { other: true });
                            if by_its_way.open.is_empty()
                                && by_its_way.answer == left.answer
                                && member.verdicts == left.verdicts
                            {
                                continue;
                            }
                        }
                        "a member left open"
                    } else if (member.answer, &member.verdicts) != (left.answer, &left.verdicts) {
                        "a member"
                    } else {
                        continue;
                    };
                    let pose = format!("{pair:?} by {w:e} at {d:e}, {how:?}: {member:?}");
                    wrong.entry(what).or_default().push(pose);
                }
            }
        }
    }

    /// Nothing is wrong; `replay` says how to draw them again.
    fn hold(&self, replay: &str) {
        let Self {
            counts: (closed, kept, refused),
            wrong,
        } = self;
        let count: BTreeMap<_, _> = wrong.iter().map(|(what, all)| (what, all.len())).collect();
        assert!(wrong.is_empty(), "{count:?} {wrong:#?}; {replay}",);
        println!("{closed} closed, {kept} with a reading kept, {refused} refused");
    }
}

/// **Two very thin ellipses that touch end on close by the other way**: the
/// first way refuses over the box, and answers at each member with the window's
/// zero left open. By the other, box and members leave nothing open, and all of
/// them say one meeting.
#[test]
fn the_way_a_box_closes_by_closes_its_members() {
    let v = Vec3::new;
    let pair = Pair {
        arcs: [
            Arc {
                c: v(
                    0.24357627519830957,
                    -0.011134953022711776,
                    0.10712680514219025,
                ),
                n: v(
                    0.40460018012170723,
                    -0.6997514854065802,
                    -0.5887669767546128,
                ),
                u: v(
                    -0.6898572448239688,
                    0.18909771902924358,
                    -0.6988125889119483,
                ),
                a: 0.03647749109710205,
                b: Some(7.400185720793447e-6),
                span: (3.1051162067298974, 9.388301513909484),
            },
            Arc {
                c: v(-1.5075522832209074, 0.4089172331355367, -0.5591821574252305),
                n: v(-0.3963115708898297, -0.7143863511233152, 0.5767055402088234),
                u: v(
                    -0.9089056301578381,
                    0.21652600428944352,
                    -0.3563804777675553,
                ),
                a: 2.326137838407334,
                b: Some(0.010995996435535265),
                span: (1.0375228035108939, 3.801277238693377),
            },
        ],
        way: v(
            0.00040489043844032103,
            0.7391335698827992,
            -0.6735587590819692,
        ),
    };
    let w = 5.881340155059655e-11;
    let over = Interval::from_bounds(-w, w);
    let [first, other] = [false, true].map(|other| By::Alone { other });
    let one = Some((false, 1));
    assert_eq!(pair.read(over, first).answer, None);
    let whole = pair.read(over, By::Meet);
    for left in [&whole, &pair.read(over, other)] {
        assert!(left.answer == one && left.open.is_empty(), "{left:?}");
    }
    for d in [-w, 0.0, w] {
        let member = pair.read::<f64>(d, By::Meet);
        assert_eq!(member.answer, one, "at {d:e}");
        assert_eq!(
            rows(&member.open),
            [PairWindowRead::On.erased().to_string()]
        );
        let by_its_way = pair.read::<f64>(d, other);
        assert!(
            by_its_way.answer == one
                && by_its_way.open.is_empty()
                && member.verdicts == whole.verdicts,
            "at {d:e}: {by_its_way:?}"
        );
    }
}

/// Two unit circles that cross square at `(1, 0, 0)`, the first a short arc of
/// `±len`, moved along its tangent there: they meet at the middle of any box
/// about 0.
fn square_crossing(len: f64) -> Pair {
    let (x, y, z) = (Vec3::unit_x(), Vec3::unit_y(), Vec3::unit_z());
    let arc = |c, n, span| Arc {
        c,
        n,
        u: x,
        a: 1.0,
        b: None,
        span,
    };
    Pair {
        arcs: [
            arc(Vec3::new(0.0, 0.0, 0.0), z, (-len, len)),
            arc(x * 2.0, y, (PI - 1.0, PI + 1.0)),
        ],
        way: y,
    }
}

/// **A box that holds a crossing never answers that there is none**, in either
/// order ([`square_crossing`]), by the way whose window it is: it is not
/// decided whether the window's turn reaches the short arc, and the turn is
/// read all the same. Red where it is passed over.
#[test]
fn a_box_that_holds_a_crossing_is_not_answered_as_none() {
    let (one, w) = (square_crossing(0.01), 0.02);
    for (pair, other) in [(one, false), (one.swapped(), true)] {
        let left = pair.read(Interval::from_bounds(-w, w), By::Alone { other });
        assert_ne!(left.answer, Some((false, 0)), "{left:?}");
    }
}

/// **The same of the whole question, and at the drive's scalar**, which is
/// read by the one way alone: there the other refuses, and takes seconds.
#[test]
fn a_box_that_holds_a_crossing_is_not_answered_as_none_by_the_whole_question() {
    for (len, w) in [(0.003, 1e-3), (0.1, 0.05)] {
        let one = square_crossing(len);
        for pair in [one, one.swapped()] {
            let middle = pair.read::<f64>(0.0, By::Meet);
            assert_eq!(middle.answer, Some((false, 1)), "{len}: {middle:?}");
            let left = pair.read(Interval::from_bounds(-w, w), By::Meet);
            assert_ne!(left.answer, Some((false, 0)), "{len} by {w}: {left:?}");
        }
    }
    let left = square_crossing(0.01).over(0.15, By::Alone { other: false });
    assert_ne!(left.answer, Some((false, 0)), "{left:?}");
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

/// **An answer keeps what its way left open**, a test's that could only have
/// answered sooner too: the planes' over a box that moves the first across the
/// reading, on arcs that meet at the first's end; the window's on circles that
/// cross square; and the height's extreme, over a box that carries it across
/// the band. They meet once all the same, and no box is closed. Red where an
/// answer drops an open reading of its way.
#[test]
fn an_answer_over_an_open_reading_stays_open() {
    let end = (-1.0, 0.0);
    let planes = through_a_point((1.0, 3e-7, 1.5), false, end);
    let window = through_a_point((1.0, PI / 2.0, 0.1), true, (-1.0, 0.7));
    let extreme = through_a_point((1.0, 1e-6, 0.1), true, end);
    for (pair, row) in [
        (planes, EdgePairPose::PlaneApart.erased().to_string()),
        (window, PairWindowRead::Recedes.erased().to_string()),
        (extreme, EdgePairPose::Extreme.erased().to_string()),
    ] {
        let (left, [first, _]) = over_a_box(&pair);
        assert_eq!(left.answer, Some((false, 1)), "{row}");
        assert_eq!(first.answer, left.answer, "{row}");
        assert!(rows(&left.open).contains(&row.as_str()), "{left:?}");
        assert_eq!(left.open, first.open, "{row}");
    }
}

/// **A crossing whose polish runs past a seam answers over a box and at its
/// members**: two pairs of conics nearly in one plane that cross twice, one
/// curve's seam beside a crossing. Each member read answers as its box does,
/// which leaves its windows open. Red where the polish is held at the seam
/// ([`Span::search_run`]): the members then refuse by both ways.
#[test]
fn a_crossing_whose_polish_runs_past_a_seam_answers_at_every_member() {
    let v = Vec3::new;
    let short_across_thin = Pair {
        arcs: [
            Arc {
                c: v(-0.1442547905504722, -2.234041668363041, -0.5449885913890745),
                n: v(0.17860791334896411, -0.8295492716837116, 0.5291003866357996),
                u: v(0.26532086067744054, 0.5584335285860115, 0.7859750855086685),
                a: 1.717869030866675,
                b: None,
                span: (-0.001945831873176381, 0.0019458318741764134),
            },
            Arc {
                c: v(0.47104520390127425, -1.3353278190825262, 0.6562188122185199),
                n: v(0.1784352594289361, -0.8299124095401647, 0.5285889241024317),
                u: v(0.3347281995544026, -0.4539711794788114, -0.8257525056732709),
                a: 0.23606725811855256,
                b: Some(0.18531753745335303),
                span: (-2.5976390404089194, 3.685546266770667),
            },
        ],
        way: v(0.22420326508306715, -0.6314098196071213, -0.742330476021155),
    };
    let two_rims = Pair {
        arcs: [
            Arc {
                c: v(1.51005766023029, -0.10632119649189603, 3.315492880836738),
                n: v(0.874427048674593, 0.27205215200422894, -0.40170258044492174),
                u: v(-0.297074698028431, 0.9548542421706658, 0.0),
                a: 3.417086288844676,
                b: None,
                span: (-1.3536853284144332, 4.929499978765153),
            },
            Arc {
                c: v(-1.04977150280115, -0.9027369039898331, -2.79611096936256),
                n: v(0.8744266544042049, 0.2720520293386416, -0.4017035217672307),
                u: v(0.48485821953599795, -0.5191213125848968, 0.703864738261916),
                a: 3.417086288844676,
                b: None,
                span: (-0.9112505040606298, 5.371934803118957),
            },
        ],
        way: v(-0.297074698028431, 0.9548542421706658, 0.0),
    };
    for (pair, w) in [
        (short_across_thin, 1.8540992104219978e-12),
        (two_rims, 1e-12),
    ] {
        let left = pair.read(Interval::from_bounds(-w, w), By::Meet);
        assert!(left.answer.is_some(), "{left:?}");
        for d in [-w, -0.3 * w, 0.0, 0.3 * w, w] {
            assert_eq!(
                pair.read::<f64>(d, By::Meet).answer,
                left.answer,
                "at {d:e}"
            );
        }
    }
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

/// **Two conics in planes square to each other are no one curve, and nothing is
/// left open of it**: a circle's arc and an ellipse a metre from it, each
/// conic through the other's plane. Red where the one-curve reading is kept: the
/// nearer way up to pair the two is a tie there, and at `f64` the reading is no
/// number.
#[test]
fn two_conics_in_square_planes_leave_no_one_curve_open() {
    let x = Vec3::unit_x();
    let arc = |c, n, b, span| Arc {
        c,
        n,
        u: x,
        a: 1.0,
        b,
        span,
    };
    let arcs = [
        arc(x * 0.0, Vec3::unit_z(), None, (PI - 0.1, PI + 0.1)),
        arc(x, Vec3::unit_y(), Some(0.4), (-PI, PI)),
    ];
    let pair = Pair { arcs, way: x };
    let member = pair.read::<f64>(0.0, By::Meet);
    assert_eq!(member.answer, Some((false, 0)));
    assert!(member.open.is_empty(), "{:?}", member.open);
    let boxed = pair.read(Interval::from_bounds(-1e-9, 1e-9), By::Meet);
    assert_eq!(boxed.answer, member.answer);
    let one_curve = EdgePairPose::OneCurve.erased().to_string();
    assert!(!boxed.open.contains(&one_curve), "{:?}", boxed.open);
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
    let on = Hit::On {
        t: 0.0,
        margin,
        members: crate::curve_pair::Members::Enclosed,
    };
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
    let records: Vec<Vec<_>> = lists
        .iter()
        .map(|list| {
            let bracket = geom_core::k_stats::Bracket::open();
            let _ = said(|| {
                Ok(Meetings {
                    shared: None,
                    points: list.clone(),
                    beside: Box::default(),
                    undecided: None,
                    took_in: Box::default(),
                })
            });
            let record = bracket.finish();
            record
                .verdicts
                .iter()
                .map(|v| (v.predicate, v.sign))
                .collect()
        })
        .collect();
    for (i, one) in records.iter().enumerate() {
        for (j, other) in records.iter().enumerate().skip(i + 1) {
            assert_ne!(one, other, "{:?} and {:?}", lists[i], lists[j]);
        }
    }
}

/// **A refusal on no margin says what was found before it**, which a reader
/// may ask for: whether a meeting is, where on each span, its kind, and one
/// that has no place. Red where the record says only that it was refused.
#[test]
fn a_refusal_on_no_margin_says_what_was_found() {
    let record = |found: Vec<Meeting<f64>>, unplaced| {
        let refusal = MeetRefusal {
            found,
            unplaced,
            ..MeetRefusal::from(MeetFault::Desync)
        };
        let bracket = geom_core::k_stats::Bracket::open();
        let _ = said(|| Err(refusal));
        let verdicts = bracket.finish().verdicts;
        (verdicts.iter().map(|v| (v.predicate, v.sign))).collect::<Vec<_>>()
    };
    let at = |on_a, on_b| Meeting {
        point: Point3::new(0.0, 0.0, 0.0),
        on_a: Hit::End(on_a),
        on_b: Hit::End(on_b),
        kind: MeetingKind::AtEnd,
    };
    let (start, stop) = (SpanEnd::Start, SpanEnd::Stop);
    let all = [
        record(vec![], false),
        record(vec![], true),
        record(vec![at(start, start)], false),
        record(vec![at(start, stop)], false),
        record(vec![at(start, start)], true),
    ];
    for (i, one) in all.iter().enumerate() {
        assert!(all[..i].iter().all(|other| other != one), "{one:?}");
    }
}

/// **A pair that both ways refuse on no margin is asked for what it found.**
/// Two thin ellipses on one major axis, square to each other: they cross at
/// both tips. One tip is both seams, whose ends meet there. At the other
/// neither way shows its polish to have one solution (`EdgePairPose::Basin`),
/// which leaves no margin. The record says that the question was refused, and
/// then the meeting at the ends. Red where [`said`] says only that it was refused.
#[test]
fn a_pair_refused_on_no_margin_records_the_meeting_at_its_ends() {
    let x = Vec3::unit_x();
    let thin = |n, b| Arc {
        c: Vec3::new(0.0, 0.0, 0.0),
        n,
        u: x,
        a: 10.0,
        b: Some(b),
        span: (-PI, PI),
    };
    let arcs = [thin(Vec3::unit_z(), 0.02), thin(Vec3::unit_y(), 0.01)];
    let pair = Pair { arcs, way: x };
    let left = pair.read::<f64>(0.0, By::Meet);
    assert_eq!(left.answer, None, "{left:?}");
    assert!(left.open.is_empty(), "{left:?}");
    let says = [
        "geom_core::DoorRead::Unanswered:Zero",
        "geom_brep::MeetRead::OnFirst:Negative",
        "geom_brep::MeetRead::OnSecond:Negative",
    ];
    assert_eq!(left.verdicts, says, "{left:?}");
}
