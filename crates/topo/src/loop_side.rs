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
//!   touch switches no side. [`side_of_a_loop_the_division_does_not_cross`]
//!   takes the first point of the loop that places, its vertices and then the
//!   points of its edges. A site that places its loop on
//!   a curved face reads the premise as well as the side
//!   ([`side_every_vertex_agrees_on`]). Where the loop lies on the division
//!   all along, what is still to be joined to it says its side
//!   ([`side_of_what_is_to_come`]).
//!
//! A third reader asks a construction site's question with no placement to read:
//! on a curved face the side of a run is read by paths to its edges
//! (`chord_join`'s `path_ring_side`, under `RingPathRead::RingSide`).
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

use geom_core::k_stats::{Answer, Answered, AttemptEnd, Ended, Says, ask, read_in_turn};
use geom_core::ladder::{self, Aborts, Answering, Climb, Disagree, Refusal, Rung};

use geom_core::{Indeterminate, Sign};

use crate::entity::VertexKey;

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

/// Which side of a division a loop that it does not cross lies on
/// ([`side_of_a_loop_the_division_does_not_cross`]).
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(crate) enum DivisionSide {
    Inside,
    Outside,
    /// Every point passes. What that means (a loop on the division, a loop
    /// nothing placed) is the caller's.
    Unsaid,
}

impl Answer for DivisionSide {
    /// Positive inside, Negative outside, Zero where no vertex says.
    fn says(self) -> Says {
        match self {
            Self::Inside => Sign::Positive,
            Self::Outside => Sign::Negative,
            Self::Unsaid => Sign::Zero,
        }
        .says()
    }
}

/// **The side of a loop the operation's division does not cross**, read
/// at the first of its `points` that places: its vertices, and after them, for
/// a caller that hands them in, points of its edges, since a loop's every
/// vertex can stand on the division where an edge between two does not. `read`
/// gives one point's rung (its placement through [`of_reading`] and [`sided`],
/// answering `Ok(true)` inside). One question, `name`, each caller's own, whose answer
/// is the side ([`DivisionSide`]).
///
/// The premise is the caller's: its own division (the cut that made the
/// region, the chord run it joined) did not cross the loop, so the loop
/// lies in one component of the plane less the division, and every
/// point that places reads that one side ([`Answering::Any`]). It may
/// touch the division at a vertex (a pinch), or along an edge, so a point on
/// the boundary passes and the next is read; a kept refusal refuses only where
/// no point places ([`ladder::climb`]).
///
/// **A second premise, the caller's too: each point lies on the face it is read
/// against**, within the band's zero, as a finished body's vertices do. A
/// vertex definitely off it aborts `read`. One left undecided over a box may be
/// off it at a member, and the box would answer past that member's refusal.
/// Each caller holds its vertices to this where debug assertions are on
/// ([`crate::held::Held::check`]).
///
/// Over a box both premises are every member's, so a side read at one point is
/// the loop's at each of them, whatever another left undecided: that one
/// reads there the same side, or the boundary, or nothing.
///
/// # Errors
///
/// No point places and one was kept: the refusal ranked first. Or a refusal
/// `read` aborts on.
pub(crate) fn side_of_a_loop_the_division_does_not_cross<P, E>(
    name: impl geom_core::decision::Names,
    points: impl IntoIterator<Item = P>,
    read: impl FnMut(P) -> Rung<Result<bool, E>, E>,
) -> Result<DivisionSide, E> {
    let read = || {
        // any-climb: pin — a_planar_ring_vertex_escalating_hands_re_homing_to_the_next
        match ladder::climb(Answering::Any, points, read) {
            Climb::Answered { answer, .. } => answer.map(|inside| match inside {
                true => DivisionSide::Inside,
                false => DivisionSide::Outside,
            }),
            Climb::Passed => Ok(DivisionSide::Unsaid),
            Climb::Undecided(e) => Err(e),
        }
        .map(Answered::<DivisionSide, ()>::bare)
    };
    ask(name, read, |_| AttemptEnd::Unread).map(|side| side.answer)
}

/// What the points inside segments still to be joined say of the loops they end
/// on ([`side_of_what_is_to_come`]).
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(crate) enum ToCome<E> {
    /// They lie on this side, `true` inside.
    Side(bool),
    /// Each is on the division, or there is none.
    OnDivision,
    /// Two say two sides.
    Parted,
    /// None decides, or one was left open that a member may decide: the reading
    /// left open.
    Open(E),
    /// A refusal of the whole question.
    Refused(E),
}

/// **What `questions` of the segments still to be joined say, asked in turn**:
/// the first that does not find each of its points on the division
/// ([`ToCome::OnDivision`]). One that leaves a point open is that answer, and no
/// later one is asked past it. A box finds a point on the division only where
/// every member does, so no member stops at a question that its box went past.
pub(crate) fn asked_in_turn<E, R>(
    questions: impl IntoIterator<Item = Result<ToCome<E>, R>>,
) -> Result<ToCome<E>, R> {
    for said in questions {
        let said = said?;
        if !matches!(said, ToCome::OnDivision) {
            return Ok(said);
        }
    }
    Ok(ToCome::OnDivision)
}

/// **The side of a loop that lies on the division all along, by the segments
/// still to be joined to it**: `points` holds a point inside each, and `place`
/// gives one's rung. The division crosses none of them.
///
/// **They are all asked, and must agree.** They are no points of the loop, and
/// two that end at one vertex can lie on two sides, where several corners
/// share it. So one left open leaves the question open beside one that
/// decides, since a member may read it on the other side. Only one that every
/// member of the box leaves in band is gone past ([`ladder::climb_agreeing`]).
///
/// The record holds the answer once, under the caller's `name`. `margin` is
/// the margin of a refused reading, where it has one.
pub(crate) fn side_of_what_is_to_come<T: geom_core::Decide, P, E>(
    name: impl geom_core::decision::Names,
    points: impl IntoIterator<Item = P>,
    place: impl Fn(P) -> Rung<Result<bool, E>, E>,
    margin: impl Fn(&E) -> Option<Indeterminate>,
) -> ToCome<E> {
    /// What a rung ends the reading with.
    enum Said<E> {
        Side(bool),
        Open(E),
        Refused(E),
    }
    let agree =
        |a: &Said<E>, b: &Said<E>| matches!((a, b), (Said::Side(a), Said::Side(b)) if a == b);
    let said = |side: Result<bool, E>| side.map_or_else(Said::Refused, Said::Side);
    let left = |e: Option<E>| Ended {
        ending: match &e {
            None => AttemptEnd::Unread,
            Some(e) => margin(e).map_or(AttemptEnd::Unsettled, AttemptEnd::Undecided),
        },
        report: e,
    };
    let read = read_in_turn(name, [points], |points| {
        // any-climb: pin — the_segments_to_come_must_agree_and_are_passed_over_only_in_band
        let read = ladder::climb_agreeing::<T, _, _, _>(
            points,
            |p| match place(p) {
                Rung::Answers(side) => Rung::Answers(said(side)),
                Rung::Aborts(side) => Rung::Aborts(said(side)),
                Rung::Passes => Rung::Passes,
                Rung::InBand(e) => Rung::InBand(e),
                Rung::Blocked(e) | Rung::Unsettled(e) | Rung::Capped(e) => {
                    Rung::Aborts(Said::Open(e))
                }
            },
            agree,
        );
        match read {
            Ok(Climb::Answered { answer, .. }) => match answer {
                Said::Side(true) => Ok(Ok(Sign::Positive)),
                Said::Side(false) => Ok(Ok(Sign::Negative)),
                Said::Open(open) => Ok(Err(left(Some(open)))),
                Said::Refused(refused) => Err(ToCome::Refused(refused)),
            },
            Ok(Climb::Undecided(open)) => Ok(Err(left(Some(open)))),
            Ok(Climb::Passed) => Ok(Err(left(None))),
            Err(_) => Err(ToCome::Parted),
        }
    });
    match read {
        Err(ends) => ends,
        Ok(Ok(sign)) => ToCome::Side(sign == Sign::Positive),
        // reader_door: door — what no point placed refuses on what was left open
        Ok(Err(unanswered)) => unanswered
            .into_attempts()
            .into_iter()
            .find_map(|(_, open)| open)
            .map_or(ToCome::OnDivision, ToCome::Open),
    }
}

/// What a climb whose answers have to agree ends as: its outcome, or two
/// answers that differ.
pub(crate) type Agreed<A, E> = Result<Climb<A, E>, Disagree<A>>;

/// **The side every vertex of a loop that places agrees on**:
/// [`side_of_a_loop_the_division_does_not_cross`] with its premise read.
/// Every vertex is read, `read` giving its rung as there, and two decided
/// sides that differ are a [`Disagree`]: a loop the division does cross,
/// or a reading that is wrong at one of them. What stands for a boundary
/// vertex, a kept refusal and an abort is the same.
///
/// # Errors
///
/// [`Disagree`] where two vertices place on different sides.
pub(crate) fn side_every_vertex_agrees_on<T: geom_core::Decide, X, E>(
    vertices: impl IntoIterator<Item = VertexKey>,
    read: impl FnMut(VertexKey) -> Rung<Result<bool, X>, E>,
) -> Agreed<Result<bool, X>, E> {
    // any-climb: pin — a_ring_on_both_sides_of_the_run_is_refused_and_one_in_band_is_read_past
    ladder::climb_agreeing::<T, _, _, _>(
        vertices,
        read,
        |a, b| matches!((a, b), (Ok(a), Ok(b)) if a == b),
    )
}

#[cfg(test)]
#[allow(clippy::panic, clippy::expect_used)]
mod tests {
    use super::*;

    /// **What a point left in band says of the question, over a box and at a
    /// point.** It is gone past where every member leaves it in band, and where
    /// one may decide it the question is open, as it is where one does not
    /// settle. Two points on two sides are said as that.
    ///
    /// Red where a point that a member may decide is gone past, where one is
    /// taken for all, or where one that does not settle is read as in band.
    #[test]
    fn the_segments_to_come_must_agree_and_are_passed_over_only_in_band() {
        use crate::ring_path::RingPathRead;
        use geom_core::k_stats::decide;
        use geom_core::{Band, Decide, Escalation, Interval, Margin, Tol};
        #[derive(Clone, Copy, Debug)]
        enum At<T> {
            By(T),
            Unsettled,
        }
        fn said<T: Decide>(points: &[At<T>]) -> Option<ToCome<()>> {
            let band = Band::linear(Tol::witness()).expect("a band");
            let place = |at: At<T>| {
                let At::By(at) = at else {
                    return Rung::Unsettled(None);
                };
                match decide(RingPathRead::Lean, Margin::of(at), band).map_err(Escalation::erased) {
                    Ok(Sign::Zero) => Rung::Passes,
                    Ok(side) => Rung::Answers(Ok(side == Sign::Positive)),
                    Err(diag) => Refusal::Margin(diag).rung(Some(diag)),
                }
            };
            let name = RingPathRead::Winds;
            match side_of_what_is_to_come::<T, _, _>(name, points.to_vec(), place, |e| *e) {
                ToCome::Side(side) => Some(ToCome::Side(side)),
                ToCome::OnDivision => Some(ToCome::OnDivision),
                ToCome::Parted => Some(ToCome::Parted),
                ToCome::Open(_) => None,
                ToCome::Refused(e) => panic!("no point refuses the question: {e:?}"),
            }
        }
        let zero = Band::linear(Tol::witness()).expect("a band").zero();
        let near = 1.5 * zero;
        let at = |xs: &[f64]| said(&xs.iter().map(|&x| At::By(x)).collect::<Vec<_>>());
        for (by, side) in [(1.0, true), (-1.0, false)] {
            assert_eq!(at(&[0.0, near, by]), Some(ToCome::Side(side)));
            assert_eq!(at(&[by, near]), Some(ToCome::Side(side)));
            assert_eq!(at(&[by, -by]), Some(ToCome::Parted));
            for points in [[At::Unsettled, At::By(by)], [At::By(by), At::Unsettled]] {
                assert_eq!(said(&points), None, "{points:?}");
            }
        }
        assert_eq!(at(&[]), Some(ToCome::OnDivision));
        assert_eq!(at(&[0.0]), Some(ToCome::OnDivision));
        assert_eq!(at(&[near]), None);
        let over = |(lo, hi)| At::By(Interval::from_bounds(lo, hi));
        let [on, inside] = [(0.0, 0.0), (1.0, 1.0)].map(over);
        // Of a box in band no member decides. Of the others some do.
        for (box_, passed) in [
            ((near, 1.1 * near), true),
            ((near, 1.0), false),
            ((-1.0, 1.0), false),
            ((-1.0, near), false),
        ] {
            let want = passed.then_some(ToCome::Side(true));
            for points in [vec![over(box_), inside], vec![on, inside, over(box_)]] {
                assert_eq!(said(&points), want, "{points:?}");
            }
            assert_eq!(said(&[over(box_), on]), None);
        }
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
