//! **What a walk round the turn leaves on the record**
//! (`crate::half_angle`'s `subdivision`, read through [`super::cross()`] and
//! [`super::carrier_distance::departure`]): nothing where it answers, and on a
//! refusal everything left undecided on the way to the window it refuses.
#![allow(clippy::panic, clippy::unwrap_used)]

use core::cell::Cell;
use core::f64::consts::{FRAC_PI_3, PI, TAU};

use geom::{Curve3, Surface};
use geom_core::k_stats::{Bracket, Recorded};
use geom_core::{Band, Interval, Point3, Rounded, Size, Tol, Vec3};

use super::carrier_distance::{Leaves, departure};
use super::{CrossRefusal, Crossings, cross};
use crate::curve_pair::{Span, SpanEnd};
use crate::half_angle::{
    Fourth, Left, Local, LocalJet, ReadPast, SubdivisionFrame, Terms, certified_subdivision_past,
};
use crate::roots::{RootRefusal, Unsettled};

fn band() -> Band {
    Band::linear(Tol::witness()).unwrap()
}

/// The names of what `log` leaves open.
fn open(log: &Recorded) -> Vec<String> {
    let open = log.escalations.iter();
    open.map(|e| e.predicate().to_string()).collect()
}

/// A flare's arc and the rod it starts on: the arc of a circle of radius 0.5
/// about `(1.5, 0, 0)`, in a plane through the wall's axis `z`, that touches the
/// wall of radius `1 + d` from outside at the parameter `π/3` where `d` is 0,
/// and crosses it twice about there where `d` is positive.
fn flare<T: crate::ScalarLanes>(d: T) -> (Curve3<T>, Surface<T>) {
    let k = T::from_f64;
    let (s, c) = FRAC_PI_3.sin_cos();
    let v = |x: f64, y: f64, z: f64| Vec3::new(k(x), k(y), k(z));
    (
        Curve3::circle(
            Point3::new(k(1.5), k(0.0), k(0.0)),
            v(0.0, 1.0, 0.0),
            Size::fixture(k(0.5)),
            v(-c, 0.0, -s),
        ),
        Surface::Cylinder {
            frame: geom::Frame::new(Point3::origin(), v(0.0, 0.0, 1.0), v(1.0, 0.0, 0.0)),
            radius: geom::Radius::fixture(k(1.0) + d, Tol::witness()),
        },
    )
}

/// What `read` answers of the flare's arc over `span` against its wall, and
/// what it leaves on the record.
fn of_flare<T: crate::ScalarLanes, R>(
    d: T,
    span: (f64, f64),
    read: impl FnOnce(&Span<'_, T>, &Surface<T>) -> R,
) -> (R, Recorded) {
    let (arc, wall) = flare(d);
    let span = Span::new(&arc, (T::from_f64(span.0), T::from_f64(span.1)));
    let log = Bracket::open();
    let got = read(&span, &wall);
    (got, log.finish())
}

type Crossed<T> = Result<Crossings<T>, CrossRefusal<T>>;

/// The walk's own names on `log`, and its window's place's, decided or open, and
/// its turning point's where it is open.
fn walks(log: &Recorded) -> Vec<String> {
    let said = log.verdicts.iter().map(|v| v.predicate.to_string());
    let turns = open(log)
        .into_iter()
        .filter(|name| name.contains("TurnedRead::TurningPoint"));
    said.chain(open(log))
        .filter(|name| name.contains("::Sub") || name.contains("WindowRead::Gap"))
        .chain(turns)
        .collect()
}

/// **An answer leaves nothing of the walk**, in both lanes, though the walk
/// tried cuts in the band's gap about the touch:
///
/// - the span stops short of the touch, and the window about it is off the
///   span: no meeting;
/// - the span ends at the touch, and its departure from that end steps over the
///   window: the arc keeps to one side of the wall in it, the side it leaves to.
///
/// Red where a window off the span is put to rest, and where a window stepped
/// over rests though the arc keeps to one side in it. A decided reading of the
/// walk that stays turns the first half red alone: the departure leaves its side
/// and nothing else that was decided.
#[test]
fn an_answer_beside_a_touch_leaves_nothing_of_the_walk() {
    fn hold<T: crate::ScalarLanes>(lane: &str) {
        let zero = T::from_f64(0.0);
        let (got, log): (Crossed<T>, _) =
            of_flare(zero, (0.0, 0.485), |span, wall| cross(span, wall, band()));
        assert!(got.is_ok_and(|c| c.meetings.is_empty()), "{lane}: a miss");
        assert_eq!(
            walks(&log),
            Vec::<String>::new(),
            "{lane}: short of the touch"
        );

        let (got, log) = of_flare(zero, (0.0, FRAC_PI_3), |span, wall| {
            departure(super::CrossRead::Apart, span, SpanEnd::Stop, wall, band())
        });
        assert!(
            matches!(got, Ok(Leaves::Above)),
            "{lane}: the arc leaves outward"
        );
        assert_eq!(walks(&log), Vec::<String>::new(), "{lane}: from the touch");
    }
    hold::<f64>("f64");
    hold::<Interval>("Interval");
}

/// **A closed edge leaves its vertex both ways, each to its own side.** The arc's
/// whole turn, started at either of its two crossings of a wall of radius 1.1:
/// outside the wall one way and inside it the other. One meeting stands at the
/// vertex, held at one end, and it is the other's too. Red where the departure
/// from the end that does not hold it reads the turn's middle, and where the
/// meeting is ordered by the copy of its root beside the other end.
#[test]
fn a_closed_edge_leaves_its_vertex_to_both_sides() {
    fn hold<T: crate::ScalarLanes>(d: T, what: &str) {
        let half = 0.8f64.acos();
        for (from, sides) in [
            (FRAC_PI_3 - half, (Leaves::Below, Leaves::Above)),
            (FRAC_PI_3 + half, (Leaves::Above, Leaves::Below)),
        ] {
            let read = |end| {
                let span = (from, from + TAU);
                of_flare(d, span, |span, wall| {
                    departure(super::CrossRead::Apart, span, end, wall, band())
                })
            };
            let (start, _) = read(SpanEnd::Start);
            let (stop, _) = read(SpanEnd::Stop);
            let got = (start.unwrap(), stop.unwrap());
            assert_eq!(got, sides, "{what}, from {from}");
        }
    }
    hold(0.1, "f64");
    hold(Interval::from_bounds(0.1, 0.1), "Interval");
}

/// **The ball cull leaves nothing beside a touch that the walk read**, in both
/// lanes and over a box. The circle touches the wall, so the cull's margin is
/// the band's own edge, and the last digits of the wall's radius say which side
/// of it is read. The walk read the touch at zero, so no member was culled:
/// where the span stops short of the touch, and where its departure is read past
/// the window. Red where only a meeting found speaks for the conic.
#[test]
fn the_cull_leaves_nothing_beside_a_touch() {
    fn hold<T: crate::ScalarLanes>(d: T, what: &str) {
        let (got, log): (Crossed<T>, _) =
            of_flare(d, (0.0, 0.485), |span, wall| cross(span, wall, band()));
        assert!(got.is_ok_and(|c| c.meetings.is_empty()), "{what}: a miss");
        assert_eq!(
            open(&log),
            Vec::<String>::new(),
            "{what}: short of the touch"
        );
        let (got, log) = of_flare(d, (0.0, FRAC_PI_3), |span, wall| {
            departure(super::CrossRead::Apart, span, SpanEnd::Stop, wall, band())
        });
        assert!(matches!(got, Ok(Leaves::Above)), "{what}: {got:?}");
        assert_eq!(open(&log), Vec::<String>::new(), "{what}: from the touch");
    }
    for d in [0.0, 4.5e-16, -4.5e-16, -2e-15] {
        hold(d, &format!("f64, {d:e}"));
        hold(Interval::from_bounds(d, d), &format!("a point box, {d:e}"));
    }
    let width = 1e-4 * band().zero();
    hold(
        Interval::from_bounds(-width, width),
        "a box about the touch",
    );
}

/// **It stays where no point was read on the surface**: the wall drawn back
/// three zero bands, so the circle nowhere comes within the zero of it, and a
/// member that far again is culled. Red where the walk speaks for the conic
/// whatever it read.
#[test]
fn the_cull_stays_beside_a_near_miss() {
    let back = -3.0 * band().zero();
    let (_, log): (Crossed<f64>, _) =
        of_flare(back, (0.0, 0.485), |span, wall| cross(span, wall, band()));
    let left = open(&log);
    assert!(
        left.iter()
            .any(|name| name.ends_with("EdgeFacePose::Clearance")),
        "{left:?}"
    );
}

/// **A refusal on the window leaves what the walk went without**, one reading
/// for its one window: the wall drawn back three zero bands, so that the circle
/// turns in the gap. Red where a refusal drops its window's readings, and where
/// each cut tried is its own.
#[test]
fn a_refusal_on_the_window_rests_on_the_walk() {
    fn hold<T: crate::ScalarLanes>(lane: &str) {
        let (got, log): (Crossed<T>, _) = of_flare(
            T::from_f64(-3.0 * band().zero()),
            (0.0, FRAC_PI_3),
            |span, wall| cross(span, wall, band()),
        );
        assert!(
            got.is_err_and(|r| r.windows.len() == 1),
            "{lane}: one window"
        );
        assert_eq!(walks(&log).len(), 1, "{lane}: {:?}", walks(&log));
    }
    hold::<f64>("f64");
    hold::<Interval>("Interval");
}

/// **A departure that refuses rests on the windows as `cross` does**: asked
/// from the arc's far end, which is off the wall, it has no meeting to leave
/// from. Red where reading past the windows drops them whatever comes of it.
#[test]
fn a_departure_that_refuses_rests_on_the_walk() {
    let back = -3.0 * band().zero();
    let (got, log) = of_flare(back, (0.0, FRAC_PI_3), |span, wall| {
        departure(super::CrossRead::Apart, span, SpanEnd::Start, wall, band())
    });
    assert!(got.is_err(), "no meeting at the start: {got:?}");
    assert_eq!(walks(&log).len(), 1, "{:?}", walks(&log));
}

/// **Not a tangency: a box whose members cross the wall is left open, and a
/// split may decide it.** The wall's radius is `1.1 ± 1e-6`, and the arc runs
/// through it. No reading of the box decides the crossing's place to the band,
/// and each member has a root on the span, so a refusal that left nothing would
/// hold the members to no crossing. Red where the window's readings are dropped.
#[test]
fn a_box_of_crossings_is_left_open() {
    let wide = Interval::from_bounds(0.1 - 1e-6, 0.1 + 1e-6);
    let span = (0.0, FRAC_PI_3);
    let (got, log): (Crossed<Interval>, _) =
        of_flare(wide, span, |span, wall| cross(span, wall, band()));
    assert!(got.is_err(), "the box refuses");
    let left = &log.escalations;
    assert!(
        left.iter().any(|e| !e.source.terminal_sliver),
        "a narrower box may decide one: {left:?}"
    );
    for d in [0.1 - 1e-6, 0.1, 0.1 + 1e-6] {
        let (got, _): (Crossed<f64>, _) = of_flare(d, span, |span, wall| cross(span, wall, band()));
        assert_eq!(
            got.unwrap().meetings.len(),
            1,
            "the member at {d} crosses once"
        );
    }
}

/// What a window of [`touching`]'s walk holds: why it was refused, the first
/// reading it went without, and the side that the curve keeps to in it.
type Held = (
    RootRefusal,
    Option<geom_core::Indeterminate>,
    Option<geom_core::Sign>,
);

/// **The walk of `1 − cos k(θ − at)`, which touches zero `k` times a turn**,
/// read past what it refuses at `band`, on the residual that a row states, with
/// `fourth` for the bound on its fourth derivative, `k⁴` or more. The windows, in
/// the walk's order, and the record.
fn touching_at(
    (k, at, fourth): (f64, f64, f64),
    residual: &dyn Fn(f64) -> f64,
    band: Band,
) -> (Result<Vec<Held>, RootRefusal>, Recorded) {
    let jet = |t: f64| {
        let (s, c) = (k * (t - at)).sin_cos();
        [1.0 - c, k * s, k.powi(2) * c, -k.powi(3) * s].map(Rounded::exact)
    };
    let local = Local {
        at: LocalJet::Charged(&jet),
        fourth: Fourth::Everywhere {
            bound: fourth,
            per_metre: None,
        },
        degree: 2,
    };
    let frame = SubdivisionFrame {
        t0: 0.0,
        t1: TAU,
        speed_hi: 1.0,
        f_per_metre: 1.0,
        f_per_metre_hi: 1.0,
        residual_reach: None,
    };
    let log = Bracket::open();
    let got = certified_subdivision_past(
        Terms::Local(local),
        &residual,
        &frame,
        crate::rows::CONIC_QUADRIC_LADDER.verify(),
        None,
        band,
    );
    let log = log.finish();
    let held = |walk: ReadPast<f64>| {
        let held = walk
            .refused
            .into_iter()
            .map(|piece| (piece.why, piece.left()));
        held.map(|(why, left)| (why, left.undecided(), left.keeps_to()))
            .collect()
    };
    (got.map(held), log)
}

/// [`touching_at`] the witness band, the fourth derivative bounded as it is.
fn touching(
    k: f64,
    at: f64,
    residual: &dyn Fn(f64) -> f64,
) -> (Result<Vec<Held>, RootRefusal>, Recorded) {
    touching_at((k, at, k.powi(4)), residual, band())
}

/// **A window keeps to a side only as far as the curve's bend is known in it.**
/// The curve touches from above. Its fourth derivative bounded as it is, the
/// window shows it; bounded so loosely that the bend may turn within the piece,
/// it shows none. Red where the bend at the piece's middle is taken for the
/// least over the piece.
#[test]
fn a_window_shows_no_side_where_the_bend_may_turn() {
    let band = Band::new(1e-9, 1e-8).unwrap();
    let at = 1.3;
    for (fourth, side) in [(1.0, Some(geom_core::Sign::Positive)), (1e9, None)] {
        let (got, _) = touching_at((1.0, at, fourth), &|t| 1.0 - (t - at).cos(), band);
        let held = got.unwrap();
        assert_eq!(held.len(), 1, "{held:?}");
        assert_eq!(held[0].2, side, "bounded by {fourth:e}");
    }
}

/// A length in the band's gap.
fn in_the_gap() -> f64 {
    3.0 * band().zero()
}

/// **A window holds what was left undecided anywhere on the way to it**, and
/// nothing is on the record until a reader refuses. The residual reads zero
/// within 0.009 of the touch and in the gap for the thousandth past it, so in
/// some placings every cut of the last piece reads zero and only a wider piece
/// tried one in the gap. A member may cut there and settle the piece. Red where
/// a window holds its own piece's readings alone.
#[test]
fn a_window_holds_what_the_wider_pieces_went_without() {
    let mut from_a_wider_piece = 0;
    for n in 0..200 {
        let at = 3.0 + f64::from(n) * 0.003;
        let met = Cell::new(false);
        let residual = |t: f64| match geom_core::period::Period::angle().near(t - at, 0.0).abs() {
            off if off < 0.009 => 0.0,
            off if off < 0.01 => {
                met.set(true);
                in_the_gap()
            }
            off => 1.0 - off.cos(),
        };
        let (got, log) = touching(1.0, at, &residual);
        let [(why, open, _)] = got.unwrap()[..] else {
            panic!("one window at {at}")
        };
        assert_eq!(open.is_some(), met.get(), "at {at}: {why:?}");
        assert!(
            log.escalations.is_empty() && log.verdicts.is_empty(),
            "{log:?}"
        );
        let zero = matches!(why, RootRefusal::Unsettled(Unsettled::Tangency));
        from_a_wider_piece += usize::from(zero && open.is_some());
    }
    assert!(from_a_wider_piece > 0, "no placing asks the question");
}

/// **A window holds nothing of another's, nor of its own side.** Two touches half
/// a turn apart, the residual in the gap about the first and zero about the
/// second: no box splits the second's reading. Read at the witness ε, and at the
/// least one, where the side that the second keeps to is left undecided. Red
/// where each window holds all that the walk left undecided, and where it holds
/// what the reading of its side did.
#[test]
fn a_window_holds_nothing_of_another() {
    let least = Band::new(1.37e-12, 1.37e-11).unwrap();
    for band in [band(), least] {
        let at = 1.3;
        let residual = |t: f64| {
            let off = |a: f64| geom_core::period::Period::angle().near(t - a, 0.0).abs();
            match (off(at) < 0.01, off(at + PI) < 0.01) {
                (true, _) => 3.0 * band.zero(),
                (_, true) => 0.0,
                _ => 1.0 - (2.0 * (t - at)).cos(),
            }
        };
        let (got, _) = touching_at((2.0, at, 16.0), &residual, band);
        let held = got.unwrap();
        assert_eq!(held.len(), 2, "{held:?}");
        for (why, open, _) in held {
            let gap = matches!(why, RootRefusal::Touch(_));
            assert_eq!(open.is_some(), gap, "{why:?}");
        }
    }
}

/// **A refusal of the whole turn rests on the walk**: every cut reads in the
/// gap, and one escalation says so. Red where it leaves nothing.
#[test]
fn a_refusal_of_the_turn_leaves_the_walk_open() {
    let (got, log) = touching(1.0, 1.3, &|_| in_the_gap());
    assert!(matches!(got, Err(RootRefusal::Touch(_))), "{got:?}");
    assert_eq!(open(&log).len(), 1, "{log:?}");
}

/// **What a crossing's bracket left undecided stays only where the reader's
/// outcome is not of the whole window, and a near miss's stays whatever the
/// outcome is**: the window about a turn in the gap, whose ends are read on one
/// side, rests on its walk as `cross` does, at a point box too. A member's
/// crossing is placed, and so is a touch, and they leave nothing. Red where every
/// window is taken for a bracket.
#[test]
fn only_a_brackets_readings_go_with_the_outcome() {
    fn read<T: crate::ScalarLanes>(d: T, of_whole_windows: bool) -> (bool, usize) {
        let (answered, log) = of_flare(d, (0.0, FRAC_PI_3), |span, wall| {
            let of_windows = |_: &bool| of_whole_windows;
            super::cross_read_of_windows(span, wall, band(), |got| got.is_ok(), of_windows)
        });
        (answered, open(&log).len())
    }
    let about = |d: f64, by: f64| Interval::from_bounds(d - by, d + by);
    for (of_whole, crossing) in [(true, 0), (false, 1)] {
        let at = format!("of the whole window: {of_whole}");
        assert_eq!(read(about(0.1, 1e-6), of_whole), (false, crossing), "{at}");
        assert_eq!(read(0.1, of_whole), (true, 0), "a crossing placed, {at}");
        assert_eq!(read(about(0.0, 0.0), of_whole), (true, 0), "a touch, {at}");
        assert_eq!(read(0.0, of_whole), (true, 0), "a member's touch, {at}");
        let near = -3.0 * band().zero();
        // The ball cull's beside the window's.
        assert_eq!(read(about(near, 0.0), of_whole), (false, 2), "near, {at}");
        assert_eq!(read(near, of_whole), (false, 2), "a member near, {at}");
    }
}

/// **A window of a bracket and anything else is no bracket**: joined to a window
/// that is none, either way round, or with a meeting taken in. Only a window of
/// brackets and nothing else holds a root at every member. Red where one bracket
/// in a window speaks for all of it.
#[test]
fn a_window_of_more_than_brackets_is_none() {
    let other = || Left::on_the_record();
    let bracket = || other().of_brackets();
    assert!(bracket().bracketed().is_ok(), "a bracket");
    assert!(bracket().then(bracket()).bracketed().is_ok(), "two");
    assert!(bracket().then(other()).bracketed().is_err(), "then another");
    assert!(
        other().then(bracket()).bracketed().is_err(),
        "after another"
    );
    assert!(
        bracket().crossed().bracketed().is_err(),
        "a meeting taken in"
    );
}

/// **A departure is one answer on the record, whatever it stops short of.** An
/// ellipse leaves a point of the wall inward, and crosses the wall again farther
/// on, at a place that moves with its second semi-axis, `1` or a box about it. A
/// member places that crossing and a box holds it in a window. Red where what was
/// read of the crossing stays.
#[test]
fn a_departure_does_not_say_how_a_far_crossing_was_read() {
    fn read<T: crate::ScalarLanes>(semi: T) -> (Leaves, usize, Recorded) {
        let k = T::from_f64;
        let v = |x: f64, y: f64, z: f64| Vec3::new(k(x), k(y), k(z));
        let edge = Curve3::ellipse(
            Point3::new(k(2.6), k(0.8), k(0.0)),
            v(0.0, 0.8, 0.6),
            Size::fixture(k(2.0)),
            Size::fixture(semi),
            v(-1.0, 0.0, 0.0),
        )
        .unwrap();
        let wall = Surface::Cylinder {
            frame: geom::Frame::new(Point3::origin(), v(0.0, 0.0, 1.0), v(1.0, 0.0, 0.0)),
            radius: geom::Radius::fixture(k(1.0), Tol::witness()),
        };
        let span = Span::new(&edge, (k(0.0), k(1.2)));
        let windows = cross(&span, &wall, band()).map_or_else(|r| r.windows.len(), |_| 0);
        let log = Bracket::open();
        let got = departure(
            super::CrossRead::Apart,
            &span,
            SpanEnd::Start,
            &wall,
            band(),
        );
        (got.unwrap(), windows, log.finish())
    }
    let half = 1e3 * band().zero();
    let (side, windows, said) = read(Interval::from_bounds(1.0 - half, 1.0 + half));
    assert_eq!((side, windows), (Leaves::Below, 1), "the box's crossing");
    assert!(open(&said).is_empty(), "{:?}", open(&said));
    assert_eq!(said.verdicts.len(), 1, "{:?}", said.verdicts);
    for semi in [1.0 - half, 1.0, 1.0 + half] {
        let (member, windows, log) = read(semi);
        assert_eq!((member, windows), (side, 0), "semi-axis {semi}");
        assert_eq!(log.verdicts, said.verdicts, "semi-axis {semi}");
        assert!(open(&log).is_empty(), "semi-axis {semi}");
    }
}
