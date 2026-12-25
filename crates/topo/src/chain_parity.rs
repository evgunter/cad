//! **A point against a closed chain of chart pieces, by ray parity**
//! ([`ray_parity_as`]): the one loop both readers that place a point
//! past the band of a loop in a face's chart run, the ring door's on an
//! analytic chart (`crate::pcurves`' `Outer::side`) and the spline trim's
//! ([`crate::spline_trim`]), each over pieces of its own family
//! ([`ChainPiece`]). The embedding question's sphere reader places a
//! station that lies within the band of the loop, by its enclosures'
//! order alone, which this loop reads as near, so it has its own
//! (`crate::injective`'s `SphereChain::winding`, whose docs say why).

use geom_core::k_stats::{
    AttemptEnd, Detached, Ended, Unanswered, detached, read_in_turn, splice, splice_superseded,
};
use geom_core::predicate::Band;
use geom_core::work::{Allowed, Cap, Counted, RanOut};
use geom_core::{Decide, Indeterminate, InfSpeed, Margin, Real, Sign};

use crate::validate::decide;

/// How many times a piece of a chain is halved before a point it
/// is not clear of reads near it. **A cap**, asked after the floor
/// ([`never_clear`]): a piece halved so often is shorter than the band
/// unless its whole is some `2⁵²` bands long.
// work-bound: construction — a spline face reads its point at the foot of another cell; a ring's placement refuses, with the token of the halvings
pub(crate) const PIECE_DEPTH: usize = 52;

/// What [`PIECE_DEPTH`] counts.
const HALVED: Counted = Counted {
    name: "chain_piece_halvings",
    unit: "halvings of a piece",
};

/// What a walk's `visits` count ([`ray_parity_as`]).
const VISITED: Counted = Counted {
    name: "chain_piece_visits",
    unit: "pieces of a loop",
};

/// The query a closed chain is read against ([`ray_parity_as`]): the
/// point its ray leaves from, and the rectangle it stands for (a point's
/// bracket, or a cell's parameter box), which holds that point.
#[derive(Clone, Copy, Debug)]
pub(crate) struct RayQuery {
    /// The point the ray along `+u` leaves from, `[u, v]`.
    pub(crate) centre: [f64; 2],
    /// The query's rectangle, `[u, v]`.
    pub(crate) rect: [(f64, f64); 2],
}

/// The way from a query to a piece's box in one channel, in chart
/// units: zero where they meet.
#[derive(Clone, Copy, Debug)]
pub(crate) enum Gap<T> {
    /// Read in `T`, from a query held in it.
    Read(T),
    /// A bound read off two `f64` boxes, which stays `f64`: the margin
    /// it is metered into carries it (`crates/geom-core/README.md`,
    /// DL5.2).
    Bound(f64),
}

impl<T: Decide> Gap<T> {
    /// The gap crossed to metres at the channel's `arm`, decided under
    /// `name`: a gap read in `T` through [`Margin::metered`], a bound
    /// through [`Margin::metered_bound`].
    fn decide<N: geom_core::decision::Names>(
        self,
        name: N,
        arm: InfSpeed<T>,
        band: Band,
    ) -> Result<Sign, N::Escalation> {
        match self {
            Self::Read(gap) => decide(name, Margin::metered(gap, arm), band),
            Self::Bound(gap) => decide(name, Margin::metered_bound(gap, arm), band),
        }
    }
}

/// A piece's box against a query ([`ChainPiece::boxed`]).
pub(crate) struct PieceBox<T> {
    /// The way from the query to the box in each channel, `[u, v]`.
    pub(crate) gap: [Gap<T>; 2],
    /// The box's outer ends, `[u, v]`: it holds the piece at every member
    /// of the run's box. `None` in a channel the box has no bracket in,
    /// where it bounds the piece nowhere.
    pub(crate) extent: [Option<(f64, f64)>; 2],
}

/// **One piece of a closed chain, as [`ray_parity_as`] reads it.** Each
/// chart family supplies its own: a lifted row's span or a joint's
/// segment boxed by [`geom_brep::Pcurve::chart_box`] on an analytic chart
/// (`crate::pcurves`' ring reader), a
/// rational Bézier piece boxed by its control points and their rounding
/// on a spline chart ([`crate::spline_trim`]).
pub(crate) trait ChainPiece<T: Real>: Clone {
    /// What a piece's box is measured from.
    type Query: Copy;
    /// The query as numbers: the point its ray leaves from, and the
    /// rectangle it stands for.
    fn ray(q: Self::Query) -> RayQuery;
    /// A box holding every point of the piece, against `q`; `None` where
    /// the piece has none.
    fn boxed(&self, q: Self::Query) -> Option<PieceBox<T>>;
    /// **Where its two ends are placed**, in the order its span runs: a
    /// number inside each end's enclosure. A node two pieces of the chain
    /// share is placed at ONE number, bit for bit: both hold one value, or
    /// two of one bracket. The parity rests on it, and each family's impl
    /// says how it holds it.
    fn ends(&self) -> ([f64; 2], [f64; 2]);
    /// The two halves of its span.
    fn halves(&self) -> (Self, Self);
    /// Its start alone and its end alone, each a piece of no length.
    fn tips(&self) -> [Self; 2];
}

/// Where a query lies against a closed chain in the chart's cover: an
/// outer loop the ring rule reads, or a spline face's trim.
#[derive(Clone, Copy, Debug)]
pub(crate) enum Side {
    /// Inside, decided.
    In,
    /// Outside, decided.
    Out,
    /// Undecided.
    Near(ChainSideUnread),
}

/// **Why a point's side of a closed chain is not read**
/// ([`crate::pcurves::RingPlacementError::Undecided`]).
#[derive(Clone, Copy, Debug, PartialEq)]
pub enum ChainSideUnread {
    /// A decision in band.
    InBand(Indeterminate),
    /// The reading stopped on no decision, with nothing shown of the
    /// clearance.
    Stopped(ChainSideStop),
}

impl ChainSideUnread {
    /// The in-band decision, if one stopped the reading.
    #[must_use]
    pub const fn in_band(self) -> Option<Indeterminate> {
        match self {
            Self::InBand(diag) => Some(diag),
            Self::Stopped(_) => None,
        }
    }
}

/// What stopped a reading of a point's side that met no decision in band
/// ([`ChainSideUnread::Stopped`]).
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum ChainSideStop {
    /// **The floor**: a piece of the chain comes within the band of the
    /// point, or its box over the parameter box does, and no halving parts
    /// them.
    Within,
    /// **A cap**: the pieces, halvings or copies a reading may ask ran out,
    /// and nothing it had read showed that more would be in vain.
    Work(RanOut),
    /// No window round the point has lever arms and a way out past the
    /// band (a sphere ring stored on the twin sheet, past the pole rows).
    NoWindow,
    /// A value the reading takes has no finite bracket: a piece's box or
    /// end, the point, a period or the chain's reach.
    NoBracket,
}

/// **The steps in band a reading may yet decide past**, their runs held
/// off the open frame until the reading says what becomes of them:
///
/// - [`Self::past`]: what replaces them has decided, so they are
///   superseded: one channel of a piece where the other is decided, a
///   piece where both its halves are, a window's arm or its way out where
///   another window's are, a copy where another copy reads in;
/// - [`Self::in_band`], [`Self::stops`]: the reading ends undecided on
///   the first of them.
///
/// **One dropped with neither said goes back on the frame**, so no
/// escalation is lost in silence: the reader door records it beside an
/// answer, which it then does not certify, or names the side undecided on
/// it ([`read_in_turn`]).
#[must_use]
#[derive(Default)]
pub(crate) struct Pending(Vec<(Indeterminate, Detached)>);

impl Pending {
    /// What `read` reads, its run held where `in_band` says that it ended
    /// on a decision in band.
    #[expect(
        clippy::disallowed_methods,
        reason = "reader door, inside the attempt: a step in band is held until the reading decides past it or ends on it"
    )]
    pub(crate) fn read<R>(
        &mut self,
        read: impl FnOnce() -> R,
        in_band: impl FnOnce(&R) -> Option<Indeterminate>,
    ) -> R {
        let (read, run) = detached(read);
        match in_band(&read) {
            Some(diag) => self.0.push((diag, run)),
            None => splice(run),
        }
        read
    }

    /// What replaces them has decided: they are superseded.
    pub(crate) fn past(mut self) {
        for (_, run) in core::mem::take(&mut self.0) {
            splice_superseded(run);
        }
    }

    /// The side undecided on the first of them, their runs back on the
    /// frame; `None` where nothing was in band.
    pub(crate) fn in_band(self) -> Option<Side> {
        let first = self.0.first().map(|&(diag, _)| diag);
        first.map(|diag| Side::Near(ChainSideUnread::InBand(diag)))
    }

    /// The reading ended here: on the first of them, or on `stop` where
    /// nothing was in band.
    pub(crate) fn stops(self, stop: ChainSideStop) -> Side {
        self.in_band()
            .unwrap_or(Side::Near(ChainSideUnread::Stopped(stop)))
    }
}

impl Drop for Pending {
    fn drop(&mut self) {
        for (_, run) in core::mem::take(&mut self.0) {
            splice(run);
        }
    }
}

/// What a parity walk has left to do.
enum Left<P> {
    /// A piece to read, and how often it was halved.
    Piece(P, usize),
    /// The halves of a piece whose own step was in band, both settled once
    /// this is reached.
    Settled(Pending),
}

/// The side a parity walk stops on: undecided on the piece's own step in
/// band, else on that of the nearest piece whose halves are not both
/// settled, which nothing has decided past; else what stopped it.
fn stopped<P>(own: Pending, left: Vec<Left<P>>, stop: ChainSideStop) -> Side {
    own.in_band()
        .or_else(|| {
            left.into_iter().rev().find_map(|left| match left {
                Left::Settled(step) => step.in_band(),
                Left::Piece(..) => None,
            })
        })
        .unwrap_or(Side::Near(ChainSideUnread::Stopped(stop)))
}

/// **One point's side of one chain, read through the reader door**
/// ([`read_in_turn`]) as the question `question`: the record holds the side
/// once, inside `Negative` and outside `Positive`, and nothing of how far
/// `read` halved or which channel cleared a piece. A side that ended on a
/// decision in band leaves one escalation, the question's, on that margin.
/// One that stopped on no margin ([`ChainSideUnread::Stopped`]) leaves
/// nothing: its caller is handed what stopped it, and owes a refusal, or
/// the end of its own attempt, and never an answer that rests on it.
///
/// `read` decides past its own steps in band ([`Pending`]), so its frame
/// holds none where it answers, or stops with every one of them decided
/// past. One it left there is recorded beside the answer, which the door
/// does not certify, or names the side undecided on it.
pub(crate) fn read_side(question: impl geom_core::Names, read: impl FnOnce() -> Side) -> Side {
    let read: Result<_, core::convert::Infallible> = read_in_turn(question, [read], |read| {
        Ok(match read() {
            Side::In => Ok(Sign::Negative),
            Side::Out => Ok(Sign::Positive),
            Side::Near(why) => Err(Ended {
                ending: why
                    .in_band()
                    .map_or(AttemptEnd::Unsettled, AttemptEnd::Undecided),
                report: why,
            }),
        })
    });
    let Ok(read) = read;
    match read {
        Ok(Sign::Negative) => Side::In,
        Ok(_) => Side::Out,
        // reader_door: door — the question's own escalation, handed on as the side undecided
        Err(Unanswered::Escalated { escalation, .. }) => {
            Side::Near(ChainSideUnread::InBand(escalation))
        }
        // reader_door: door — no margin to record: what stopped the side, the caller's to refuse
        Err(Unanswered::Unrecorded { attempts }) => match attempts[..] {
            [(_, why)] => Side::Near(why),
            _ => unreachable!("one attempt was asked"),
        },
    }
}

/// The least extent of each channel's line that holds a piece: its box and
/// where its ends are placed, and the whole line where its box has none.
fn extents<T: Real, P: ChainPiece<T>>(piece: &P, b: &PieceBox<T>) -> [(f64, f64); 2] {
    let (s, e) = piece.ends();
    [0, 1].map(|k| {
        let (lo, hi) = b.extent[k].unwrap_or((f64::NEG_INFINITY, f64::INFINITY));
        (lo.min(s[k]).min(e[k]), hi.max(s[k]).max(e[k]))
    })
}

/// **Whether no halving clears every part of `piece` of the query**: the
/// floor of [`ray_parity_as`].
///
/// Every halving leaves a part that holds the piece's start, and that part's
/// box holds the start's own. So where the start's box alone comes within the
/// band of the query, along each channel at its arm, that part is never clear;
/// and so with the end. A width the end's own value has (a wide carrier's)
/// counts with it.
///
/// **It can miss a floor, and then the bound is said to have run out.** Its
/// two ends are asked and no other point of it, so a piece that comes within
/// the band of the query between them is not known to be at its floor; nor is
/// one whose box holds a width that its ends' values do not.
fn never_clear<T: Decide, P: ChainPiece<T>>(
    piece: &P,
    q: P::Query,
    arms: [InfSpeed<T>; 2],
    band: Band,
) -> bool {
    let ends = |x: T| {
        x.structure_ends()
            .map_or((f64::NAN, f64::NAN), geom_core::Ends::pair)
    };
    piece.tips().iter().any(|tip| {
        tip.boxed(q).is_some_and(|b| {
            b.gap.into_iter().zip(arms).all(|(gap, arm)| {
                let gap = match gap {
                    Gap::Read(gap) => ends(gap).0,
                    Gap::Bound(gap) => gap,
                };
                gap * ends(arm.get()).1 <= band.escalate()
            })
        })
    })
}

/// The gap between two closed intervals, zero where they meet.
pub(crate) fn gap((a0, a1): (f64, f64), (b0, b1): (f64, f64)) -> f64 {
    (b0 - a1).max(a0 - b1).max(0.0)
}

/// **The ray parity of `at` along `+u` over the closed chain `pieces`**,
/// every piece decided clear of the query first: clear where either
/// channel's gap alone is decided past the band under `name`, metered by
/// that channel's arm (the caller has decided every way out of the
/// window the arms hold over past the band, so each gap lower-bounds the
/// way along the chart to the piece), and where its extent stands off
/// the query's rectangle. A clear piece wholly past the rectangle in `u`
/// crosses the ray as often, mod 2, as its ends are placed either side
/// of `v = v_c` under the half-open rule `v ≥ v_c`; any other clear piece
/// misses it. A piece not clear is halved, down to
/// [`PIECE_DEPTH`] halvings, or until it meets a query of some size and
/// is no wider than the query in either channel (a box of exactly the
/// query's size included), where the query is undecided: a point query
/// is the case of size zero, which this stop never ends. `visits`
/// bounds the pieces read. A walk that stops with a step in band that its
/// halves have not both decided past is undecided on that step
/// ([`stopped`]).
///
/// **Which stop is said.** The query has a side only where every piece is
/// clear of it, so one that no halving parts from it ends the reading
/// whatever the rest would say: at either bound the piece in hand is asked
/// that first ([`never_clear`], [`ChainSideStop::Within`]), and the bound
/// ran out where it is not so ([`ChainSideStop::Work`]). The pieces still to
/// read are not asked.
///
/// **Why no end's side of the ray is a decision.** A piece's extent `E`
/// is its box widened to hold where its ends are placed, and the whole
/// line in a channel its box has no bracket in. For any member
/// of the run's box the chain is closed and each piece lies in its `E`,
/// which stands off the rectangle. Move each node straight to its place,
/// and each piece straight to the chord between its places: a node moves
/// inside both of its pieces' extents, since both place it at one
/// number, so nothing meets the rectangle on the way. The polygon of
/// places therefore winds round every point of the rectangle as the
/// member's chain does, and its half-open count at the centre is exact:
/// an end whose enclosure reaches across the ray's level is placed on
/// either side of it with the same parity. Two placings of one node, or
/// a place outside a piece's extent, would break that.
///
/// `ray_walk`, the chart region's parity, reads a polygon's straight
/// segments vertex by vertex and sets a grazing ray aside; these pieces
/// are curved and read off their boxes.
pub(crate) fn ray_parity_as<N: geom_core::decision::Names, T: Decide, P: ChainPiece<T>>(
    name: N,
    pieces: &[P],
    q: P::Query,
    (au, av): (InfSpeed<T>, InfSpeed<T>),
    visits: usize,
    band: Band,
) -> Side {
    let at = P::ray(q);
    let cv = at.centre[1];
    let [(ru0, ru1), (rv0, rv1)] = at.rect;
    let [su, sv] = at.rect.map(|(lo, hi)| hi - lo);
    let mut stack: Vec<Left<P>> = pieces
        .iter()
        .rev()
        .map(|p| Left::Piece(p.clone(), 0))
        .collect();
    let (mut parity, mut visited) = (false, 0usize);
    while let Some(left) = stack.pop() {
        let (piece, depth) = match left {
            Left::Piece(piece, depth) => (piece, depth),
            Left::Settled(step) => {
                step.past();
                continue;
            }
        };
        let stop = |counted, cap| {
            if never_clear(&piece, q, [au, av], band) {
                ChainSideStop::Within
            } else {
                ChainSideStop::Work(Allowed::fixed(Cap::new(counted, cap)).ran_out(cap))
            }
        };
        visited += 1;
        if visited > visits {
            return stopped(Pending::default(), stack, stop(&VISITED, visits));
        }
        let Some(b) = piece.boxed(q) else {
            return stopped(Pending::default(), stack, ChainSideStop::NoBracket);
        };
        let mut pending = Pending::default();
        let channels = pending.read(
            || {
                [(b.gap[0], au), (b.gap[1], av)]
                    .map(|(g, arm)| g.decide(name, arm, band).map_err(N::erase))
            },
            |channels| channels.iter().find_map(|read| read.err()),
        );
        let clear = channels.contains(&Ok(Sign::Positive));
        if clear {
            // The other channel, in band, is decided past by this one.
            core::mem::take(&mut pending).past();
        }
        let (s, e) = piece.ends();
        let extent @ [(u0, u1), (v0, v1)] = extents(&piece, &b);
        // An end with no place is no piece to count.
        if s.iter().chain(&e).any(|x| x.is_nan()) {
            return stopped(pending, stack, ChainSideStop::NoBracket);
        }
        if clear {
            if v0 > rv1 || v1 < rv0 || u1 < ru0 {
                continue;
            }
            if u0 > ru1 {
                parity ^= (s[1] >= cv) != (e[1] >= cv);
                continue;
            }
        }
        let meets = gap(at.rect[0], extent[0]) == 0.0 && gap(at.rect[1], extent[1]) == 0.0;
        if meets && (su > 0.0 || sv > 0.0) && u1 - u0 <= su && v1 - v0 <= sv {
            return stopped(pending, stack, ChainSideStop::Within);
        }
        if depth == PIECE_DEPTH {
            return stopped(pending, stack, stop(&HALVED, PIECE_DEPTH));
        }
        // The whole's step is decided past once both halves are settled.
        stack.push(Left::Settled(pending));
        let (l, r) = piece.halves();
        stack.push(Left::Piece(r, depth + 1));
        stack.push(Left::Piece(l, depth + 1));
    }
    if parity { Side::In } else { Side::Out }
}

#[cfg(test)]
#[allow(clippy::unwrap_used, clippy::panic)]
mod tests {
    use super::*;
    use geom_core::Tol;

    /// A straight piece whose box is tight and whose ends are placed where
    /// the row says: `[point, place]` each.
    #[derive(Clone)]
    struct PlacedPiece([[f64; 2]; 2], [[f64; 2]; 2]);

    impl ChainPiece<f64> for PlacedPiece {
        type Query = [f64; 2];
        fn ray(q: [f64; 2]) -> RayQuery {
            RayQuery {
                centre: q,
                rect: q.map(|x| (x, x)),
            }
        }
        fn boxed(&self, q: [f64; 2]) -> Option<PieceBox<f64>> {
            let extent = [0, 1].map(|k| {
                let (a, b) = (self.0[0][k], self.1[0][k]);
                (a.min(b), a.max(b))
            });
            Some(PieceBox {
                gap: [0, 1].map(|k| Gap::Bound(gap((q[k], q[k]), extent[k]))),
                extent: extent.map(Some),
            })
        }
        fn ends(&self) -> ([f64; 2], [f64; 2]) {
            (self.0[1], self.1[1])
        }
        fn halves(&self) -> (Self, Self) {
            let m = [0, 1].map(|k| (self.0[0][k] + self.1[0][k]) / 2.0);
            (Self(self.0, [m, m]), Self([m, m], self.1))
        }
        fn tips(&self) -> [Self; 2] {
            [Self(self.0, self.0), Self(self.1, self.1)]
        }
    }

    /// **A node placed off its piece's box is counted with it.** The
    /// outline `(0, 0), (10, 0), (10, 2.2), (0, 5)` asked at `(3, 2)`: its
    /// corner `(10, 2.2)` is placed at `10, 1.95`, under the ray, as an
    /// enclosure read looser than the boxes either side of it may be. The
    /// edge under the corner then counts no crossing, so the one over it,
    /// whose own box stands clear above the ray, must. Red where a piece
    /// is set aside by its box alone.
    #[test]
    fn a_node_placed_off_its_pieces_box_keeps_the_parity() {
        let band = Band::linear(Tol::witness()).unwrap();
        let node = |p: [f64; 2]| [p, p];
        let corner = |place: [f64; 2]| {
            [
                node([0.0, 0.0]),
                node([10.0, 0.0]),
                [[10.0, 2.2], place],
                node([0.0, 5.0]),
            ]
        };
        for place in [[10.0, 2.2], [10.0, 1.95]] {
            let nodes = corner(place);
            let chain: Vec<PlacedPiece> = (0..4)
                .map(|i| PlacedPiece(nodes[i], nodes[(i + 1) % 4]))
                .collect();
            let read = |q: [f64; 2]| {
                let arm = InfSpeed::new(1.0);
                ray_parity_as(
                    geom_core::test_support::StandIn::Reading,
                    &chain,
                    q,
                    (arm, arm),
                    1 << 10,
                    band,
                )
            };
            assert!(matches!(read([3.0, 2.0]), Side::In), "placed at {place:?}");
            assert!(
                matches!(read([-1.0, 2.0]), Side::Out),
                "placed at {place:?}"
            );
            assert!(
                matches!(read([12.0, 2.0]), Side::Out),
                "placed at {place:?}"
            );
        }
    }

    /// **A split step stays on the record until both its halves are
    /// settled.** The first edge rises from half a band over the query's
    /// level: its box is in band, and both its halves stand clear, the
    /// first in `u`. Stopped by the work bound before the second half is
    /// read, the side is undecided on that step; stopped after it, at the
    /// next edge, on the bound alone.
    #[test]
    fn a_split_step_is_decided_past_once_both_its_halves_are() {
        let band = Band::linear(Tol::witness()).unwrap();
        let q = [1.0, 2.0];
        let p = [
            [-5.0, q[1] + 0.5 * band.escalate()],
            [5.0, 9.0],
            [-5.0, 9.0],
        ];
        let chain: Vec<PlacedPiece> = (0..3)
            .map(|i| PlacedPiece([p[i], p[i]], [p[(i + 1) % 3], p[(i + 1) % 3]]))
            .collect();
        let read = |visits: usize| {
            let arm = InfSpeed::new(1.0);
            let bracket = geom_core::k_stats::Bracket::open();
            let side = ray_parity_as(
                geom_core::test_support::StandIn::Reading,
                &chain,
                q,
                (arm, arm),
                visits,
                band,
            );
            let raised = bracket.finish().escalations.len();
            let word = match side {
                Side::In => "in",
                Side::Out => "out",
                Side::Near(ChainSideUnread::InBand(_)) => "in band",
                Side::Near(ChainSideUnread::Stopped(ChainSideStop::Work(_))) => "work",
                Side::Near(ChainSideUnread::Stopped(_)) => "stopped",
            };
            (word, raised)
        };
        assert_eq!(read(0), ("work", 0), "nothing read");
        assert_eq!(read(1), ("in band", 1), "neither half read");
        assert_eq!(read(2), ("in band", 1), "one half read");
        assert_eq!(read(3), ("work", 0), "both halves settled");
        assert_eq!(read(1 << 10), ("out", 0), "the whole chain read");
    }

    /// **A walk says its floor before a bound that ran out.** At an arm of
    /// one, a query within ε of a piece's end and not touching it is
    /// within the band of it however often it is halved, so the halvings end
    /// at the floor; so does a query whose loop is all within the band of it,
    /// with no piece left to visit, or one whose first piece ends there.
    /// Where the arm is so long that the last piece about the query still has
    /// both its ends past the band, or no visit is left for a piece that runs
    /// far past it, the bound ran out, and the word names which.
    ///
    /// Red where a bound is asked first, where the floor is a piece that
    /// touches the query alone, or where one end of a piece is not asked.
    #[test]
    fn a_walk_says_its_floor_before_a_bound_that_ran_out() {
        let band = Band::linear(Tol::witness()).unwrap();
        let read = |p: [[f64; 2]; 3], arm: f64, visits: usize| {
            let chain: Vec<PlacedPiece> = (0..3)
                .map(|i| PlacedPiece([p[i], p[i]], [p[(i + 1) % 3], p[(i + 1) % 3]]))
                .collect();
            let arm = InfSpeed::new(arm);
            let side = ray_parity_as(
                geom_core::test_support::StandIn::Reading,
                &chain,
                [0.0, 0.0],
                (arm, arm),
                visits,
                band,
            );
            match side {
                Side::Near(ChainSideUnread::Stopped(stop)) => stop,
                other => panic!("the walk stops: {other:?}"),
            }
        };
        let h = 0.5 * band.zero();
        let beside = [[0.0, h], [2.0, h], [1.0, 9.0]];
        assert_eq!(read(beside, 1.0, 1 << 10), ChainSideStop::Within);
        let small = [[1.0, 0.0], [0.0, 1.0], [-1.0, -1.0]].map(|p| p.map(|x| x * band.zero()));
        assert_eq!(read(small, 1.0, 0), ChainSideStop::Within);
        let ending = [beside[1], beside[0], beside[2]];
        for first in [beside, ending] {
            assert_eq!(read(first, 1.0, 0), ChainSideStop::Within);
        }

        let spent = |stop| match stop {
            ChainSideStop::Work(ran_out) => (ran_out.cap().name(), ran_out.allowed()),
            other => panic!("a bound ran out: {other:?}"),
        };
        let through = [[-1.0, 0.0], [2.0, 0.0], [1.0, 9.0]];
        let long = 1e17 * band.zero();
        assert_eq!(
            spent(read(through, long, 1 << 10)),
            (HALVED.name, PIECE_DEPTH)
        );
        assert_eq!(spent(read(through, 1.0, 0)), (VISITED.name, 0));
    }

    /// **A box halving does not narrow holds its floor at any width.** A
    /// piece whose box is a metre wide however short it is, over the query:
    /// the last visit is spent on it, and the floor is what is said.
    #[test]
    fn a_box_that_does_not_narrow_is_at_its_floor() {
        #[derive(Clone)]
        struct Wide;
        impl ChainPiece<f64> for Wide {
            type Query = [f64; 2];
            fn ray(q: [f64; 2]) -> RayQuery {
                PlacedPiece::ray(q)
            }
            fn boxed(&self, _: [f64; 2]) -> Option<PieceBox<f64>> {
                Some(PieceBox {
                    gap: [Gap::Bound(0.0); 2],
                    extent: [Some((-0.5, 0.5)); 2],
                })
            }
            fn ends(&self) -> ([f64; 2], [f64; 2]) {
                ([0.0; 2], [0.0; 2])
            }
            fn halves(&self) -> (Self, Self) {
                (Self, Self)
            }
            fn tips(&self) -> [Self; 2] {
                [Self, Self]
            }
        }
        let band = Band::linear(Tol::witness()).unwrap();
        let arm = InfSpeed::new(1.0);
        for visits in [0, 1 << 10] {
            let side = ray_parity_as(
                geom_core::test_support::StandIn::Reading,
                &[Wide],
                [0.0, 0.0],
                (arm, arm),
                visits,
                band,
            );
            assert!(
                matches!(
                    side,
                    Side::Near(ChainSideUnread::Stopped(ChainSideStop::Within))
                ),
                "{visits} visits: {side:?}"
            );
        }
    }

    /// **A step dropped with nothing said of it stays on the frame**
    /// ([`Pending`]).
    #[test]
    fn a_step_dropped_in_silence_stays_on_the_frame() {
        let band = Band::linear(Tol::witness()).unwrap();
        let raised = |end: fn(Pending)| {
            let bracket = geom_core::k_stats::Bracket::open();
            let mut pending = Pending::default();
            for _ in 0..2 {
                let margin = Margin::of(0.5 * (band.zero() + band.escalate()));
                let _ = pending.read(
                    || {
                        decide(geom_core::test_support::StandIn::Reading, margin, band)
                            .map_err(geom_core::Escalation::erased)
                    },
                    |r| r.err(),
                );
            }
            end(pending);
            bracket.finish().escalations.len()
        };
        assert_eq!(raised(drop), 2);
        assert_eq!(raised(Pending::past), 0);
        assert_eq!(raised(|p| assert!(p.in_band().is_some())), 2);
    }
}
