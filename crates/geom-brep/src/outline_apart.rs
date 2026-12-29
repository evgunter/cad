//! **Whether two closed outlines in one chart bound disjoint interiors**
//! ([`interiors`]): a rule over oriented edges, straight or arcs of conics
//! ([`crate::outline`]), which knows no face, no region and no body.
//!
//! # The rule
//!
//! Two simple outlines `A` and `B`, each walked with its interior on its
//! left. Cut every edge of each where it meets the other's boundary; call
//! what is left between two cuts a *piece*. **If every piece of both
//! outlines either lies outside the other, or is shared with it and
//! walked there the opposite way, the two interiors are disjoint.**
//!
//! *Proof.* No open piece meets the other's boundary except where it lies
//! along it, so a piece is inside, outside or shared as a whole, and its
//! middle speaks for it. By the premise no piece of `∂A` has a point in
//! `int B`, and a cut is on `∂B`, so `∂A ∩ int B = ∅`; likewise
//! `∂B ∩ int A = ∅`. Suppose a point `x` is in both interiors. `int A` is
//! connected (Jordan) and misses `∂B`, so it lies in the one component of
//! the complement of `∂B` that holds `x`, which is `int B`. Likewise
//! `int B ⊆ int A`. So `A = B`, and then every piece of `∂A` is shared and
//! walked the same way, which the premise allows no piece to be. ∎
//!
//! What the proof does and does not ask:
//!
//! - **A shared piece is not required**, nor a crossing: `∂A` has a piece,
//!   and one that is outside `B` already tells the two apart.
//! - **Both outlines are read.** One outline inside the other has every
//!   piece of the outer one outside the inner, and is refused by the inner
//!   one's pieces, which are inside, or shared and walked the same way.
//! - **Convexity is not used, nor straightness**, only that each outline is a
//!   simple closed curve.
//! - **A touch at a vertex** is a cut, or an edge's own end, and no piece:
//!   where the outlines cross at it, the pieces beside it are inside.
//! - **Holes are not read.** A hole takes points away from a region, so two
//!   regions whose outlines bound disjoint interiors have disjoint
//!   interiors. The converse fails: a region standing in the other's hole
//!   reads [`Interiors::Meet`] here, of outlines and not of regions.
//! - **A pinched outline** (one that passes twice through a vertex and
//!   crosses itself nowhere) is read right too: its interior may fall into
//!   parts, and the argument holds of each part by itself.
//! - **Thickness is assumed.** An outline thinner than the band has no
//!   decided inside, and a proof that two outlines meet is of a point and
//!   says nothing of a width: a needle can meet the other and share less
//!   than the band. So a proof of meeting never answers for a pair of edges
//!   it did not read (below), and an area is somebody else's to certify.
//!
//! # How a pair of edges is placed
//!
//! By which side of each edge's line the other's ends stand
//! (`OutlineRead::Side`). Two ends decided on one side meet nothing, and that is
//! asked of either edge before anything else, so two edges far apart are
//! never asked whether they are parallel. Two whose sides are undecided meet
//! nothing either where one lies decidedly past the other's end. Both ends
//! on the line is a shared run where the two reach along it together; one
//! end on it is a touch where it stands between the edge's ends
//! (`OutlineRead::Along`).
//!
//! **A pair with an arc in it is placed by where the two meet**
//! ([`crate::outline::meet`]). A crossing is one. A touch, or an end of
//! either on the other, is a cut. Two arcs of one conic that share a run walk
//! it alike or opposite ways; walked opposite ways it is no crossing, the
//! run's ends are cuts, and a piece between two cuts is shared where its
//! middle is on the arc it runs along.
//!
//! **A pair that no reading places leaves the rule undecided**, a crossing
//! elsewhere notwithstanding, so over a box a pair that some member crosses
//! is never passed over in silence. Every pair is read, with one exception:
//! a run walked the same way ends the pass at once, as
//! [`Interiors::Alike`], since such a pair is as a rule a flush one whose
//! area its caller certifies cheaply. The pairs after it are unread, and
//! which those are turns on where the loops start, so beside a pair that no
//! reading places the outcome may be either. A caller that certifies no area
//! asks [`every_pair_placed`], and its answer then turns on no start.

use geom::StoresFoot;
use geom_core::k_stats::{decide, detached, splice, splice_superseded};
use geom_core::{Band, Decide, Escalation, Indeterminate, Line2, Margin, Point2, Sign};

use crate::curve_pair::MeetingKind;
use crate::outline::{Outline, OutlineEdge, Placed, Unplaced, on_arc};

geom_core::decisions! {
    /// Where two outlines' edges stand to each other.
    pub enum OutlineRead {
        /// An edge's end is off the other edge's line.
        ///
        /// The signed distance of the end from that line.
        Side,
        /// A point is along an edge.
        ///
        /// A distance along the edge: a point from an end or a cut, the
        /// length two edges run together, or one run's signed length.
        Along,
    }
}

/// What [`interiors`] reads of two outlines.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Interiors {
    /// The two interiors are disjoint (the module's rule).
    Disjoint {
        /// Whether the outlines meet: at a cut, a shared run or a corner.
        touching: bool,
    },
    /// The two interiors meet, every pair and piece read: an edge crosses
    /// another, or a piece's middle is inside.
    Meet,
    /// The two walk a run the same way, so the interiors meet beside it. The
    /// pairs after it are not read, and may hold one no reading places
    /// ([`every_pair_placed`]).
    Alike,
    /// Every pair is placed, and the rule's premise is decided to fail with
    /// no proof that the interiors meet: a piece runs within the band of the
    /// other outline without lying along an edge of it.
    Unproven,
}

/// Where a point stands to an outline.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Middle {
    /// Decided inside it.
    Inside,
    /// Decided outside it.
    Outside,
    /// On its boundary, within the band.
    OnBoundary,
}

/// One edge of an outline, cut where the other outline meets it.
struct Edge<T: Decide> {
    /// The outline's own two vertices.
    ends: [Point2<T>; 2],
    line: Line2<T>,
    /// The edge itself, where it is an arc: `line` is then its chord's, and
    /// is not read.
    arc: Option<OutlineEdge<T>>,
    /// Its length, for an arc one that it is no longer than.
    length: T,
    /// The cuts in order along the edge, in distances from its start, with
    /// its two ends.
    stops: Vec<T>,
    /// For each piece, between a stop and the next, whether the other
    /// outline runs along it the opposite way.
    shared: Vec<bool>,
    /// The other outline's arcs that run along this one the opposite way.
    /// Which pieces they share is asked at the pieces' middles.
    along: Vec<OutlineEdge<T>>,
}

/// Where a height along an edge stands.
#[derive(Clone, Copy)]
enum Along {
    Before,
    Stop(usize),
    After,
}

impl<T: Decide> Edge<T> {
    fn of(outline: &Outline<T>) -> Vec<Self> {
        (outline.edges())
            .map(|edge| {
                let (from, to) = (edge.from, edge.to);
                let dir = to - from;
                let length = edge.length_hi();
                Self {
                    ends: [from, to],
                    line: Line2 { origin: from, dir },
                    length,
                    stops: vec![T::zero(), length],
                    shared: vec![false],
                    along: Vec::new(),
                    arc: edge.arc.is_some().then_some(edge),
                }
            })
            .collect()
    }

    /// The point `height` metres along the edge; along an arc, at that share
    /// of its walk.
    fn at(&self, height: T) -> Point2<T> {
        match &self.arc {
            None => self.line.at(height / self.length),
            Some(arc) => arc.at(height / self.length),
        }
    }

    /// The edge as the outline has it.
    fn edge(&self) -> OutlineEdge<T> {
        self.arc.clone().unwrap_or(OutlineEdge {
            from: self.ends[0],
            to: self.ends[1],
            arc: None,
        })
    }

    /// The middle of each piece the other outline does not run along.
    fn alone(&self) -> impl Iterator<Item = T> {
        let two = T::one() + T::one();
        (self.stops.windows(2).zip(&self.shared))
            .filter(|(_, shared)| !**shared)
            .map(move |(ends, _)| (ends[0] + ends[1]) / two)
    }

    /// Whether the piece whose middle is `q` is shared with an arc that runs
    /// along this one the opposite way. That arc's ends are cuts where they
    /// are on this edge, so it holds the whole piece or none of it.
    fn shares(&self, q: Point2<T>, band: Band) -> Result<bool, Unplaced>
    where
        T: StoresFoot,
    {
        use geom_core::ladder::{Answering, Rung, climb};
        let arcs = self.along.iter().filter_map(|edge| edge.arc.as_ref());
        // Any arc that holds the middle holds the piece.
        // any-climb: pin — a_piece_one_arc_holds_is_shared_past_an_arc_in_band
        let held = climb(Answering::Any, arcs, |arc| {
            let on = on_arc(arc, q, band).map(|on| on.then_some(Ok(())));
            Rung::of_option(on, |why| Rung::refused(why, Unplaced::refusal, Err))
        });
        Ok(held.into_reading()?.transpose()?.is_some())
    }

    /// Places `height` along the edge, cutting it there where that is
    /// decided between two stops. One decided on a stop is that stop.
    fn cut(&mut self, height: T, band: Band) -> Result<Along, Indeterminate> {
        let read = |m| decide(OutlineRead::Along, Margin::of(m), band).map_err(Escalation::erased);
        match read(height)? {
            Sign::Negative => return Ok(Along::Before),
            Sign::Zero => return Ok(Along::Stop(0)),
            Sign::Positive => {}
        }
        let last = self.stops.len() - 1;
        match read(self.length - height)? {
            Sign::Negative => return Ok(Along::After),
            Sign::Zero => return Ok(Along::Stop(last)),
            Sign::Positive => {}
        }
        let mut at = last;
        for (k, &stop) in self.stops.iter().enumerate().take(last).skip(1) {
            match read(height - stop)? {
                Sign::Zero => return Ok(Along::Stop(k)),
                Sign::Negative => {
                    at = k;
                    break;
                }
                Sign::Positive => {}
            }
        }
        self.stops.insert(at, height);
        self.shared.insert(at, self.shared[at - 1]);
        Ok(Along::Stop(at))
    }

    /// Cuts the edge at the two ends of a run, `from` before `to`, and marks
    /// the pieces between them shared. The run's length is decided, so
    /// nothing asks where on it a piece lies.
    fn share(&mut self, from: T, to: T, band: Band) -> Result<(), Indeterminate> {
        let from = match self.cut(from, band)? {
            Along::Before => 0,
            Along::Stop(k) => k,
            Along::After => self.shared.len(),
        };
        let to = match self.cut(to, band)? {
            Along::Before => 0,
            Along::Stop(k) => k,
            Along::After => self.shared.len(),
        };
        self.shared[from..to.max(from)].fill(true);
        Ok(())
    }
}

/// How an edge of each outline stand to each other.
enum EdgePair {
    /// They do not meet, or meet only where a neighbour's pair says so.
    Clear,
    /// They cross between their ends.
    Cross,
    /// The second's ends both lie on the first's line.
    AlongFirst,
    /// The first's ends both lie on the second's line.
    AlongSecond,
    /// Some end of either is on the other's line: the second's ends on the
    /// first's, then the first's on the second's.
    Touch([bool; 2], [bool; 2]),
}

/// `read`, whose own undecided readings are superseded where it answers past
/// them, and stand where it does not: a pair several of whose decisions
/// settle it alone.
#[expect(
    clippy::disallowed_methods,
    reason = "reader door, a-ladder-that-answers-past-a-kept-rung-leaves-the-kept-rungs-verdicts-on-the-node: a segment pair read by several of its ends: superseded where the decided ends settle it alone, spliced where the undecided one is the answer"
)]
fn read_past<R>(read: impl FnOnce() -> Result<R, Indeterminate>) -> Result<R, Indeterminate> {
    let (out, recording) = detached(read);
    if out.is_ok() {
        splice_superseded(recording);
    } else {
        splice(recording);
    }
    out
}

fn place<T: Decide>(a: &Edge<T>, b: &Edge<T>, band: Band) -> Result<EdgePair, Indeterminate> {
    use Sign::{Negative, Positive, Zero};
    let sides = |of: &Edge<T>, to: &Edge<T>| {
        of.ends.map(|p| {
            decide(OutlineRead::Side, Margin::of(to.line.side(p)), band).map_err(Escalation::erased)
        })
    };
    let clear = |s: &[Result<Sign, Indeterminate>; 2]| {
        matches!(
            s,
            [Ok(Positive), Ok(Positive)] | [Ok(Negative), Ok(Negative)]
        )
    };
    read_past(|| {
        let second = sides(b, a);
        if clear(&second) {
            return Ok(EdgePair::Clear);
        }
        if second == [Ok(Zero), Ok(Zero)] {
            return Ok(EdgePair::AlongFirst);
        }
        let first = sides(a, b);
        if clear(&first) {
            return Ok(EdgePair::Clear);
        }
        if first == [Ok(Zero), Ok(Zero)] {
            return Ok(EdgePair::AlongSecond);
        }
        let ([b0, b1], [a0, a1]) = (second, first);
        let ends = || Ok(([b0?, b1?], [a0?, a1?]));
        let (second, first) = match ends() {
            Ok(ends) => ends,
            Err(unplaced) => {
                let gap = gap_along(a, b).max(gap_along(b, a));
                return if decide(OutlineRead::Along, Margin::of(gap), band)
                    .map_err(Escalation::erased)?
                    == Positive
                {
                    Ok(EdgePair::Clear)
                } else {
                    Err(unplaced)
                };
            }
        };
        let (second, first) = (second.map(|s| s == Zero), first.map(|s| s == Zero));
        Ok(if second == [false; 2] && first == [false; 2] {
            EdgePair::Cross
        } else {
            EdgePair::Touch(second, first)
        })
    })
}

/// How far `of` lies past the nearer end of `to`, along `to`: negative
/// where the two overlap along it.
fn gap_along<T: Decide>(of: &Edge<T>, to: &Edge<T>) -> T {
    let [h0, h1] = of.ends.map(|p| to.line.height(p));
    (T::zero() - h0.max(h1)).max(h0.min(h1) - to.length)
}

/// How an edge of each outline meet.
#[derive(Clone, Copy, PartialEq, Eq)]
enum EdgeMeet {
    /// Not at all.
    Clear,
    /// At an end of either, or over a run walked opposite ways.
    Touch,
    /// Across each other.
    Cross,
    /// Over a run walked the same way.
    Alike,
}

/// Places `other` along `on`, whose line holds both its ends, and notes the
/// run they share where they walk it opposite ways. Two edges end to end on
/// one line share a vertex, which the edges beside them meet at too.
fn run<T: Decide>(
    on: &mut Edge<T>,
    other: &mut Edge<T>,
    band: Band,
) -> Result<EdgeMeet, Indeterminate> {
    let [s0, s1] = other.ends.map(|p| on.line.height(p));
    let lap = s0.max(s1).min(on.length) - s0.min(s1).max(T::zero());
    if decide(OutlineRead::Along, Margin::of(lap), band).map_err(Escalation::erased)?
        != Sign::Positive
    {
        return Ok(EdgeMeet::Clear);
    }
    if decide(OutlineRead::Along, Margin::of(s1 - s0), band).map_err(Escalation::erased)?
        != Sign::Negative
    {
        return Ok(EdgeMeet::Alike);
    }
    // Walked opposite ways, so `on`'s start is the far one along `other`.
    let [near, far] = on.ends.map(|p| other.line.height(p));
    on.share(s1, s0, band)?;
    other.share(far, near, band)?;
    Ok(EdgeMeet::Touch)
}

/// Places one edge of each outline and cuts them where they meet.
fn pair<T: StoresFoot>(a: &mut Edge<T>, b: &mut Edge<T>, band: Band) -> Result<EdgeMeet, Unplaced> {
    if a.arc.is_none() && b.arc.is_none() {
        return Ok(straight_pair(a, b, band)?);
    }
    let (ea, eb) = (a.edge(), b.edge());
    let met = crate::outline::meet(&ea, &eb, band)?;
    if met.shares_a_run()
        && let Some(sense) = met.shared
    {
        if crate::outline::walked_alike((&ea, &eb), sense) {
            return Ok(EdgeMeet::Alike);
        }
        a.along.push(eb.clone());
        b.along.push(ea.clone());
    }
    let mut out = EdgeMeet::Clear;
    for m in met.points.iter().chain(&met.beside) {
        match m.kind {
            MeetingKind::Crossing => return Ok(EdgeMeet::Cross),
            MeetingKind::Undecided => return Err(Unplaced::InBand),
            MeetingKind::Touch { .. } | MeetingKind::AtEnd | MeetingKind::Along => {}
        }
        out = EdgeMeet::Touch;
        let (on_a, on_b) = crate::outline::places((&ea, &eb), (m.on_a, m.on_b));
        for (edge, place) in [(&mut *a, on_a), (&mut *b, on_b)] {
            // An end it is at is a stop already.
            if let Placed::On(s) = place {
                // question-mark: not-a-search — every cut is needed.
                edge.cut(s * edge.length, band)?;
            }
        }
    }
    Ok(out)
}

/// [`pair`] of two straight edges.
fn straight_pair<T: Decide>(
    a: &mut Edge<T>,
    b: &mut Edge<T>,
    band: Band,
) -> Result<EdgeMeet, Indeterminate> {
    let (second, first) = match place(a, b, band)? {
        EdgePair::Clear => return Ok(EdgeMeet::Clear),
        EdgePair::Cross => return Ok(EdgeMeet::Cross),
        EdgePair::AlongFirst => return run(a, b, band),
        EdgePair::AlongSecond => return run(b, a, band),
        EdgePair::Touch(second, first) => (second, first),
    };
    let mut met = EdgeMeet::Clear;
    let on = |edge: &mut Edge<T>, p: Point2<T>| {
        let at = edge.cut(edge.line.height(p), band)?;
        Ok(matches!(at, Along::Stop(_)))
    };
    for (p, _) in b.ends.into_iter().zip(second).filter(|&(_, zero)| zero) {
        if on(a, p)? {
            met = EdgeMeet::Touch;
        }
    }
    for (p, _) in a.ends.into_iter().zip(first).filter(|&(_, zero)| zero) {
        if on(b, p)? {
            met = EdgeMeet::Touch;
        }
    }
    Ok(met)
}

/// **Whether some reading places every edge of `a` against every edge of
/// `b`**: what [`interiors`] leaves unread where it answers
/// [`Interiors::Alike`].
///
/// # Errors
///
/// The first pair none places.
pub fn every_pair_placed<T: StoresFoot>(
    a: &Outline<T>,
    b: &Outline<T>,
    band: Band,
) -> Result<(), Unplaced> {
    let (mut of_a, mut of_b) = (Edge::of(a), Edge::of(b));
    for ea in &mut of_a {
        for eb in &mut of_b {
            pair(ea, eb, band)?;
        }
    }
    Ok(())
}

/// **Whether the interiors of two simple outlines, each walked with its
/// interior on its left, are disjoint** (module docs). `middle` places a
/// point against an outline, and `undecided` says a reading of this
/// module's own in the caller's type.
///
/// # Errors
///
/// The first pair or piece no reading places.
pub fn interiors<T: StoresFoot, E>(
    (a, b): (&Outline<T>, &Outline<T>),
    middle: impl Fn(&Outline<T>, Point2<T>) -> Result<Middle, E>,
    undecided: impl Fn(Unplaced) -> E,
    band: Band,
) -> Result<Interiors, E> {
    let (mut of_a, mut of_b) = (Edge::of(a), Edge::of(b));
    let (mut touching, mut crossed) = (false, false);
    for ea in &mut of_a {
        for eb in &mut of_b {
            // question-mark: not-a-search — every pair must be placed.
            match pair(ea, eb, band).map_err(&undecided)? {
                EdgeMeet::Clear => {}
                EdgeMeet::Touch => touching = true,
                EdgeMeet::Cross => crossed = true,
                EdgeMeet::Alike => return Ok(Interiors::Alike),
            }
        }
    }
    if crossed {
        return Ok(Interiors::Meet);
    }
    let (mut inside, mut along) = (false, false);
    for (edges, other) in [(&of_a, b), (&of_b, a)] {
        for edge in edges {
            for height in edge.alone() {
                let q = edge.at(height);
                match middle(other, q)? {
                    Middle::Outside => {}
                    Middle::Inside => inside = true,
                    Middle::OnBoundary => {
                        along |= !edge.shares(q, band).map_err(&undecided)?;
                    }
                }
            }
        }
    }
    Ok(if inside {
        Interiors::Meet
    } else if along {
        Interiors::Unproven
    } else {
        Interiors::Disjoint { touching }
    })
}

#[cfg(test)]
#[allow(clippy::unwrap_used, clippy::expect_used, clippy::panic)]
mod tests {
    use super::*;
    use geom_core::Tol;

    /// **An arc that holds a piece answers past one the piece is in band
    /// of.** Red under a loop that refuses at the first.
    #[test]
    fn a_piece_one_arc_holds_is_shared_past_an_arc_in_band() {
        use crate::curve_pair::Span;
        use crate::outline::OutlineArc;
        use core::f64::consts::PI;
        let band = Band::linear(Tol::witness()).unwrap();
        let world = geom::Frame::of_motion(&geom_core::RigidMotion::world());
        let half = |r: f64| {
            let size = geom_core::Size::new(r).unwrap();
            let circle = geom::Curve3::Circle(geom::Circle::new(world, size));
            let arc = OutlineArc::charted(world, &Span::new(&circle, (0.0, PI)), true);
            let arc = arc.unwrap().unwrap();
            let ends = [arc.at(0.0), arc.at(1.0)];
            Outline::new(ends.to_vec(), vec![Some(arc), None])
        };
        let near = 0.5 * (band.zero() + band.escalate());
        let (first, second) = (half(0.5 + near).edge(0), half(0.5).edge(0));
        let q = second.at(0.5);
        let mut edge = Edge::of(&half(0.5)).remove(0);
        edge.along = vec![first.clone()];
        assert!(matches!(edge.shares(q, band), Err(Unplaced::Margin(_))));
        edge.along = vec![first, second];
        assert_eq!(edge.shares(q, band), Ok(true));
    }

    /// The rule over two polygons, a margin its only refusal.
    fn interiors(
        (a, b): (&[Point2<f64>], &[Point2<f64>]),
        middle: impl Fn(&[Point2<f64>], Point2<f64>) -> Result<Middle, Indeterminate>,
        band: Band,
    ) -> Result<Interiors, Indeterminate> {
        let (a, b) = (Outline::straight(a.to_vec()), Outline::straight(b.to_vec()));
        super::interiors((&a, &b), |o, q| middle(o.corners(), q), margin, band)
    }

    fn every_pair_placed(
        a: &[Point2<f64>],
        b: &[Point2<f64>],
        band: Band,
    ) -> Result<(), Indeterminate> {
        let (a, b) = (Outline::straight(a.to_vec()), Outline::straight(b.to_vec()));
        super::every_pair_placed(&a, &b, band).map_err(margin)
    }

    fn margin(why: Unplaced) -> Indeterminate {
        match why {
            Unplaced::Margin(diag) => diag,
            other => panic!("two straight edges refuse on a margin: {other:?}"),
        }
    }

    /// Crossing parity off a point the rows keep clear of every edge's ends.
    fn middle(outline: &[Point2<f64>], q: Point2<f64>) -> Result<Middle, Indeterminate> {
        let n = outline.len();
        let crossed = (0..n).filter(|&i| {
            let (p, r) = (outline[i], outline[(i + 1) % n]);
            (p.y > q.y) != (r.y > q.y) && q.x < p.x + (q.y - p.y) * (r.x - p.x) / (r.y - p.y)
        });
        Ok(if crossed.count() % 2 == 0 {
            Middle::Outside
        } else {
            Middle::Inside
        })
    }

    const SQUARE: [(f64, f64); 4] = [(0.0, 0.0), (4.0, 0.0), (4.0, 4.0), (0.0, 4.0)];
    /// A square with a notch in its top, from `x = 1` to `x = 3`, two deep.
    const NOTCHED: [(f64, f64); 8] = [
        (0.0, 0.0),
        (4.0, 0.0),
        (4.0, 4.0),
        (3.0, 4.0),
        (3.0, 2.0),
        (1.0, 2.0),
        (1.0, 4.0),
        (0.0, 4.0),
    ];

    /// The rule's cases, each read from every corner of either outline and
    /// in either order: the module doc's list, one row a clause.
    #[test]
    fn the_rule_reads_each_way_two_outlines_stand() {
        use Interiors::Alike;
        const MEET: Interiors = Interiors::Meet;
        const CLEAR: Interiors = Interiors::Disjoint { touching: false };
        const TOUCHING: Interiors = Interiors::Disjoint { touching: true };
        type Outline = &'static [(f64, f64)];
        let cases: [(&str, Outline, Outline, Interiors); 15] = [
            (
                "clear of each other",
                &SQUARE,
                &[(5.0, 0.0), (6.0, 0.0), (6.0, 1.0)],
                CLEAR,
            ),
            (
                "a shared run",
                &SQUARE,
                &[(4.0, 1.0), (6.0, 1.0), (6.0, 7.0), (4.0, 7.0)],
                TOUCHING,
            ),
            (
                "one vertex on a vertex",
                &SQUARE,
                &[(4.0, 4.0), (6.0, 4.0), (6.0, 6.0)],
                TOUCHING,
            ),
            (
                "one vertex on an edge",
                &SQUARE,
                &[(4.0, 2.0), (6.0, 1.0), (6.0, 3.0)],
                TOUCHING,
            ),
            (
                "a shared run, pinched against from its own side",
                &SQUARE,
                &[
                    (4.0, 0.0),
                    (8.0, 0.0),
                    (8.0, 1.0),
                    (4.0, 2.0),
                    (8.0, 3.0),
                    (8.0, 4.0),
                    (4.0, 4.0),
                ],
                TOUCHING,
            ),
            (
                "filling a notch, three runs",
                &NOTCHED,
                &[(1.0, 2.0), (3.0, 2.0), (3.0, 4.0), (1.0, 4.0)],
                TOUCHING,
            ),
            (
                "over a notch, two runs apart",
                &NOTCHED,
                &[(0.0, 4.0), (4.0, 4.0), (4.0, 5.0), (0.0, 5.0)],
                TOUCHING,
            ),
            ("one outline twice", &SQUARE, &SQUARE, Alike),
            (
                "inside, clear",
                &SQUARE,
                &[(1.0, 1.0), (2.0, 1.0), (2.0, 2.0)],
                MEET,
            ),
            (
                "inside, along two edges the same way",
                &SQUARE,
                &[(0.0, 0.0), (4.0, 0.0), (0.0, 4.0)],
                Alike,
            ),
            (
                "inside, every vertex on an edge",
                &SQUARE,
                &[(2.0, 0.0), (4.0, 2.0), (2.0, 4.0), (0.0, 2.0)],
                MEET,
            ),
            (
                "crossing",
                &SQUARE,
                &[(3.0, 1.0), (6.0, 1.0), (6.0, 3.0), (3.0, 3.0)],
                MEET,
            ),
            (
                "crossing through two vertices",
                &SQUARE,
                &[(0.0, 0.0), (6.0, 6.0), (0.0, 6.0)],
                Alike,
            ),
            (
                "a shared run, and a lap past it",
                &NOTCHED,
                &[(1.0, 2.0), (3.5, 2.0), (3.5, 5.0), (1.0, 5.0)],
                MEET,
            ),
            (
                "a notch's floor touched and its wall crossed at a vertex",
                &NOTCHED,
                &[(1.0, 2.0), (3.0, 2.0), (4.0, 4.0), (1.0, 4.0)],
                Alike,
            ),
        ];
        let band = Band::linear(Tol::witness()).unwrap();
        for (what, a, b, want) in cases {
            for i in 0..a.len() {
                for j in 0..b.len() {
                    let from = |o: &[(f64, f64)], k: usize| -> Vec<Point2<f64>> {
                        let mut o = points(o);
                        o.rotate_left(k);
                        o
                    };
                    let (a, b) = (from(a, i), from(b, j));
                    for (x, y) in [(&a, &b), (&b, &a)] {
                        assert_eq!(
                            interiors((x, y), middle, band),
                            Ok(want),
                            "{what}: {i}, {j}"
                        );
                    }
                }
            }
        }
    }

    fn points(corners: &[(f64, f64)]) -> Vec<Point2<f64>> {
        corners.iter().map(|&(x, y)| Point2::new(x, y)).collect()
    }

    /// An end in band of the other's line leaves the pair undecided,
    /// whatever its neighbours read, a crossing included, and one beside a
    /// far edge does not.
    #[test]
    fn a_pair_no_reading_places_leaves_the_rule_undecided() {
        let band = Band::linear(Tol::witness()).unwrap();
        let near = 3.0 * band.zero();
        let square = points(&SQUARE);
        let read = |b: &[(f64, f64)]| {
            let b = points(b);
            [(&square, &b), (&b, &square)].map(|(x, y)| interiors((x, y), middle, band))
        };
        let beside = [(4.0 - near, 1.0), (6.0, 1.0), (6.0, 3.0), (4.0 - near, 3.0)];
        // Its foot in band of the square's left side, its arm across the right.
        let crossing = [(near, 1.0), (6.0, 2.0), (6.0, 3.0), (near, 3.0)];
        for said in [read(&beside), read(&crossing)].into_iter().flatten() {
            assert!(said.is_err(), "{said:?}");
        }
        // In band of the square's floor and a length past it: a floor beyond
        // its end, and a ceiling, walked the other way, past either end.
        let far = [
            [(5.0, near), (6.0, near), (6.0, 3.0), (5.0, 3.0)],
            [(5.0, -3.0), (6.0, -3.0), (6.0, near), (5.0, near)],
            [(-2.0, -3.0), (-1.0, -3.0), (-1.0, near), (-2.0, near)],
        ];
        for block in far {
            let clear = Ok(Interiors::Disjoint { touching: false });
            assert_eq!(read(&block), [clear; 2], "{block:?}");
        }
    }

    /// **A run walked the same way is said before the rest is read, and the
    /// rest is there to ask**: a side in band after it is found by
    /// [`every_pair_placed`]. Red where a run walked alike is read as a
    /// touch.
    #[test]
    fn a_run_walked_alike_owes_the_pairs_after_it() {
        let band = Band::linear(Tol::witness()).unwrap();
        let near = 3.0 * band.zero();
        let square = points(&SQUARE);
        for (left, placed) in [(near, false), (1.0, true)] {
            let lapping = points(&[(left, 0.0), (6.0, 0.0), (6.0, 1.0), (left, 1.0)]);
            let said = interiors((&square, &lapping), middle, band);
            assert_eq!(said, Ok(Interiors::Alike));
            let rest = every_pair_placed(&square, &lapping, band);
            assert_eq!(rest.is_ok(), placed, "{rest:?}");
        }
    }

    /// **Every piece is read**: one left undecided is the refusal though a
    /// later one is inside, one within the band of the other's boundary
    /// proves nothing, and one inside is a proof past it.
    #[test]
    fn a_piece_is_read_whatever_the_others_said() {
        let band = Band::linear(Tol::witness()).unwrap();
        let square = points(&SQUARE);
        let clear: Vec<_> = square.iter().map(|p| Point2::new(p.x + 9.0, p.y)).collect();
        let undecided = decide(OutlineRead::Side, Margin::of(3.0 * band.zero()), band)
            .unwrap_err()
            .erased();
        let read = |said: &[Result<Middle, Indeterminate>]| {
            let asked = core::cell::Cell::new(0);
            let middle = |_: &[Point2<f64>], _: Point2<f64>| {
                asked.set(asked.get() + 1);
                said.get(asked.get() - 1)
                    .copied()
                    .unwrap_or(Ok(Middle::Outside))
            };
            interiors((&square, &clear), middle, band)
        };
        use Middle::{Inside, OnBoundary};
        assert_eq!(read(&[Ok(Inside), Err(undecided)]), Err(undecided));
        assert_eq!(read(&[Err(undecided), Ok(Inside)]), Err(undecided));
        assert_eq!(read(&[Ok(OnBoundary)]), Ok(Interiors::Unproven));
        let meet = Ok(Interiors::Meet);
        assert_eq!(read(&[Ok(OnBoundary), Ok(Inside)]), meet);
        assert_eq!(read(&[]), Ok(Interiors::Disjoint { touching: false }));
    }

    /// **A run decided longer than the band is shared whole**, however close
    /// its middle stands to its ends.
    #[test]
    fn a_short_run_asks_nothing_at_its_middle() {
        let band = Band::linear(Tol::witness()).unwrap();
        let square = points(&SQUARE);
        for k in [11.0, 15.0, 19.0, 21.0] {
            let y = 4.0 - k * band.zero();
            let block = points(&[(4.0, y), (6.0, y), (6.0, 7.0), (4.0, 7.0)]);
            for (x, z) in [(&square, &block), (&block, &square)] {
                let said = interiors((x, z), middle, band);
                assert_eq!(said, Ok(Interiors::Disjoint { touching: true }), "{k}");
            }
        }
    }

    /// **An end in line with an edge and past it is no touch**: two long
    /// slabs half a length apart, the second leaning off the first's line by
    /// less than the band where they come nearest and by more at its far
    /// end, so neither is wholly on one side of the other.
    #[test]
    fn an_end_past_the_edge_it_is_in_line_with_is_no_touch() {
        let band = Band::linear(Tol::witness()).unwrap();
        let lean = 12.0 * band.zero();
        let first = points(&[(-200.0, 0.0), (1.0, 0.0), (1.0, 1.0), (-200.0, 1.0)]);
        let second = points(&[(1.5, 0.0), (101.5, lean), (101.5, 1.0 + lean), (1.5, 1.0)]);
        for (x, y) in [(&first, &second), (&second, &first)] {
            let said = interiors((x, y), middle, band);
            assert_eq!(said, Ok(Interiors::Disjoint { touching: false }));
        }
    }
}
