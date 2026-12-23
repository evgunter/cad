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
    AttemptEnd, Ended, Unanswered, detached, read_in_turn, splice, splice_superseded,
};
use geom_core::predicate::Band;
use geom_core::{Decide, Indeterminate, InfSpeed, Margin, Real, Sign};

use crate::pcurves::{ChainSideStop, ChainSideUnread, PIECE_DEPTH, Side};
use crate::validate::decide;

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
    fn decide(
        self,
        name: &'static str,
        arm: InfSpeed<T>,
        band: Band,
    ) -> Result<Sign, Indeterminate> {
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
}

/// **One point's side of one chain, read through the reader door**
/// ([`read_in_turn`]) as the question `question`: the record holds the side
/// once, inside `Negative` and outside `Positive`, and nothing of how far
/// `read` halved or which channel cleared a piece. A side no reading
/// settled leaves one escalation, the question's, where it stopped on a
/// margin, and nothing where it stopped on none ([`ChainSideUnread::Stopped`]),
/// which its caller refuses.
///
/// **Why an answer drops what `read` kept in band.** `read` answers only
/// off definite readings: each piece decided clear in some channel, itself
/// or both its halves, over a window whose arms and way out are decided.
/// So a clearance in band is one the other channel or the halves decided
/// past, an arm in band one a narrower window's decided past, and, of a
/// query's copies, one in band beside a copy read in is not asked: one
/// copy in is in, whatever the others read. An `Out` asks every copy.
#[expect(
    clippy::disallowed_methods,
    reason = "reader door, inside the attempt: the walk's own frame, spliced where it did not answer, superseded where every piece settled on a definite reading"
)]
pub(crate) fn read_side(question: &'static str, read: impl FnOnce() -> Side) -> Side {
    let read: Result<_, core::convert::Infallible> = read_in_turn(question, [read], |read| {
        let (side, run) = detached(read);
        match side {
            Side::In | Side::Out => {
                splice_superseded(run);
                Ok(Ok(if matches!(side, Side::In) {
                    Sign::Negative
                } else {
                    Sign::Positive
                }))
            }
            Side::Near(why) => {
                splice(run);
                Ok(Err(Ended {
                    ending: why
                        .in_band()
                        .map_or(AttemptEnd::Unsettled, AttemptEnd::Undecided),
                    report: why,
                }))
            }
        }
    });
    let Ok(read) = read;
    match read {
        Ok(Sign::Negative) => Side::In,
        Ok(_) => Side::Out,
        // reader_door: door — the question's own escalation, handed on as the side undecided
        Err(Unanswered::Escalated { escalation, .. }) => {
            Side::Near(ChainSideUnread::InBand(escalation))
        }
        // reader_door: door — no margin to record: the side undecided, the caller's to refuse
        Err(Unanswered::Unrecorded { attempts }) => match attempts[..] {
            [(_, why)] => Side::Near(why),
            _ => unreachable!("one attempt was asked"),
        },
    }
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
/// bounds the pieces read.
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
pub(crate) fn ray_parity_as<T: Decide, P: ChainPiece<T>>(
    name: &'static str,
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
    let mut stack: Vec<(P, usize)> = pieces.iter().rev().map(|p| (p.clone(), 0)).collect();
    let (mut parity, mut visited) = (false, 0usize);
    while let Some((piece, depth)) = stack.pop() {
        visited += 1;
        if visited > visits {
            return Side::Near(ChainSideUnread::Stopped(ChainSideStop::Work));
        }
        let Some(b) = piece.boxed(q) else {
            return Side::Near(ChainSideUnread::Stopped(ChainSideStop::NoBracket));
        };
        let mut diag = None;
        let mut clear = false;
        for (g, arm) in [(b.gap[0], au), (b.gap[1], av)] {
            match g.decide(name, arm, band) {
                Ok(Sign::Positive) => clear = true,
                Ok(_) => {}
                Err(d) => diag = diag.or(Some(d)),
            }
        }
        let (s, e) = piece.ends();
        let held = |k: usize| {
            let (lo, hi) = b.extent[k].unwrap_or((f64::NEG_INFINITY, f64::INFINITY));
            (lo.min(s[k]).min(e[k]), hi.max(s[k]).max(e[k]))
        };
        let extent @ [(u0, u1), (v0, v1)] = [held(0), held(1)];
        // An end with no place is no piece to count.
        if s.iter().chain(&e).any(|x| x.is_nan()) {
            return Side::Near(ChainSideUnread::of(diag, ChainSideStop::NoBracket));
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
        if depth == PIECE_DEPTH
            || (meets && (su > 0.0 || sv > 0.0) && u1 - u0 <= su && v1 - v0 <= sv)
        {
            let stop = if meets {
                ChainSideStop::Within
            } else {
                ChainSideStop::Work
            };
            return Side::Near(ChainSideUnread::of(diag, stop));
        }
        let (l, r) = piece.halves();
        stack.push((r, depth + 1));
        stack.push((l, depth + 1));
    }
    if parity { Side::In } else { Side::Out }
}

#[cfg(test)]
#[allow(clippy::unwrap_used)]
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
                    "test_ray_parity_clear",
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
}
