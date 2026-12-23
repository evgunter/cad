//! **Whether two closed outlines in one chart bound disjoint interiors**
//! ([`interiors`]): a rule over oriented segments, which knows no face, no
//! region and no body.
//!
//! # The rule
//!
//! Two simple polygons `A` and `B`, each walked with its interior on its
//! left. Cut every edge of each where it meets the other's boundary; call
//! what is left between two cuts a *piece*. **If every piece of both
//! outlines either lies outside the other polygon, or is shared with it and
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
//! - **Both outlines are read.** One polygon inside the other has every
//!   piece of the outer one outside the inner, and is refused by the inner
//!   one's pieces, which are inside, or shared and walked the same way.
//! - **Convexity is not used**, only that each outline is simple.
//! - **A touch at a vertex** is a cut, or an edge's own end, and no piece:
//!   where the outlines cross at it, the pieces beside it are inside.
//! - **Holes are not read.** A hole takes points away from a region, so two
//!   regions whose outlines bound disjoint interiors have disjoint
//!   interiors. The converse fails: a region standing in the other's hole
//!   is [`Interiors::Unproven`] here.
//!
//! # How a pair of edges is placed
//!
//! By which side of each edge's line the other's ends stand
//! (`outline_side`). Two ends decided on one side meet nothing, and that is
//! asked of either edge before anything else, so two edges far apart are
//! never asked whether they are parallel. Two whose sides are undecided meet
//! nothing either where one lies decidedly past the other's end. Both ends on the line is a shared
//! run where the two reach along it together; one end on it is a touch
//! where it stands between the edge's ends (`outline_along`).
//!
//! **Every pair is read**, up to one that proves the interiors meet: a
//! crossing, or a run walked the same way. Without one, a pair no reading
//! places ends the rule undecided, whatever the others said. So what is
//! answered does not turn on where a loop starts or which outline is named
//! first, and over a box a pair that some member crosses is never passed
//! over in silence.

use geom_core::k_stats::{decide, detached, splice, splice_superseded};
use geom_core::{Band, Decide, Indeterminate, Line2, Margin, Point2, Sign};

/// The signed distance of an edge's end from the other edge's line.
const SIDE: &str = "outline_side";
/// A distance along an edge: a point from an end, the length two edges run
/// together, one run's signed length, or two cuts apart.
const ALONG: &str = "outline_along";

/// What [`interiors`] reads of two outlines.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(crate) enum Interiors {
    /// The two interiors are disjoint (the module's rule).
    Apart {
        /// Whether the outlines meet: at a cut, a shared run or a corner.
        touching: bool,
    },
    /// The rule's premise is decided to fail: an edge crosses, a run is
    /// walked the same way, or a piece's middle is not outside.
    Unproven,
}

/// One edge: its line, its length, and where the other outline cuts it or
/// runs along it, in distances from its start.
struct Edge<T: Decide> {
    /// The outline's own two vertices.
    ends: [Point2<T>; 2],
    line: Line2<T>,
    length: T,
    cuts: Vec<T>,
    runs: Vec<(T, T)>,
}

impl<T: Decide> Edge<T> {
    fn of(outline: &[Point2<T>]) -> Vec<Self> {
        (0..outline.len())
            .map(|i| {
                let (from, to) = (outline[i], outline[(i + 1) % outline.len()]);
                let dir = to - from;
                Self {
                    ends: [from, to],
                    line: Line2 { origin: from, dir },
                    length: dir.norm(),
                    cuts: Vec::new(),
                    runs: Vec::new(),
                }
            })
            .collect()
    }

    /// The point `height` metres along the edge.
    fn at(&self, height: T) -> Point2<T> {
        self.line.at(height / self.length)
    }

    /// Cuts the edge at `height`, kept in order along it. One decided on a
    /// cut already there is that cut.
    fn cut(&mut self, height: T, band: Band) -> Result<(), Indeterminate> {
        let mut at = self.cuts.len();
        for (k, &c) in self.cuts.iter().enumerate() {
            match decide(ALONG, Margin::of(height - c), band)? {
                Sign::Zero => return Ok(()),
                Sign::Negative => {
                    at = k;
                    break;
                }
                Sign::Positive => {}
            }
        }
        self.cuts.insert(at, height);
        Ok(())
    }

    /// Cuts the edge at `height` where that is decided between its ends, and
    /// says whether it is on the edge, its ends included. A height decided
    /// past one end is not, whatever the other reads.
    fn cut_within(&mut self, height: T, band: Band) -> Result<bool, Indeterminate> {
        let held = within([height, self.length - height], band)?;
        if held == Some(Sign::Positive) {
            self.cut(height, band)?;
        }
        Ok(held.is_some())
    }

    /// Whether some run holds the point `height` along the edge.
    fn shared(&self, height: T, band: Band) -> Result<bool, Indeterminate> {
        for &(from, to) in &self.runs {
            if within([height - from, to - height], band)? == Some(Sign::Positive) {
                return Ok(true);
            }
        }
        Ok(false)
    }
}

/// **`read`, whose own undecided readings are superseded where it answers
/// past them, and stand where it does not**: for a reading several of whose
/// decisions settle it alone.
#[expect(
    clippy::disallowed_methods,
    reason = "reader door, a-ladder-that-answers-past-a-kept-rung-leaves-the-kept-rungs-verdicts-on-the-node: a segment pair read by several of its ends: superseded where the decided ends settle it alone, spliced where the undecided one is the answer"
)]
pub(crate) fn settled<R>(
    read: impl FnOnce() -> Result<R, Indeterminate>,
) -> Result<R, Indeterminate> {
    let (out, recording) = detached(read);
    if out.is_ok() {
        splice_superseded(recording);
    } else {
        splice(recording);
    }
    out
}

/// Where a point stands on a span, by its distances from the two ends:
/// `Positive` between them, `Zero` at one, `None` past one, whatever the
/// other reads.
fn within<T: Decide>(ends: [T; 2], band: Band) -> Result<Option<Sign>, Indeterminate> {
    settled(|| {
        let ends = ends.map(|m| decide(ALONG, Margin::of(m), band));
        if ends.contains(&Ok(Sign::Negative)) {
            return Ok(None);
        }
        let [from, to] = ends;
        Ok(Some(from?.min(to?)))
    })
}

/// How an edge of each outline stand to each other.
enum Placed {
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

fn place<T: Decide>(a: &Edge<T>, b: &Edge<T>, band: Band) -> Result<Placed, Indeterminate> {
    use Sign::{Negative, Positive, Zero};
    let sides = |of: &Edge<T>, to: &Edge<T>| {
        of.ends
            .map(|p| decide(SIDE, Margin::of(to.line.side(p)), band))
    };
    let clear = |s: &[Result<Sign, Indeterminate>; 2]| {
        matches!(
            s,
            [Ok(Positive), Ok(Positive)] | [Ok(Negative), Ok(Negative)]
        )
    };
    settled(|| {
        let second = sides(b, a);
        if clear(&second) {
            return Ok(Placed::Clear);
        }
        if second == [Ok(Zero), Ok(Zero)] {
            return Ok(Placed::AlongFirst);
        }
        let first = sides(a, b);
        if clear(&first) {
            return Ok(Placed::Clear);
        }
        if first == [Ok(Zero), Ok(Zero)] {
            return Ok(Placed::AlongSecond);
        }
        if [second, first].iter().flatten().any(Result::is_err)
            && (beyond(a, b, band) || beyond(b, a, band))
        {
            return Ok(Placed::Clear);
        }
        let ([b0, b1], [a0, a1]) = (second, first);
        let (second, first) = ([b0? == Zero, b1? == Zero], [a0? == Zero, a1? == Zero]);
        Ok(if second == [false; 2] && first == [false; 2] {
            Placed::Cross
        } else {
            Placed::Touch(second, first)
        })
    })
}

/// Whether `of` lies decidedly past one end of `to`, measured along `to`.
fn beyond<T: Decide>(of: &Edge<T>, to: &Edge<T>, band: Band) -> bool {
    let heights = of.ends.map(|p| to.line.height(p));
    let past = |over: [T; 2]| {
        over.into_iter()
            .all(|m| decide(ALONG, Margin::of(m), band) == Ok(Sign::Positive))
    };
    past(heights.map(|h| T::zero() - h)) || past(heights.map(|h| h - to.length))
}

/// How an edge of each outline meet.
enum Along {
    /// Not at all.
    Clear,
    /// At an end of either.
    Corner,
    /// Over a shared run, walked opposite ways.
    Opposed,
    /// Over a shared run, walked the same way, or across each other.
    Alike,
}

/// Places `other` along `on`, whose line holds both its ends, and notes the
/// run they share where they walk it opposite ways.
fn run<T: Decide>(
    on: &mut Edge<T>,
    other: &mut Edge<T>,
    band: Band,
) -> Result<Along, Indeterminate> {
    let [s0, s1] = other.ends.map(|p| on.line.height(p));
    let zero = T::zero();
    let (from, to) = (s0.min(s1).max(zero), s0.max(s1).min(on.length));
    match decide(ALONG, Margin::of(to - from), band)? {
        Sign::Negative => return Ok(Along::Clear),
        Sign::Zero => return Ok(Along::Corner),
        Sign::Positive => {}
    }
    if decide(ALONG, Margin::of(s1 - s0), band)? != Sign::Negative {
        return Ok(Along::Alike);
    }
    // Walked opposite ways, so `on`'s start is the far one along `other`.
    let [near, far] = on.ends.map(|p| other.line.height(p));
    on.cut_within(s1, band)?;
    on.cut_within(s0, band)?;
    other.cut_within(far, band)?;
    other.cut_within(near, band)?;
    on.runs.push((from, to));
    other.runs.push((far.max(zero), near.min(other.length)));
    Ok(Along::Opposed)
}

/// What every pair of the two outlines' edges reads.
enum Meetings {
    /// A pair crosses, or walks a shared run the same way: the interiors
    /// meet beside it.
    Proven,
    /// Every pair is placed, none so; the cuts and runs are noted.
    Decided { touching: bool },
}

/// Places every pair of edges, cutting each where they meet. A pair that
/// proves the interiors meet answers past any no reading places; without
/// one, the first of those is the refusal.
fn meetings<T: Decide>(
    of_a: &mut [Edge<T>],
    of_b: &mut [Edge<T>],
    band: Band,
) -> Result<Meetings, Indeterminate> {
    let (mut touching, mut unplaced) = (false, None);
    for ea in of_a {
        for eb in of_b.iter_mut() {
            match pair(ea, eb, band) {
                Ok(Along::Clear) => {}
                Ok(Along::Corner | Along::Opposed) => touching = true,
                Ok(Along::Alike) => return Ok(Meetings::Proven),
                Err(diag) => unplaced = unplaced.or(Some(diag)),
            }
        }
    }
    unplaced.map_or(Ok(Meetings::Decided { touching }), Err)
}

/// Places one edge of each outline and cuts them where they meet. A
/// crossing puts one interior on the other's side as a run walked alike
/// does.
fn pair<T: Decide>(a: &mut Edge<T>, b: &mut Edge<T>, band: Band) -> Result<Along, Indeterminate> {
    let (second, first) = match place(a, b, band)? {
        Placed::Clear => return Ok(Along::Clear),
        Placed::Cross => return Ok(Along::Alike),
        Placed::AlongFirst => return run(a, b, band),
        Placed::AlongSecond => return run(b, a, band),
        Placed::Touch(second, first) => (second, first),
    };
    let mut touching = false;
    for (p, _) in b.ends.into_iter().zip(second).filter(|&(_, on)| on) {
        touching |= a.cut_within(a.line.height(p), band)?;
    }
    for (p, _) in a.ends.into_iter().zip(first).filter(|&(_, on)| on) {
        touching |= b.cut_within(b.line.height(p), band)?;
    }
    Ok(if touching {
        Along::Corner
    } else {
        Along::Clear
    })
}

/// **Whether the interiors of two simple outlines, each walked with its
/// interior on its left, are decided disjoint** (module docs). `outside`
/// reads a point decided outside the outline it is given.
///
/// # Errors
///
/// The first pair, cut or piece no reading decides, as `E`.
pub(crate) fn interiors<T: Decide, E: From<Indeterminate>>(
    (a, b): (&[Point2<T>], &[Point2<T>]),
    outside: impl Fn(&[Point2<T>], Point2<T>) -> Result<bool, E>,
    band: Band,
) -> Result<Interiors, E> {
    let (mut of_a, mut of_b) = (Edge::of(a), Edge::of(b));
    let met = settled(|| meetings(&mut of_a, &mut of_b, band))?;
    let Meetings::Decided { touching } = met else {
        return Ok(Interiors::Unproven);
    };
    for (edges, other) in [(&of_a, b), (&of_b, a)] {
        for edge in edges {
            let ends = core::iter::once(T::zero())
                .chain(edge.cuts.iter().copied())
                .chain([edge.length]);
            for (from, to) in ends.clone().zip(ends.skip(1)) {
                let middle = (from + to) / (T::one() + T::one());
                if !edge.shared(middle, band)? && !outside(other, edge.at(middle))? {
                    return Ok(Interiors::Unproven);
                }
            }
        }
    }
    Ok(Interiors::Apart { touching })
}

#[cfg(test)]
#[allow(clippy::unwrap_used, clippy::expect_used, clippy::panic)]
mod tests {
    use super::*;
    use geom_core::Tol;

    /// Crossing parity off a point the rows keep clear of every edge's ends.
    fn outside(outline: &[Point2<f64>], q: Point2<f64>) -> Result<bool, Indeterminate> {
        let n = outline.len();
        let crossed = (0..n).filter(|&i| {
            let (p, r) = (outline[i], outline[(i + 1) % n]);
            (p.y > q.y) != (r.y > q.y) && q.x < p.x + (q.y - p.y) * (r.x - p.x) / (r.y - p.y)
        });
        Ok(crossed.count() % 2 == 0)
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
        use Interiors::Unproven;
        const CLEAR: Interiors = Interiors::Apart { touching: false };
        const TOUCHING: Interiors = Interiors::Apart { touching: true };
        type Outline = &'static [(f64, f64)];
        let cases: [(&str, Outline, Outline, Interiors); 14] = [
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
            ("one outline twice", &SQUARE, &SQUARE, Unproven),
            (
                "inside, clear",
                &SQUARE,
                &[(1.0, 1.0), (2.0, 1.0), (2.0, 2.0)],
                Unproven,
            ),
            (
                "inside, along two edges the same way",
                &SQUARE,
                &[(0.0, 0.0), (4.0, 0.0), (0.0, 4.0)],
                Unproven,
            ),
            (
                "inside, every vertex on an edge",
                &SQUARE,
                &[(2.0, 0.0), (4.0, 2.0), (2.0, 4.0), (0.0, 2.0)],
                Unproven,
            ),
            (
                "crossing",
                &SQUARE,
                &[(3.0, 1.0), (6.0, 1.0), (6.0, 3.0), (3.0, 3.0)],
                Unproven,
            ),
            (
                "crossing through two vertices",
                &SQUARE,
                &[(0.0, 0.0), (6.0, 6.0), (0.0, 6.0)],
                Unproven,
            ),
            (
                "a shared run, and a lap past it",
                &NOTCHED,
                &[(1.0, 2.0), (3.5, 2.0), (3.5, 5.0), (1.0, 5.0)],
                Unproven,
            ),
            (
                "a notch's floor touched and its wall crossed at a vertex",
                &NOTCHED,
                &[(1.0, 2.0), (3.0, 2.0), (4.0, 4.0), (1.0, 4.0)],
                Unproven,
            ),
        ];
        let band = Band::linear(Tol::witness()).unwrap();
        for (what, a, b, want) in cases {
            for i in 0..a.len() {
                for j in 0..b.len() {
                    let from = |o: &[(f64, f64)], k: usize| -> Vec<Point2<f64>> {
                        let mut o: Vec<_> = o.iter().map(|&(x, y)| Point2::new(x, y)).collect();
                        o.rotate_left(k);
                        o
                    };
                    let (a, b) = (from(a, i), from(b, j));
                    for (x, y) in [(&a, &b), (&b, &a)] {
                        assert_eq!(
                            interiors((x, y), outside, band),
                            Ok(want),
                            "{what}: {i}, {j}"
                        );
                    }
                }
            }
        }
    }

    /// An end in band of the other's line leaves the pair undecided,
    /// whatever its neighbours read, and one beside a far edge does not.
    #[test]
    fn a_pair_no_reading_places_ends_the_rule_undecided() {
        let band = Band::linear(Tol::witness()).unwrap();
        let near = 3.0 * band.zero();
        let square: Vec<_> = SQUARE.iter().map(|&(x, y)| Point2::new(x, y)).collect();
        let block = |x0: f64, y0: f64| {
            [(x0, y0), (6.0, y0), (6.0, 3.0), (x0, 3.0)].map(|(x, y)| Point2::new(x, y))
        };
        assert!(interiors((&square, &block(4.0 - near, 1.0)), outside, band).is_err());
        // A run walked the same way proves the interiors meet, past a side in
        // band of the square's read before it.
        let lapping = [(near, 1.0), (near, 0.0), (6.0, 0.0), (6.0, 1.0)];
        let lapping = lapping.map(|(x, y)| Point2::new(x, y));
        for (x, y) in [(&square[..], &lapping[..]), (&lapping, &square)] {
            assert_eq!(interiors((x, y), outside, band), Ok(Interiors::Unproven));
        }
        // The block's floor is in band of the square's, a length away.
        let apart = interiors((&square, &block(5.0, near)), outside, band);
        assert_eq!(apart, Ok(Interiors::Apart { touching: false }));
    }
}
