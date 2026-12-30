//! **A moving spline wall against its members** ([`super::carrier_walk`],
//! [`super::none_within`]): walls that move with a box, whole or at one
//! corner, trimmed to a rectangle, asked of points about the wall, about
//! its trim's edge and off it. Half the boxes end where the `f64` answer
//! turns, found by halving.
#![allow(clippy::unwrap_used, clippy::expect_used, clippy::panic)]

use super::{Caps, Reading, SplineRegionRead, none_within};
use crate::spline_trim::{Patch, Piece, Rect, Trim, bezier_cells};
use geom::NurbsSurface;
use geom_core::k_stats::{Bracket, Recorded};
use geom_core::spline::KnotVector;
use geom_core::test_support::members::{Draw, Tally, band, trial};
use geom_core::{Decide, Interval, Point3, Predicate, Sign, Tol};

/// The trim's rectangle, `u` then `v`.
const TRIM: [(f64, f64); 2] = [(0.2, 0.8), (0.3, 0.7)];

/// Each wall, and whether it moves whole or at one corner. The straight one
/// has no corner of its own height.
const MOVES: [(usize, bool); 9] = [
    (0, true),
    (1, true),
    (1, false),
    (2, true),
    (2, false),
    (3, true),
    (3, false),
    (4, true),
    (4, false),
];

fn knots(degree: usize, inner: &[f64]) -> KnotVector {
    let end = |x: f64| core::iter::repeat_n(x, degree + 1);
    let all = end(0.0).chain(inner.iter().copied()).chain(end(1.0));
    KnotVector::clamped(all.collect(), degree).unwrap()
}

/// The lowest height of any [`wall`].
const LEVEL: f64 = 10.0;

/// A wall over the unit square of `x` and `y`: level, twisted, curved and
/// rational, creased, or folded back over itself five tolerances up, so that a
/// point beside it is near two sheets, of which the trim may hold one. Its
/// heights alone reach [`LEVEL`], which is how [`moved`] tells them from the rest
/// of its numbers.
fn wall(which: usize) -> NurbsSurface<f64> {
    let bent = vec![[10.0, 10.1], [10.3, 10.2], [10.1, 10.6]];
    let (ku, heights, weights) = match which {
        0 => (knots(1, &[]), vec![[LEVEL; 2]; 2], vec![1.0; 4]),
        1 => (
            knots(1, &[]),
            vec![[10.0, 10.0], [10.0, 10.6]],
            vec![1.0; 4],
        ),
        2 => (knots(2, &[]), bent, vec![1.0, 1.25, 0.7, 1.1, 1.0, 0.9]),
        3 => (knots(1, &[0.4]), bent, vec![1.0; 6]),
        _ => {
            let gap = 5.0 * Tol::witness().eps();
            let folded = vec![[LEVEL; 2], [LEVEL + 0.5 * gap; 2], [LEVEL + gap; 2]];
            (knots(1, &[0.4]), folded, vec![1.0; 6])
        }
    };
    let last = (heights.len() - 1) as f64;
    let control = heights
        .iter()
        .enumerate()
        .flat_map(|(i, z)| {
            // The folded wall comes back to where it began.
            let x = if which == 4 {
                f64::from(i == 1)
            } else {
                i as f64 / last
            };
            [Point3::new(x, 0.0, z[0]), Point3::new(x, 1.0, z[1])]
        })
        .collect();
    NurbsSurface::new(ku, knots(1, &[]), control, weights).unwrap()
}

/// [`wall`] raised by `p`, whole or at its one highest corner.
fn moved<S: Decide<Value = S>>((which, whole): (usize, bool), p: S) -> NurbsSurface<S> {
    let still = wall(which);
    let highest = still.control().iter().map(|c| c.z).fold(LEVEL, f64::max);
    let from = if whole { LEVEL } else { highest };
    still.fixture_at(|x: f64| {
        if x >= from {
            S::from_f64(x) + p
        } else {
            S::from_f64(x)
        }
    })
}

fn trim<S: Decide<Value = S>>() -> Trim<S> {
    trimmed(TRIM)
}

/// The rectangle's trim, `u` then `v`.
fn trimmed<S: Decide<Value = S>>([(u0, u1), (v0, v1)]: [(f64, f64); 2]) -> Trim<S> {
    let at = [(u0, v0), (u1, v0), (u1, v1), (u0, v1)]
        .map(|(u, v)| [S::from_f64(u), S::from_f64(v), S::from_f64(1.0)]);
    let run = (0..4)
        .map(|i| Piece::segment(at[i], at[(i + 1) % 4]))
        .collect();
    let unit = Rect {
        u: (0.0, 1.0),
        v: (0.0, 1.0),
    };
    let zero = S::from_f64(0.0);
    Trim::from_pieces(run, unit, [zero; 2], [None, None], Caps::READ.pieces).unwrap()
}

fn at<S: Decide>(q: [f64; 3]) -> Point3<S> {
    Point3::new(S::from_f64(q[0]), S::from_f64(q[1]), S::from_f64(q[2]))
}

/// What the walk reads of `q`, and nothing where it is unsettled.
fn placed<S: Decide<Value = S>>(moves: (usize, bool), p: S, q: [f64; 3]) -> Option<&'static str> {
    said(&reading(moves, p, q))
}

/// The walk's reading of `q`, as [`super::read`] asks it.
fn reading<S: Decide<Value = S>>(moves: (usize, bool), p: S, q: [f64; 3]) -> Reading {
    walked_in(&moved(moves, p), &trim(), at(q))
}

/// The reading of `q` on `chart` within `trim`.
fn walked_in<S: Decide<Value = S>>(
    chart: &NurbsSurface<S>,
    trim: &Trim<S>,
    q: Point3<S>,
) -> Reading {
    let band = band(Tol::witness());
    let cells = bezier_cells(chart).unwrap();
    let place = |r| trim.place(&cells, r, band);
    let tried = super::Tried::default();
    super::asked(|| super::carrier_walk(chart, &cells, q, band, Caps::READ, tried, place))
}

fn said(reading: &Reading) -> Option<&'static str> {
    match reading {
        Reading::In(_) => Some("in"),
        Reading::Out => Some("out"),
        Reading::OffCarrier => Some("off"),
        Reading::Unsettled(_) => None,
    }
}

/// `read`'s reading, and what it left on the record.
fn logged(read: impl FnOnce() -> Reading) -> (Reading, Recorded) {
    let bracket = Bracket::open();
    let read = read();
    (read, bracket.finish())
}

/// The verdicts of `log`, by name and sign.
fn verdicts(log: &Recorded) -> Vec<(Predicate, Sign)> {
    log.verdicts.iter().map(|v| (v.predicate, v.sign)).collect()
}

/// Whether the face is shown clear of the ball, and nothing where it is not.
fn clear<S: Decide<Value = S>>(moves: (usize, bool), p: S, q: [f64; 3], r: S) -> Option<()> {
    let cells: Vec<Patch<S>> = bezier_cells(&moved(moves, p)).unwrap();
    none_within(&cells, &trim(), (at(q), r), band(Tol::witness())).then_some(())
}

/// A chart point well inside the trim, about its edge, or well out of it.
fn spot(draw: &mut Draw, tol: Tol) -> (f64, f64) {
    let share = |draw: &mut Draw| f64::from((draw.word() % 1000) as u32) / 1000.0;
    let u = match draw.pick(&[0, 1, 1, 2]) {
        0 => 0.23 + 0.5 * share(draw),
        1 => TRIM[0].1 + draw.near(tol),
        _ => 0.9,
    };
    (u, 0.35 + 0.3 * share(draw))
}

/// Half a box's width, and whether the box ends at a turn: every other one
/// ends just before or just past the first turn of `member` between it and four
/// times that, on either side, where it has one.
fn reach<O: PartialEq>(
    n: usize,
    draw: &mut Draw,
    tol: Tol,
    member: impl Fn(f64) -> Option<O>,
) -> (f64, bool) {
    if n % 2 == 1 {
        return (draw.half(tol).min(1e-3), false);
    }
    let half = draw.pick(&[0.6, 3.0, 12.0, 40.0]) * tol.eps();
    let first = member(0.0);
    let far = [4.0 * half, -4.0 * half];
    let Some(mut past) = far.into_iter().find(|&p| member(p) != first) else {
        return (half, false);
    };
    let mut held = 0.0;
    while (past - held).abs() > 1e-6 * tol.eps() {
        let mid = 0.5 * (held + past);
        if member(mid) == first {
            held = mid;
        } else {
            past = mid;
        }
    }
    (draw.pick(&[held, past]).abs(), true)
}

/// **A box that places a point off a moving wall, on it or beside its trim
/// has every member place it so** ([`super::carrier_walk`]), a member that
/// is unsettled counted against it.
#[test]
fn a_moving_wall_places_a_point_as_every_member_does() {
    let tol = Tol::witness();
    let mut draw = Draw(0x10f7_0001);
    let (mut tally, mut turned) = (Tally::default(), 0);
    for moves in MOVES {
        for n in 0..test_utils::fuzz::scaled(12) {
            let (u, v) = spot(&mut draw, tol);
            let s = wall(moves.0).eval(u, v);
            let q = [s.x, s.y, s.z + draw.near(tol)];
            let member = |p: f64| placed(moves, p, q);
            let (half, turns) = reach(n, &mut draw, tol, member);
            turned += usize::from(turns);
            let over = |p: Interval| placed(moves, p, q);
            trial(&mut tally, (half, tol), over, member, || {
                format!("{moves:?} at {q:?} ±{half:e}")
            });
        }
    }
    tally.answers_alike("a moving wall", 20);
    assert!(turned >= 10, "{turned} boxes end at a turn");
}

/// The foot of a reading in the trim.
fn foot(reading: &Reading) -> Option<(f64, f64)> {
    match reading {
        Reading::In(foot) => Some(foot.uv),
        _ => None,
    }
}

/// A point about the band's zero from the middle of a wall's cell in the trim,
/// and a box over which the wall moves by a part of that: where the middle is a
/// foot at some members alone.
fn beside_a_middle(draw: &mut Draw, which: usize) -> ([f64; 3], f64) {
    let eps = Tol::witness().eps();
    let share = |draw: &mut Draw| f64::from((draw.word() % 1000) as u32) / 1000.0;
    let mut cells = bezier_cells(&wall(which)).unwrap();
    let cell = cells.pop().expect("a wall has a cell");
    let (u, v) = cell.rect.centre();
    let s = wall(which).eval(u, v);
    let aside = (0.7 + 0.35 * share(draw)) * eps;
    let up = (0.2 + 0.4 * share(draw)) * eps;
    let half = draw.pick(&[0.02, 0.1, 0.3]) * eps;
    ([s.x, s.y + aside, s.z + up], half)
}

/// **A reading leaves its answer, and only what the answer rests on.** Boxes of
/// a moving wall against their members: where the box leaves nothing open, each
/// member leaves its very record, however many cells more or fewer it walked, and
/// hands on the very foot. Off the wall, and on it outside the trim, a box
/// always leaves nothing.
///
/// Red where a cell's floor, its place or its middle stays open beside those
/// two, where every middle stays beside a foot, and where one that a member may
/// decide goes.
#[test]
fn a_moving_walls_reading_leaves_what_its_answer_rests_on() {
    let tol = Tol::witness();
    let mut draw = Draw(0x10f7_0005);
    let mut clean = [("off", 0), ("out", 0), ("in", 0)];
    let (mut parted, mut open) = (0, 0);
    for moves in MOVES {
        for n in 0..test_utils::fuzz::scaled(8) {
            let (q, half) = if n % 3 == 0 {
                beside_a_middle(&mut draw, moves.0)
            } else {
                let (u, v) = spot(&mut draw, tol);
                let s = wall(moves.0).eval(u, v);
                let q = [s.x, s.y, s.z + draw.near(tol)];
                let (half, _) = reach(n, &mut draw, tol, |p: f64| placed(moves, p, q));
                (q, half * draw.pick(&[1.0, 0.1, 1e-3]))
            };
            let over = Interval::from_bounds(-half, half);
            let (boxed, log) = logged(|| reading(moves, over, q));
            let Some(answer) = said(&boxed) else { continue };
            let left = log.left_open().any();
            assert!(!left || answer == "in", "{answer}: {:?}", log.escalations);
            for k in -2..=2 {
                let p = half * f64::from(k) / 2.0;
                let what = format!("{moves:?} at {q:?} ±{half:e}, the member {p:e}");
                let (member, own) = logged(|| reading(moves, p, q));
                assert_eq!(said(&member), Some(answer), "{what}");
                assert_eq!(verdicts(&own), verdicts(&log), "{what}");
                assert!(!own.left_open().any(), "{what}: {:?}", own.escalations);
                let same = foot(&member) == foot(&boxed);
                assert!(same || left, "{what}: another foot, and nothing open");
                parted += usize::from(!same);
            }
            open += usize::from(left);
            for (_, count) in clean.iter_mut().filter(|(of, _)| *of == answer && !left) {
                *count += 1;
            }
        }
    }
    println!("nothing open {clean:?}, open {open}, members on another foot {parted}");
    assert!(clean.iter().all(|&(_, n)| n >= 3), "{clean:?}");
    assert!(parted >= 1, "no box holds two feet");
}

/// **A middle that a member may decide stays beside the foot handed on past it,
/// and parts of the box answer on a foot each.** The point stands just beside
/// the first middle of a cell, on a wall that moves toward it: near enough at
/// one end of the box to be a foot, and too far at the other, where the walk goes
/// on to a nearer one. A level wall, and one folded back, whose other sheet
/// passes in band of the point.
#[test]
fn a_middle_that_straddles_stays_and_the_boxs_parts_answer() {
    let eps = Tol::witness().eps();
    for (which, middle) in [(0, (0.5, 0.5)), (4, (0.7, 0.5))] {
        let s = wall(which).eval(middle.0, middle.1);
        // `0.95² + h² = 1` where `h` is 0.3122: the middle is a foot under it.
        let q = [s.x, s.y + 0.95 * eps, s.z + 0.3122 * eps];
        let over = |lo: f64, hi: f64| {
            let p = Interval::from_bounds(lo * eps, hi * eps);
            logged(|| reading((which, true), p, q))
        };
        let (whole, log) = over(-0.15, 0.15);
        assert_eq!(said(&whole), Some("in"), "wall {which}");
        assert!(log.left_open().any(), "wall {which}: a member stops sooner");
        let parts = [(-0.15, -0.12), (0.12, 0.15)].map(|(lo, hi)| {
            let (part, log) = over(lo, hi);
            assert!(
                !log.left_open().any(),
                "wall {which}: {:?}",
                log.escalations
            );
            let member = logged(|| reading((which, true), 0.5 * (lo + hi) * eps, q)).0;
            assert_eq!(foot(&member), foot(&part), "wall {which}");
            foot(&part).expect("a foot")
        });
        assert_eq!(parts[1], middle, "wall {which}: nearer, the middle is it");
        assert_ne!(parts[0], middle, "wall {which}: farther, a later one is");
    }
}

/// **A box that is unsettled leaves one escalation, and a narrower box may
/// settle it**: a wall that moves by more than the band, under a point just off
/// its lowest place, is unsettled over the whole and answered over parts of it.
/// Red where a reading that was passed over stays off the record of a refusal.
#[test]
fn an_unsettled_box_is_split_by_the_name_it_leaves() {
    let eps = Tol::witness().eps();
    for moves in [(0, true), (1, true), (4, true)] {
        let s = wall(moves.0).eval(0.55, 0.51);
        let q = [s.x, s.y, s.z + 30.0 * eps];
        let over = |lo: f64, hi: f64| {
            logged(|| reading(moves, Interval::from_bounds(lo * eps, hi * eps), q))
        };
        let (whole, log) = over(-30.0, 30.0);
        assert!(matches!(whole, Reading::Unsettled(Some(_))), "{whole:?}");
        let named: Vec<_> = log.escalations.iter().map(|e| e.source).collect();
        assert_eq!(named.len(), 1, "{moves:?}: {named:?}");
        assert_eq!(named[0].predicate, SplineRegionRead::Face.erased());
        assert!(
            !named[0].terminal_sliver,
            "{moves:?}: a smaller box decides"
        );
        let Reading::Unsettled(Some(told)) = whole else {
            unreachable!("asserted above")
        };
        assert!(!told.terminal_sliver, "{moves:?}: told as it is recorded");
        assert!(log.verdicts.is_empty(), "{:?}", verdicts(&log));
        let (below, _) = over(-30.0, 0.0);
        assert_eq!(said(&below), Some("off"), "{moves:?}");
    }
}

/// **A cell that the box stops at and a member may quarter once more stays
/// beside the foot handed on.** A wall creased at its middle, some 240 ε to the
/// crease and three times that past it, moves by a hair along itself: a cell of
/// the box is at the band's floor, where a member's is just over it and holds a
/// foot of its own.
///
/// Red where the box says nothing of the cell that it stops at.
#[test]
fn a_cell_that_the_box_stops_at_stays_beside_a_foot() {
    let eps = Tol::witness().eps();
    let (first, wide) = (240.64, 88.576);
    // The numbers of the control net by their place in it, from a thousand on.
    let net = [
        [0.0, 0.0, 0.0],
        [0.0, wide, 0.0],
        [first, 0.0, 0.0],
        [first, wide, 0.0],
        [first, 0.0, -3.0 * first],
        [first, wide, -3.0 * first],
    ];
    let named = (0..6).map(|i| {
        let from = 1000.0 + 3.0 * f64::from(i);
        Point3::new(from, from + 1.0, from + 2.0)
    });
    let named = named.collect();
    let named = NurbsSurface::new(knots(1, &[0.5]), knots(1, &[]), named, vec![1.0; 6]).unwrap();
    fn read<S: Decide<Value = S>>(
        (named, net): (&NurbsSurface<f64>, &[[f64; 3]; 6]),
        q: [f64; 3],
        p: S,
    ) -> Reading {
        let eps = Tol::witness().eps();
        let chart = named.fixture_at(|x: f64| {
            if x < 1000.0 {
                return S::from_f64(x);
            }
            let i = x as usize - 1000;
            let still = S::from_f64(net[i / 3][i % 3] * eps);
            if i % 3 == 1 { still + p } else { still }
        });
        walked_in(&chart, &trimmed([(0.1, 0.9); 2]), at(q))
    }
    let mut parted = 0;
    for i in 0..10 {
        let aside = 0.78 + 0.0031 * f64::from(i);
        let q = [(first + aside) * eps, 256.5 * 0.173 * eps, 0.0];
        let half = 0.002 * eps;
        let (boxed, log) = logged(|| read((&named, &net), q, Interval::from_bounds(-half, half)));
        assert_eq!(said(&boxed), Some("in"), "{aside}");
        let members = [-half, 0.0, half].map(|p| foot(&read((&named, &net), q, p)));
        if members.iter().any(|&one| one != foot(&boxed)) {
            parted += 1;
            assert!(log.left_open().any(), "{aside}: {boxed:?} over {members:?}");
        }
    }
    println!("{parted} boxes on another foot than a member's");
    assert!(parted >= 1, "no box parts from a member");
}

/// **A foot whose place in the trim is not read stays beside one that is handed
/// on past it.** The point is within the band of the first middle of a level
/// wall, which stands in band of the trim's edge, and of a later one that stands
/// clear of it.
///
/// Red where the box says nothing of the first.
#[test]
fn a_foot_whose_place_is_not_read_stays_beside_a_later_one() {
    let eps = Tol::witness().eps();
    fn read<S: Decide<Value = S>>(edge: f64, q: [f64; 3], p: S) -> Reading {
        let trim = trimmed([(edge, 0.9), (0.3, 0.7)]);
        walked_in(&moved((0, true), p), &trim, at(q))
    }
    let (edge, q) = (0.5 - 9.6 * eps, [0.5 + 0.9 * eps, 0.5, LEVEL]);
    let half = 1e-3 * eps;
    let (boxed, log) = logged(|| read(edge, q, Interval::from_bounds(-half, half)));
    let later = foot(&boxed).expect("a later foot is in the trim");
    assert!(later.0 > 0.5, "the first middle is not it: {later:?}");
    assert!(log.left_open().any(), "{boxed:?}");
    let (own, log) = logged(|| read(edge, q, 0.0_f64));
    assert_eq!(foot(&own), Some(later));
    assert!(!log.left_open().any(), "no other member: {log:?}");
}

/// **A ball shown clear of a moving wall is clear of every member's**
/// ([`super::none_within`]): each member shows it too, and no point of a
/// grid on the trimmed face, nor the one the ball was posed at, lies in
/// it. So a cell the walk stops on is never read as holding nothing.
#[test]
fn a_ball_clear_of_a_moving_wall_is_clear_of_every_member() {
    let tol = Tol::witness();
    let mut draw = Draw(0x10f7_0002);
    let (mut tally, mut wide, mut grown, mut turned) = (Tally::default(), 0, 0, 0);
    for moves in MOVES {
        for n in 0..test_utils::fuzz::scaled(40) {
            let (u, v) = spot(&mut draw, tol);
            let s = wall(moves.0).eval(u, v);
            // The wall about the ball's own edge; the ball may grow with the
            // box.
            let r = draw.pick(&[0.0, 0.0, 3.0 * tol.eps(), 1e-3, 0.05]);
            let grows = draw.pick(&[0.0, 0.0, 1.0]);
            let off = draw.pick(&[-1.0, 1.0]) * r + draw.near(tol);
            let q = [s.x, s.y, s.z + off];
            let member = |p: f64| clear(moves, p, q, r + grows * p.abs());
            let (half, turns) = reach(n, &mut draw, tol, member);
            turned += usize::from(turns);
            let over = |p: Interval| {
                let ball = Interval::from_bounds(r, r + grows * half);
                let got = clear(moves, p, q, ball);
                wide += usize::from(got.is_some() && half > tol.eps());
                grown += usize::from(got.is_some() && grows > 0.0);
                got
            };
            let what = || format!("{moves:?} at {q:?} within {r:e} (grows {grows}) ±{half:e}");
            let before = tally.answered;
            trial(&mut tally, (half, tol), over, member, what);
            if tally.answered == before {
                continue;
            }
            for p in [-half, 0.0, half] {
                let near = nearest(&moved(moves, p), (u, v), q);
                assert!(
                    near > r + grows * p.abs(),
                    "{} holds {near:e} at {p:e}",
                    what()
                );
            }
        }
    }
    tally.answers_alike("a ball beside a moving wall", 60);
    assert!(turned >= 10, "{turned} boxes end at a turn");
    assert!(wide >= 20, "{wide} boxes wider than the tolerance");
    // Those that the first cells show clear are 17, whatever the radius's reading.
    assert!(grown >= 30, "{grown} balls that grow with the box");
}

/// **A ball that a member's walk stops short of showing clear is not shown
/// clear over its box** ([`super::none_within`]): balls a little farther from a
/// point of the wall than their radius, that radius drawn where the walk stops
/// at a cell some levels down, `2·size − Kε`, within the box of it. A member
/// whose cell is the smaller, or whose ball is the larger, stops there, where
/// the box's own cell is wide enough to quarter on.
///
/// Red where the walk stops on the largest size a member's cell can have, or on
/// the ball's smallest radius.
#[test]
fn a_ball_whose_walk_stops_within_the_box_holds_its_members() {
    let tol = Tol::witness();
    let past = band(tol).escalate();
    let mut draw = Draw(0x10f7_0003);
    let share = |draw: &mut Draw| f64::from((draw.word() % 100_003) as u32) / 100_003.0;
    let (mut tally, mut stops) = (Tally::default(), 0);
    for moves in MOVES {
        for n in 0..test_utils::fuzz::scaled(200) {
            let mut cells = bezier_cells(&moved(moves, 0.0_f64)).unwrap();
            let mut cell = cells.swap_remove((draw.word() % cells.len() as u64) as usize);
            for _ in 0..draw.pick(&[1, 2, 3, 4, 5]) {
                let ((a, b), (c, d)) = cell.quartered();
                let four = [a, b, c, d];
                cell = four.into_iter().nth((draw.word() % 4) as usize).unwrap();
            }
            let half = draw.pick(&[0.6, 10.0, 1e3, 1e4]) * tol.eps();
            let grows = f64::from(u8::from(n % 2 == 1));
            let by = (2.0 * share(&mut draw) - 1.0) * half;
            let r = 2.0 * cell.extent() - past + by;
            let (u, v) = cell.rect.centre();
            let s = wall(moves.0).eval(u, v);
            let way = [(); 3].map(|()| 2.0 * share(&mut draw) - 1.0);
            let long = way.iter().map(|x| x * x).sum::<f64>().sqrt();
            let far = r * (1.0 + 0.5 * share(&mut draw)) / long;
            let q = [s.x + way[0] * far, s.y + way[1] * far, s.z + way[2] * far];
            let member = |p: f64| clear(moves, p, q, r + grows * p);
            stops += usize::from(member(-half) != member(half));
            trial(
                &mut tally,
                (half, tol),
                |p| {
                    clear(
                        moves,
                        p,
                        q,
                        <Interval as geom_core::Real>::from_f64(r)
                            + <Interval as geom_core::Real>::from_f64(grows) * p,
                    )
                },
                member,
                || format!("{moves:?} at {q:?} within {r:e} (grows {grows}) ±{half:e}"),
            );
        }
    }
    tally.answers_alike("a ball at a cell's stop", 100);
    assert!(stops >= 10, "{stops} boxes whose ends part");
}

/// The least distance from `q` to a grid on the trimmed `chart` and to its
/// point at `uv`, brought into the trim.
fn nearest(chart: &NurbsSurface<f64>, uv: (f64, f64), q: [f64; 3]) -> f64 {
    let [(u0, u1), (v0, v1)] = TRIM;
    let share = |i: u32| f64::from(i) / 30.0;
    (0..=30)
        .flat_map(|i| (0..=30).map(move |j| (i, j)))
        .map(|(i, j)| (u0 + (u1 - u0) * share(i), v0 + (v1 - v0) * share(j)))
        .chain([(uv.0.clamp(u0, u1), uv.1.clamp(v0, v1))])
        .map(|(u, v)| (chart.eval(u, v) - at(q)).norm())
        .fold(f64::INFINITY, f64::min)
}

/// **A wall is read at `Interval`**: level, twisted and rational, still at
/// no width and moving by less than the tolerance, a point on it well
/// inside the trim is in, one on it past the trim is out, and one a
/// hundred tolerances over it is off it. One that moves by far more is
/// unsettled on it and off it at a height past its reach.
#[test]
fn a_wall_is_read_over_a_box() {
    let eps = Tol::witness().eps();
    let read = |moves: (usize, bool), half: f64, u: f64, off: f64| {
        let s = wall(moves.0).eval(u, 0.51);
        let p = Interval::from_bounds(-half, half);
        placed(moves, p, [s.x, s.y, s.z + off])
    };
    for which in [0, 1] {
        for half in [0.0, 0.1 * eps] {
            let what = format!("wall {which} ±{half:e}");
            assert_eq!(read((which, true), half, 0.43, 0.0), Some("in"), "{what}");
            assert_eq!(read((which, true), half, 0.9, 0.0), Some("out"), "{what}");
        }
    }
    for moves in MOVES {
        for half in [0.0, 0.1 * eps, 3.0 * eps] {
            let off = read(moves, half, 0.43, 100.0 * eps);
            assert_eq!(off, Some("off"), "{moves:?} ±{half:e}");
        }
        // The folded wall's far sheet moves alone, and the near one holds the point.
        let near = (moves == (4, false)).then_some("in");
        assert_eq!(read(moves, 1e-4, 0.43, 0.0), near, "{moves:?}");
        assert_eq!(read(moves, 1e-4, 0.43, 0.01), Some("off"), "{moves:?}");
    }
}

/// **At a point scalar a cell's size is its value's, to the bit**
/// ([`Patch::extent`]): the diagonal of its control points' box, at `f64` and at
/// a dual's value view, for cells quartered down six levels.
#[test]
fn a_cells_size_at_a_point_scalar_is_its_values() {
    use geom_core::Dual64;
    fn diagonal(cell: &Patch<f64>) -> f64 {
        let (mut lo, mut hi) = ([f64::INFINITY; 3], [f64::NEG_INFINITY; 3]);
        for h in &cell.net {
            for k in 0..3 {
                lo[k] = lo[k].min(h[k] / h[3]);
                hi[k] = hi[k].max(h[k] / h[3]);
            }
        }
        (0..3).map(|k| (hi[k] - lo[k]).powi(2)).sum::<f64>().sqrt()
    }
    for which in 0..4 {
        let chart = wall(which);
        let dual = chart.fixture_at(Dual64::variable);
        let mut plain = bezier_cells(&chart).unwrap();
        let mut viewed = bezier_cells(&dual.value_view()).unwrap();
        for depth in 0..6 {
            for (a, b) in plain.iter().zip(&viewed) {
                let (a, b, own) = (a.extent(), b.extent(), diagonal(a));
                for size in [a, b] {
                    assert_eq!(size.to_bits(), own.to_bits(), "wall {which} depth {depth}");
                }
            }
            plain = plain.iter().map(|c| c.quartered().1.0).collect();
            viewed = viewed.iter().map(|c| c.quartered().1.0).collect();
        }
    }
}

/// **Over a box a cell's size is no greater than any member's**
/// ([`Patch::extent`]), rounding and all: for cells quartered down eight levels, of walls that
/// move by up to a tenth.
#[test]
fn a_cells_size_over_a_box_is_under_its_members() {
    let mut draw = Draw(0x10f7_0004);
    for moves in MOVES {
        for half in [1e-9, 1e-6, 1e-3, 0.1] {
            let first = |cells: Option<Vec<Patch<f64>>>| cells.unwrap().swap_remove(0);
            let over = moved(moves, Interval::from_bounds(-half, half));
            let mut wide = bezier_cells(&over).unwrap().swap_remove(0);
            let at = [-half, -0.37 * half, 0.0, half];
            let mut ones = at.map(|p| first(bezier_cells(&moved(moves, p))));
            for depth in 0..8 {
                let size = wide.extent();
                for (one, p) in ones.iter().zip(at) {
                    let own = one.extent();
                    assert!(
                        size <= own,
                        "{moves:?} ±{half:e} depth {depth}: {own:e} at {p:e}, {size:?}"
                    );
                }
                let quarter = (draw.word() % 4) as usize;
                fn take<S: Decide<Value = S>>(cell: &Patch<S>, quarter: usize) -> Patch<S> {
                    let ((a, b), (c, d)) = cell.quartered();
                    [a, b, c, d].into_iter().nth(quarter).unwrap()
                }
                wide = take(&wide, quarter);
                ones = ones.each_ref().map(|one| take(one, quarter));
            }
        }
    }
}
