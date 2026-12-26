//! REVIEW probe (PR 11263, never merged): `topo`'s `side_of_an_uncrossed_ring`,
//! copied from `loop_side.rs`, over drawn boxes against drawn members.
#![allow(clippy::all, clippy::pedantic, clippy::expect_used, missing_docs, dead_code, unused)]
use core::cell::Cell;
use core::iter::once;
use geom_core::k_stats::{AttemptEnd, Ended, read_in_turn};
use geom_core::ladder::{self, Aborts, Climb, Disagree, Refusal, Rung};
use geom_core::{Indeterminate, Sign};
geom_core::decisions! {
    /// One point's side.
    pub enum Side {
        /// Its margin.
        Lean,
    }
}
geom_core::decisions! {
    /// What the points of a ring say of it .
    pub enum RingSideRead {
        /// Which piece of a divided face the ring stands in.
        Stands,
    }
}

/// What the points of a ring said .
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
enum RingSaid<E> {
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
/// (`climb_agreeing`). Two ladders in a row would go on past
/// vertices that a member decides.
///
/// The record holds the answer once, under **`RingSideRead::Stands`**
/// : which point gave it is no part of the question.
/// `margin` is the margin of a refused reading, where it has one.
fn side_of_an_uncrossed_ring<T: geom_core::Decide, P, E>(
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
                            Ok(Climb::Undecided(e)) if margin(&e).is_some() => Rung::InBand(e),
                            Ok(Climb::Undecided(e)) => Rung::Unsettled(e),
                            Ok(Climb::Passed) => Rung::Passes,
                            Err(_) => Rung::Aborts(Err(Err(RingSaid::Crossed))),
                        }
                    }
                    Asked::Middle(p) => match rung(p) {
                        Rung::Blocked(e) | Rung::Unsettled(e) | Rung::Capped(e) => {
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


fn main() {
        use geom_core::k_stats::{Bracket, decide};
        use geom_core::{Band, Decide, Escalation, Interval, Margin, Tol};
        fn said<T: Decide>(vertices: &[T], middles: &[T]) -> (String, bool) {
            let band = Band::linear(Tol::witness()).expect("a band");
            let place = |at: T| match decide(Side::Lean, Margin::of(at), band).map_err(Escalation::erased) {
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
        let mut bad = std::collections::BTreeMap::new();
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
                if got != box_ { *bad.entry((box_.clone(), got.clone(), closed)).or_insert(0) += 1; } if got != box_ && closed { wrong.push(format!("{vs:?} {ms:?}: box {box_} closed {closed}, member {v:?} {m:?} {got}")); }
            }
        }
        eprintln!("{kinds:?} answered {answered} wrong {}", wrong.len());
        for w in wrong.iter().take(12) { eprintln!("{w}"); }
        eprintln!("{bad:?}");
    }
