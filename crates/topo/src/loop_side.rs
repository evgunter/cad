//! **Which side of a boundary a loop lies on**, read vertex by vertex:
//! the one home of "is loop A inside loop B" for the readers that ask it
//! of a loop's vertices. They differ on one fact, who vouches that A
//! does not cross B, and each reading is named for its answer to it.
//!
//! - **A validator** vouches for nothing: that the loop does not cross
//!   the boundary is the thing being checked. [`inside_at_every_vertex`]
//!   reads every vertex ([`ladder::climb_agreeing`]), and a loop whose
//!   vertices place on both sides crosses the boundary: a finding at a
//!   vertex placed outside, as a loop lying wholly outside is. Its
//!   verdict does not depend on which vertex the walk starts at. A loop
//!   every vertex of which reads on the boundary is told apart from one
//!   the instrument placed nowhere ([`EveryVertex`]): the first meets
//!   the boundary, the second is the instrument's silence.
//! - **A construction site** reads a loop its own operation did not
//!   cross: the operation's division (a cut, a chord run) is the
//!   premise, so every vertex that places reads the loop alike and a
//!   touch switches no side. [`side_of_an_uncrossed_ring`]
//!   asks every vertex, and the edges where none places.
//!
//! Ordering two loops already known nested (the inner of a concentric
//! pair, a hole whose outline is disjoint from it by proof) is not
//! containment and is not read here: one point settles it at its site.
//!
//! [`of_reading`] is the one adapter from a vertex's placement (a
//! planar loop's walk, `crate::point_in_loop`; the face door's reading
//! of one loop, `contain::loop_placement`) to the rung of
//! [`VertexPlaced`] both readings climb; [`sided`] is that rung for a
//! reading that takes no boundary for an answer.

use core::cell::Cell;
use core::iter::once;

use geom_core::k_stats::{AttemptEnd, Ended, read_in_turn};
use geom_core::ladder::{self, Aborts, Climb, Disagree, Refusal, Rung};

use geom_core::{Indeterminate, Sign};

use crate::entity::VertexKey;

/// REVIEW switch.
pub(crate) fn mutant(m: &str) -> bool {
    std::env::var("REVIEW_M").is_ok_and(|v| v.split(',').any(|x| x == m))
}

/// **Where one vertex placed against a region**: inside, outside, or on
/// its boundary, `B` what the instrument says of the boundary there
/// (the edge it lies on, or nothing).
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(crate) enum VertexPlaced<B> {
    /// Inside the region.
    Inside,
    /// Outside it.
    Outside,
    /// On its boundary.
    On(B),
}

/// **One vertex's reading as its rung**: the placement answers, and a
/// refusal stands by `standing`, the refusal's own
/// (`PointInLoopError::refusal` for a planar loop's walk,
/// `ContainError::refusal` for the face door's).
pub(crate) fn of_reading<B, E>(
    reading: Result<VertexPlaced<B>, E>,
    standing: impl FnOnce(&E) -> Result<Refusal, Aborts>,
) -> Rung<Result<VertexPlaced<B>, E>, E> {
    Rung::answers(reading.map(Some), standing)
}

/// **A placement rung read for its side alone**: inside answers
/// `true`, outside `false`, and a vertex on the boundary passes, saying
/// nothing about the side.
pub(crate) fn sided<B, X, E>(
    rung: Rung<Result<VertexPlaced<B>, X>, E>,
) -> Rung<Result<bool, X>, E> {
    let side = |placed: Result<VertexPlaced<B>, X>| match placed {
        Ok(VertexPlaced::Inside) => Some(Ok(true)),
        Ok(VertexPlaced::Outside) => Some(Ok(false)),
        Ok(VertexPlaced::On(_)) => None,
        Err(x) => Some(Err(x)),
    };
    match rung {
        Rung::Answers(a) => side(a).map_or(Rung::Passes, Rung::Answers),
        Rung::Aborts(a) => side(a).map_or(Rung::Passes, Rung::Aborts),
        Rung::Passes => Rung::Passes,
        Rung::InBand(e) => Rung::InBand(e),
        Rung::Blocked(e) => Rung::Blocked(e),
        Rung::Unsettled(e) => Rung::Unsettled(e),
        Rung::Capped(e) => Rung::Capped(e),
    }
}

/// **A loop read against a region at every vertex** ([`inside_at_every_vertex`]).
#[derive(Clone, Debug, PartialEq)]
pub(crate) enum EveryVertex<B, E> {
    /// Every vertex placed reads inside, and at least one placed.
    Inside,
    /// A vertex placed outside: the loop lies outside, or crosses the
    /// region's boundary. `at` is the first such vertex read.
    Outside {
        /// The vertex placed outside.
        at: VertexKey,
    },
    /// No vertex placed, and one was kept undecided: the ladder's ranked
    /// evidence ([`ladder::Evidence`]).
    Undecided(E),
    /// Every vertex read lies on the region's boundary, and at least one
    /// was read: the loop meets the boundary, at `at`, the first, where
    /// the instrument said `on`.
    OnBoundary {
        /// The first vertex read on the boundary.
        at: VertexKey,
        /// What the instrument said of the boundary there.
        on: B,
    },
    /// No vertex placed and none was kept, and the instrument had no
    /// answer at one at least (or the loop has no vertex).
    NoAnswer,
}

/// **Whether every vertex of a loop places inside a region**: `place`
/// reads one vertex as its rung ([`of_reading`]),
/// passing where the instrument has no answer there. `place` has no way
/// to stop the reading: a rung that would abort it (a refusal of the
/// whole question) is kept as a limit, so every vertex in `vertices`
/// (every vertex of the loop) is read, and a loop placed inside at one
/// vertex and outside at another is [`EveryVertex::Outside`] at the
/// outside one, whichever comes first. A vertex left undecided beside a
/// decided one is read past only where every member of the box leaves it so
/// ([`ladder::climb_agreeing`]).
pub(crate) fn inside_at_every_vertex<T: geom_core::Decide, B, E>(
    vertices: &[VertexKey],
    mut place: impl FnMut(VertexKey) -> Rung<Result<VertexPlaced<B>, E>, E>,
) -> EveryVertex<B, E> {
    let (mut no_answer, mut on) = (vertices.is_empty(), None);
    // any-climb: row — t4-ports-unpinned-for-a-kept-reading-ahead-of-an-answer
    let read = ladder::climb_agreeing::<T, _, _, _>(
        vertices.iter().copied(),
        |v| match place(v) {
            Rung::Answers(Ok(placed)) | Rung::Aborts(Ok(placed)) => match placed {
                VertexPlaced::Inside => Rung::Answers((true, v)),
                VertexPlaced::Outside => Rung::Answers((false, v)),
                VertexPlaced::On(b) => {
                    on.get_or_insert((v, b));
                    Rung::Passes
                }
            },
            Rung::Answers(Err(e)) | Rung::Aborts(Err(e)) | Rung::Blocked(e) => Rung::Blocked(e),
            Rung::Passes => {
                no_answer = true;
                Rung::Passes
            }
            Rung::InBand(e) => Rung::InBand(e),
            Rung::Unsettled(e) => Rung::Unsettled(e),
            Rung::Capped(e) => Rung::Capped(e),
        },
        |a, b| a.0 == b.0,
    );
    match read {
        Ok(Climb::Answered {
            answer: (true, _), ..
        }) => EveryVertex::Inside,
        Ok(Climb::Answered {
            answer: (false, at),
            ..
        }) => EveryVertex::Outside { at },
        Ok(Climb::Passed) => match on {
            Some((at, on)) if !no_answer => EveryVertex::OnBoundary { at, on },
            _ => EveryVertex::NoAnswer,
        },
        Ok(Climb::Undecided(e)) => EveryVertex::Undecided(e),
        Err(Disagree { first, other }) => EveryVertex::Outside {
            at: if first.0 { other.1 } else { first.1 },
        },
    }
}

geom_core::decisions! {
    /// What the points of a ring say of it ([`side_of_an_uncrossed_ring`]).
    pub enum RingSideRead {
        /// Which piece of a divided face the ring stands in.
        Stands,
    }
}

/// What the points of a ring said ([`side_of_an_uncrossed_ring`]).
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(crate) enum RingSaid<E> {
    /// The ring lies on this side, `true` inside.
    Side(bool),
    /// Every point asked lies on the division.
    OnDivision,
    /// Two vertices say two sides: the division crosses the ring.
    Crossed,
    /// Two middles say two sides.
    Parted,
    /// No point placed it, or one was left open that a member may decide: the
    /// reading left open.
    Open(E),
    /// A refusal of the whole question.
    Refused(E),
}

/// **The side of a ring that the operation's division does not cross**, the
/// one home of "which piece does this ring stand in": `place` gives one
/// point's rung, and the ring is read at its `vertices`, and where none of
/// them says anything at its `middles`, a point inside each edge that stands
/// for it.
///
/// The premise is the caller's: its own division (the cut that made the
/// region, the chord run it joined) did not cross the ring, so the ring
/// lies in one component of the plane less the division, and one decided
/// point speaks for all of it. It may touch the division, a vertex at a
/// pinch or a whole edge along it, and such a point passes.
///
/// **Every vertex is asked, and they must agree**, so no answer hangs on the
/// vertex a walk starts at. Two that part contradict the premise, a fault.
/// **The middles must agree too, and there it is no fault**: a middle may
/// stand for an edge that the ring only waits for, and two of those can lie on
/// two sides. So one unread for another reason than its margin leaves the
/// question open.
///
/// **It is one ladder**, whose first rung is all the vertices together. A
/// point left in band is gone past, to another vertex or from the vertices to
/// the middles, only where every member of the box leaves it so
/// ([`ladder::climb_agreeing`]). Two ladders in a row would go on past
/// vertices that a member decides.
///
/// The record holds the answer once, under **`RingSideRead::Stands`**
/// ([`read_in_turn`]): which point gave it is no part of the question.
/// `margin` is the margin of a refused reading, where it has one.
pub(crate) fn side_of_an_uncrossed_ring<T: geom_core::Decide, P, E>(
    vertices: impl IntoIterator<Item = P>,
    middles: impl IntoIterator<Item = P>,
    place: impl Fn(P) -> Rung<Result<bool, E>, E>,
    margin: impl Fn(&E) -> Option<Indeterminate>,
) -> RingSaid<E> {
    enum Asked<P> {
        Vertices,
        Middle(P),
    }
    // `Err` is a reading left open that ends the question, or a fault.
    type Said<E> = Result<bool, Result<E, RingSaid<E>>>;
    let agree = |a: &Said<E>, b: &Said<E>| matches!((a, b), (Ok(a), Ok(b)) if a == b);
    let rung = |p| match place(p) {
        Rung::Answers(side) => Rung::Answers(side.map_err(|e| Err(RingSaid::Refused(e)))),
        Rung::Aborts(side) => Rung::Aborts(side.map_err(|e| Err(RingSaid::Refused(e)))),
        Rung::Passes => Rung::Passes,
        Rung::InBand(e) => Rung::InBand(e),
        Rung::Blocked(e) => Rung::Blocked(e),
        Rung::Unsettled(e) => Rung::Unsettled(e),
        Rung::Capped(e) => Rung::Capped(e),
    };
    let left = |e: Option<E>| Ended {
        ending: match &e {
            None => AttemptEnd::Unread,
            Some(e) => margin(e).map_or(AttemptEnd::Unsettled, AttemptEnd::Undecided),
        },
        report: e,
    };
    let read = read_in_turn(
        RingSideRead::Stands,
        [(vertices, middles)],
        |(points, middles)| {
            let mut points = Some(points);
            let decided = Cell::new(false);
            let on_edges = middles.into_iter().take_while(|_| !decided.get());
            // any-climb: pin — a_rings_middles_must_agree_and_are_passed_over_only_in_band
            let read = ladder::climb_agreeing::<T, _, _, _>(
                once(Asked::Vertices).chain(on_edges.map(Asked::Middle)),
                |asked| match asked {
                    Asked::Vertices => {
                        let points = points.take().into_iter().flatten();
                        // any-climb: pin — a_planar_ring_vertex_escalating_hands_re_homing_to_the_next
                        let read = ladder::climb_agreeing::<T, _, _, _>(points, rung, agree);
                        match read {
                            Ok(Climb::Answered { answer, .. }) => {
                                decided.set(true);
                                match answer {
                                    Ok(side) => Rung::Answers(Ok(side)),
                                    Err(refused) => Rung::Aborts(Err(refused)),
                                }
                            }
                            Ok(Climb::Undecided(e)) if margin(&e).is_some() || mutant("vband") => Rung::InBand(e),
                            Ok(Climb::Undecided(e)) => Rung::Unsettled(e),
                            Ok(Climb::Passed) => Rung::Passes,
                            Err(_) => Rung::Aborts(Err(Err(RingSaid::Crossed))),
                        }
                    }
                    Asked::Middle(p) => match rung(p) {
                        Rung::Blocked(e) | Rung::Unsettled(e) | Rung::Capped(e) if !mutant("openmid") => {
                            Rung::Aborts(Err(Ok(e)))
                        }
                        read => read,
                    },
                },
                agree,
            );
            match read {
                Ok(Climb::Answered { answer, .. }) => match answer {
                    Ok(true) => Ok(Ok(Sign::Positive)),
                    Ok(false) => Ok(Ok(Sign::Negative)),
                    Err(Ok(open)) => Ok(Err(left(Some(open)))),
                    Err(Err(fault)) => Err(fault),
                },
                Ok(Climb::Undecided(open)) => Ok(Err(left(Some(open)))),
                Ok(Climb::Passed) => Ok(Err(left(None))),
                Err(_) => Err(RingSaid::Parted),
            }
        },
    );
    match read {
        Err(fault) => fault,
        Ok(Ok(sign)) => RingSaid::Side(sign == Sign::Positive),
        // reader_door: door — what no point placed refuses on what was left open
        Ok(Err(unanswered)) => unanswered
            .into_attempts()
            .into_iter()
            .find_map(|(_, open)| open)
            .map_or(RingSaid::OnDivision, RingSaid::Open),
    }
}

#[cfg(test)]
#[allow(clippy::panic, clippy::expect_used)]
mod tests {
    use super::*;

    /// **What a point left in band says of the question, over a box and at a
    /// point.** It is gone past, to the next vertex, the next middle or from
    /// the vertices to the middles, where every member leaves it in band, and
    /// where one may decide it the question is open. The middles are asked
    /// where no vertex decides, and only there. Two vertices on two sides are
    /// a division that crosses the ring.
    ///
    /// Red where a point that a member may decide is gone past, where one
    /// middle or one vertex is taken for the ring, or where a vertex in band
    /// ends the reading.
    #[test]
    fn a_rings_middles_must_agree_and_are_passed_over_only_in_band() {
        use crate::ring_path::RingPathRead;
        use geom_core::k_stats::decide;
        use geom_core::{Band, Decide, Escalation, Interval, Margin, Tol};
        /// What the ring says, each point its margin inside the division, and
        /// how many points were asked.
        fn said<T: Decide>(vertices: &[T], middles: &[T]) -> (Option<RingSaid<()>>, usize) {
            let band = Band::linear(Tol::witness()).expect("a band");
            let asked = core::cell::Cell::new(0);
            let place = |at: T| {
                asked.set(asked.get() + 1);
                match decide(RingPathRead::Lean, Margin::of(at), band).map_err(Escalation::erased) {
                    Ok(Sign::Zero) => Rung::Passes,
                    Ok(side) => Rung::Answers(Ok(side == Sign::Positive)),
                    Err(diag) => Refusal::Margin(diag).rung(diag),
                }
            };
            let said = side_of_an_uncrossed_ring::<T, _, _>(
                vertices.to_vec(),
                middles.to_vec(),
                place,
                |e: &Indeterminate| Some(*e),
            );
            let said = match said {
                RingSaid::Side(side) => Some(RingSaid::Side(side)),
                RingSaid::OnDivision => Some(RingSaid::OnDivision),
                RingSaid::Crossed => Some(RingSaid::Crossed),
                RingSaid::Parted => Some(RingSaid::Parted),
                RingSaid::Open(_) => None,
                RingSaid::Refused(e) => panic!("no point refuses the question: {e:?}"),
            };
            (said, asked.get())
        }
        let zero = Band::linear(Tol::witness()).expect("a band").zero();
        let near = 1.5 * zero;
        for (at, side) in [(1.0, true), (-1.0, false)] {
            let side = Some(RingSaid::Side(side));
            // A vertex decides, and no middle is asked.
            assert_eq!(said(&[0.0, near, at], &[-at]), (side, 3));
            assert_eq!(said(&[0.0], &[0.0, near, at]), (side, 4));
            assert_eq!(said(&[near], &[at]), (side, 2));
            assert_eq!(said(&[0.0], &[at, -at]).0, Some(RingSaid::Parted));
            let crossed = said(&[at, -at], &[]).0;
            assert_eq!(crossed, Some(RingSaid::Crossed), "a planted wrong vertex");
        }
        assert_eq!(said(&[0.0], &[0.0]).0, Some(RingSaid::OnDivision));
        assert_eq!(said(&[near], &[0.0]).0, None);
        let over = |(lo, hi)| Interval::from_bounds(lo, hi);
        let [on, inside] = [(0.0, 0.0), (1.0, 1.0)].map(over);
        // Of a box in band no member decides. Of the others some do.
        for (box_, passed) in [
            ((near, 1.1 * near), true),
            ((near, 1.0), false),
            ((-1.0, 1.0), false),
            ((-1.0, near), false),
        ] {
            let left = over(box_);
            let want = passed.then_some(RingSaid::Side(true));
            for (vertices, middles) in [
                (vec![left, inside], vec![]),
                (vec![inside, left], vec![]),
                (vec![on, left], vec![inside]),
                (vec![on], vec![left, inside]),
                (vec![on], vec![inside, left]),
            ] {
                assert_eq!(said(&vertices, &middles).0, want, "{box_:?} {vertices:?}");
            }
            assert_eq!(said(&[left], &[on]).0, None);
        }
    }

    /// REVIEW (PR 11263): whatever a box of margins answers, every member
    /// drawn from it answers, over drawn vertices and middles; and the
    /// answer does not hang on the order of either.
    #[test]
    fn review_a_box_answers_as_every_member() {
        use crate::ring_path::RingPathRead;
        use geom_core::k_stats::{Bracket, decide};
        use geom_core::{Band, Decide, Escalation, Interval, Margin, Tol};
        fn said<T: Decide>(vertices: &[T], middles: &[T]) -> (String, bool) {
            let band = Band::linear(Tol::witness()).expect("a band");
            let place = |at: T| match decide(RingPathRead::Lean, Margin::of(at), band).map_err(Escalation::erased) {
                Ok(Sign::Zero) => Rung::Passes,
                Ok(side) => Rung::Answers(Ok(side == Sign::Positive)),
                Err(diag) => Refusal::Margin(diag).rung(diag),
            };
            let frame = Bracket::open();
            let said = side_of_an_uncrossed_ring::<T, _, _>(vertices.to_vec(), middles.to_vec(), place, |e: &Indeterminate| Some(*e));
            let rec = frame.finish();
            let s = match said {
                RingSaid::Open(_) => "Open".to_owned(),
                RingSaid::Refused(_) => "Refused".to_owned(),
                other => format!("{other:?}"),
            };
            (s, rec.escalations.is_empty())
        }
        let zero = Band::linear(Tol::witness()).expect("a band").zero();
        let marks = [0.0, 0.5, 1.0, 1.5, 3.0, 9.0, 1e3, 1e8].map(|m| m * zero);
        let mut seed = 0x1234_5678_9abc_def1_u64;
        let mut next = |n: usize| {
            seed = seed.wrapping_mul(6_364_136_223_846_793_005).wrapping_add(1_442_695_040_888_963_407);
            ((seed >> 33) as usize) % n
        };
        let (mut answered, mut wrong, mut kinds) = (0, Vec::new(), std::collections::BTreeMap::new());
        for _ in 0..200_000 {
            let one = next(2) == 0;
            let mut draw = |n: usize| -> Vec<(f64, f64)> {
                (0..n).map(|_| {
                    let mut end = || marks[next(marks.len())] * if one || next(2) == 0 { 1.0 } else { -1.0 };
                    let (a, b) = (end(), end());
                    let (a, b) = if next(3) == 0 { (a, b) } else { (a, a) };
                    (a.min(b), a.max(b))
                }).collect()
            };
            let (vs, ms) = (draw(3), draw(3));
            let (vs, ms) = (&vs[..next(4)], &ms[..next(4)]);
            let over = |x: &[(f64, f64)]| x.iter().map(|&(l, h)| Interval::from_bounds(l, h)).collect::<Vec<_>>();
            let (box_, closed) = said(&over(vs), &over(ms));
            let rev = |x: &[(f64, f64)]| { let mut x = x.to_vec(); x.reverse(); x };
            let turned = said(&over(&rev(vs)), &over(&rev(ms)));
            if turned.0 != box_ { wrong.push(format!("ORDER {vs:?} {ms:?}: {box_} {turned:?}")); }
            *kinds.entry((box_.clone(), closed)).or_insert(0) += 1;
            if box_ == "Open" { continue; }
            answered += 1;
            for k in 0..5 {
                let mut pick = |x: &[(f64, f64)]| x.iter().map(|&(l, h)| match k { 0 => l, 1 => h, _ => l + (h - l) * next(1000) as f64 / 999.0 }).collect::<Vec<f64>>();
                let (v, m) = (pick(vs), pick(ms));
                let got = said::<f64>(&v, &m).0;
                if got != box_ { wrong.push(format!("{vs:?} {ms:?}: box {box_} closed {closed}, member {v:?} {m:?} {got}")); }
            }
        }
        eprintln!("{kinds:?} answered {answered} wrong {}", wrong.len());
        for w in wrong.iter().take(12) { eprintln!("{w}"); }
        assert!(wrong.is_empty());
    }

    fn keys(n: usize) -> Vec<VertexKey> {
        let mut arena = slotmap::SlotMap::<VertexKey, ()>::with_key();
        (0..n).map(|_| arena.insert(())).collect()
    }

    /// One vertex's rung: `Some(inside)` placed, `None` on the boundary.
    fn rung(side: Option<bool>) -> Rung<Result<VertexPlaced<()>, ()>, ()> {
        Rung::Answers(Ok(match side {
            Some(true) => VertexPlaced::Inside,
            Some(false) => VertexPlaced::Outside,
            None => VertexPlaced::On(()),
        }))
    }

    /// The verdict at every rotation of a walk of `sides` (`Some(inside)`
    /// placed, `None` on the boundary).
    fn every_rotation(sides: &[Option<bool>]) -> Vec<EveryVertex<(), ()>> {
        let vs = keys(sides.len());
        (0..sides.len())
            .map(|r| {
                let order: Vec<usize> = (r..sides.len()).chain(0..r).collect();
                let walk: Vec<VertexKey> = order.iter().map(|&i| vs[i]).collect();
                inside_at_every_vertex::<f64, _, _>(&walk, |v| {
                    let i = vs.iter().position(|&w| w == v).expect("a vertex");
                    rung(sides[i])
                })
            })
            .collect()
    }

    /// A loop placed on both sides reads outside in every walk order, at
    /// its outside vertex; one placed alike reads that side; one on the
    /// boundary at every vertex meets it, and one the instrument has no
    /// answer for at a vertex is not read as meeting it.
    #[test]
    fn a_crossing_loop_reads_outside_at_its_outside_vertex_in_every_walk_order() {
        let vs = keys(3);
        for verdict in every_rotation(&[Some(true), None, Some(false)]) {
            assert!(
                matches!(verdict, EveryVertex::Outside { .. }),
                "a crossing reads outside: {verdict:?}"
            );
        }
        let crossing = inside_at_every_vertex::<f64, _, _>(&vs, |v| rung(Some(v != vs[2])));
        assert_eq!(
            crossing,
            EveryVertex::Outside { at: vs[2] },
            "the outside vertex is named, not the first read"
        );
        assert!(
            every_rotation(&[Some(true), None, Some(true)])
                .iter()
                .all(|v| *v == EveryVertex::Inside),
            "placed inside alike"
        );
        assert!(
            every_rotation(&[None, None])
                .iter()
                .all(|v| matches!(v, EveryVertex::OnBoundary { .. })),
            "on the boundary at every vertex"
        );
        let silent = inside_at_every_vertex::<f64, _, _>(&vs, |v| {
            if v == vs[1] { Rung::Passes } else { rung(None) }
        });
        assert_eq!(
            silent,
            EveryVertex::NoAnswer,
            "a vertex without an answer is not on the boundary"
        );
        assert_eq!(
            inside_at_every_vertex::<f64, (), ()>(&[], |_| Rung::Passes),
            EveryVertex::NoAnswer,
            "no vertex read"
        );
    }

    /// A refusal of the whole question does not stop the every-vertex
    /// reading: a later vertex placed outside is still the verdict.
    #[test]
    fn an_aborting_vertex_does_not_hide_a_later_outside_one() {
        let vs = keys(2);
        let got = inside_at_every_vertex::<f64, _, _>(&vs, |v| {
            if v == vs[0] {
                Rung::Aborts(Err(()))
            } else {
                rung(Some(false))
            }
        });
        assert_eq!(got, EveryVertex::<(), ()>::Outside { at: vs[1] });
    }
}
