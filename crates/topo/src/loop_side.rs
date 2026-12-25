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

use geom_core::k_stats::{AttemptEnd, Ended, read_in_turn};
use geom_core::ladder::{self, Aborts, Climb, Disagree, Refusal, Rung};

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
/// outside one, whichever comes first. A vertex kept in band beside a
/// decided reading is superseded, as [`ladder::climb_agreeing`] records
/// it.
pub(crate) fn inside_at_every_vertex<B, E>(
    vertices: &[VertexKey],
    mut place: impl FnMut(VertexKey) -> Rung<Result<VertexPlaced<B>, E>, E>,
) -> EveryVertex<B, E> {
    let (mut no_answer, mut on) = (vertices.is_empty(), None);
    // any-climb: row — t4-ports-unpinned-for-a-kept-reading-ahead-of-an-answer
    let read = ladder::climb_agreeing(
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
    Apart,
    /// No point placed it, and this is the first reading left open.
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
/// vertex a walk starts at. Two that part contradict the premise, a fault at
/// every member, so a vertex left open is passed over beside one that
/// decides. **The middles must agree too, and there it is no fault**: a
/// middle may stand for an edge that the ring only waits for, and two of
/// those can lie on two sides. A member may refuse for that, so a middle left
/// open is passed over beside one that decides only where it is in band at
/// every member ([`Indeterminate::in_band`]).
///
/// The record holds the answer once, under **`RingSideRead::Stands`**
/// ([`read_in_turn`]): which point gave it is no part of the question.
/// `margin` is the margin of a refused reading, where it has one.
pub(crate) fn side_of_an_uncrossed_ring<P, E>(
    vertices: impl IntoIterator<Item = P>,
    middles: impl FnOnce() -> Vec<P>,
    place: impl Fn(P) -> Rung<Result<bool, E>, E>,
    margin: impl Fn(&E) -> Option<Indeterminate>,
) -> RingSaid<E> {
    enum Asked<V, M> {
        Vertices(V),
        Middles(M),
    }
    // `Err` is a reading left open that ends the attempt.
    type Said<E> = Result<bool, Result<E, RingSaid<E>>>;
    let agree = |a: &Said<E>, b: &Said<E>| matches!((a, b), (Ok(a), Ok(b)) if a == b);
    let refused = |e| Err(Err(RingSaid::Refused(e)));
    let ended = |e: Option<E>| Ended {
        ending: match &e {
            None => AttemptEnd::Unread,
            Some(e) => margin(e).map_or(AttemptEnd::Unsettled, AttemptEnd::Undecided),
        },
        report: e,
    };
    let sign = |inside| {
        if inside {
            Sign::Positive
        } else {
            Sign::Negative
        }
    };
    let said = |read: Result<Climb<Said<E>, E>, Disagree<Said<E>>>, parted| match read {
        Ok(Climb::Answered { answer, .. }) => match answer {
            Ok(inside) => Ok(Ok(sign(inside))),
            Err(Ok(open)) => Ok(Err(ended(Some(open)))),
            Err(Err(fault)) => Err(fault),
        },
        Ok(Climb::Undecided(open)) => Ok(Err(ended(Some(open)))),
        Ok(Climb::Passed) => Ok(Err(ended(None))),
        Err(_) => Err(parted),
    };
    let read = read_in_turn(
        RingSideRead::Stands,
        [Asked::Vertices(vertices), Asked::Middles(middles)],
        |asked| match asked {
            Asked::Vertices(points) => {
                let rung = |p| match place(p) {
                    Rung::Answers(side) => {
                        Rung::Answers(side.map_err(|e| Err(RingSaid::Refused(e))))
                    }
                    Rung::Aborts(side) => Rung::Aborts(side.or_else(refused)),
                    Rung::Passes => Rung::Passes,
                    Rung::InBand(e) => Rung::InBand(e),
                    Rung::Blocked(e) => Rung::Blocked(e),
                    Rung::Unsettled(e) => Rung::Unsettled(e),
                    Rung::Capped(e) => Rung::Capped(e),
                };
                // any-climb: pin — a_planar_ring_vertex_escalating_hands_re_homing_to_the_next
                said(
                    ladder::climb_agreeing(points, rung, agree),
                    RingSaid::Crossed,
                )
            }
            Asked::Middles(points) => {
                let rung = |p| match place(p) {
                    Rung::Answers(side) => {
                        Rung::Answers(side.map_err(|e| Err(RingSaid::Refused(e))))
                    }
                    Rung::Aborts(side) => Rung::Aborts(side.or_else(refused)),
                    Rung::Passes => Rung::Passes,
                    Rung::InBand(e) if margin(&e).is_some_and(|d| d.in_band()) => Rung::InBand(e),
                    Rung::InBand(e) | Rung::Blocked(e) | Rung::Unsettled(e) | Rung::Capped(e) => {
                        Rung::Aborts(Err(Ok(e)))
                    }
                };
                // any-climb: pin — a_rings_middles_must_agree_and_are_passed_over_only_in_band
                said(
                    ladder::climb_agreeing(points(), rung, agree),
                    RingSaid::Apart,
                )
            }
        },
    );
    match read {
        Err(fault) => fault,
        Ok(Ok(sign)) => RingSaid::Side(sign == Sign::Positive),
        // reader_door: door — the first point left open refuses, where none answers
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

    /// **A middle left open over a box ends the reading, though another
    /// decides**, and one in band is passed over, at a member and over a box
    /// that lies in the band. A vertex left open is passed over either way,
    /// and the middles are asked where no vertex decides, and only there.
    ///
    /// Two vertices on two sides are a division that crosses the ring.
    ///
    /// Red where every open middle is passed over, where one middle or one
    /// vertex is taken for the ring, or where a vertex in band ends the reading.
    #[test]
    fn a_rings_middles_must_agree_and_are_passed_over_only_in_band() {
        use crate::ring_path::RingPathRead;
        use geom_core::k_stats::decide;
        use geom_core::{Band, Decide, Escalation, Interval, Margin, Tol};
        let band = Band::linear(Tol::witness()).expect("a band");
        fn left<T: Decide>(at: T, band: Band) -> Indeterminate {
            decide(RingPathRead::Lean, Margin::of(at), band)
                .map_err(Escalation::erased)
                .expect_err("left open")
        }
        #[derive(Clone, Copy)]
        enum At {
            Side(bool),
            On,
            Left(Indeterminate),
        }
        use At::{Left, On, Side};
        let asked = core::cell::Cell::new(0);
        let said = |vertices: &[At], middles: &[At]| {
            asked.set(0);
            let place = |at| {
                asked.set(asked.get() + 1);
                match at {
                    Side(side) => Rung::Answers(Ok(side)),
                    On => Rung::Passes,
                    Left(diag) => Refusal::Margin(diag).rung(diag),
                }
            };
            side_of_an_uncrossed_ring(vertices.to_vec(), || middles.to_vec(), place, |e| Some(*e))
        };
        for side in [true, false] {
            assert_eq!(
                said(&[On, Side(side)], &[Side(!side)]),
                RingSaid::Side(side)
            );
            assert_eq!(asked.get(), 2, "a vertex decides, so no middle is asked");
            assert_eq!(said(&[On], &[On, Side(side)]), RingSaid::Side(side));
            assert_eq!(said(&[On], &[Side(side), Side(!side)]), RingSaid::Apart);
        }
        assert_eq!(said(&[On], &[On]), RingSaid::OnDivision);
        for sides in [[Side(true), Side(false)], [Side(false), Side(true)]] {
            assert_eq!(
                said(&sides, &[]),
                RingSaid::Crossed,
                "a planted wrong vertex"
            );
        }
        let read = |diag| said(&[On], &[Left(diag), Side(true)]);
        let past = 1.5 * band.zero();
        let over = |lo, hi| left(Interval::from_bounds(lo, hi), band);
        assert_eq!(read(left(past, band)), RingSaid::Side(true), "a member");
        assert_eq!(
            read(over(past, 1.1 * past)),
            RingSaid::Side(true),
            "a box in band"
        );
        for open in [over(-1.0, 1.0), over(past, 1.0)] {
            assert!(
                matches!(read(open), RingSaid::Open(_)),
                "a middle left open"
            );
            let vertex = said(&[Left(open)], &[Side(true)]);
            assert_eq!(vertex, RingSaid::Side(true), "a vertex left open");
            assert!(matches!(said(&[Left(open)], &[On]), RingSaid::Open(_)));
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
                inside_at_every_vertex(&walk, |v| {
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
        let crossing = inside_at_every_vertex(&vs, |v| rung(Some(v != vs[2])));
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
        let silent =
            inside_at_every_vertex(&vs, |v| if v == vs[1] { Rung::Passes } else { rung(None) });
        assert_eq!(
            silent,
            EveryVertex::NoAnswer,
            "a vertex without an answer is not on the boundary"
        );
        assert_eq!(
            inside_at_every_vertex::<(), ()>(&[], |_| Rung::Passes),
            EveryVertex::NoAnswer,
            "no vertex read"
        );
    }

    /// A refusal of the whole question does not stop the every-vertex
    /// reading: a later vertex placed outside is still the verdict.
    #[test]
    fn an_aborting_vertex_does_not_hide_a_later_outside_one() {
        let vs = keys(2);
        let got = inside_at_every_vertex(&vs, |v| {
            if v == vs[0] {
                Rung::Aborts(Err(()))
            } else {
                rung(Some(false))
            }
        });
        assert_eq!(got, EveryVertex::<(), ()>::Outside { at: vs[1] });
    }
}
