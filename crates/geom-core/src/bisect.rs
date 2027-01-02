//! **The bisection walk** the kernel's localizations take: a stack of
//! pieces read depth first, earlier first (or, where a walk asks for it,
//! breadth first: [`bisect_breadth_within`]), each either settled by its
//! visit, cut in two, or answering the walk's question, under one piece
//! budget (D9). The visit is the parameter — what clears a piece, how
//! small a piece may get, and what a piece too small to cut answers are
//! the caller's (e.g. a residual round a turn, or a curve against a
//! surface, a point or another curve). Beside it, the two lengths a walk
//! near a tangency reads alike: a piece's [`reach`] and the
//! [`tangency_floor`].
//!
//! The core owns the budget and not a depth: what "too deep" means is
//! each walk's. A walk may cap a piece's depth (answering there as at the
//! budget), count cuts only to choose which side to halve, or stop on a
//! decided length. A cap the core imposed would be a second budget,
//! binding where the first already does.
//!
//! **The budget is a named resource wall** (D9's "every traversal is
//! bounded"): pieces read, counted by the core and refused typed
//! ([`Exhausted`]) when spent. [`bisect`] walks within [`PIECE_BUDGET`]
//! past the pieces it starts from ([`Budget::past`]): those are the
//! walk's input, a spline's knot spans for instance, thousands on a curve
//! fitted at a fine band, and the budget walls what the walk halves.
//! A walk whose wall is its own names it as a [`Budget`] and walks
//! [`bisect_within`] it; one budget may span several walks, so a proof
//! that reads many pieces spends one wall across all of them. A wall
//! counted in something other than pieces read (halvings, a depth) stays
//! in the visit, as a depth cap does, and the walk passes the read
//! budget that wall implies ([`Budget::implied_by_halvings`],
//! [`Budget::implied_by_depth`]), which never binds first.
//!
//! **A walk that spends its budget rests on what it halved for.** A piece
//! halved on a test that was undecided says so ([`Step::HalveWanting`]),
//! and the walk puts those readings on the record as it runs out, so no
//! caller's exit can take [`Exhausted`] for a walk that decided every test.

use crate::k_stats::Wanting;
use crate::work::Search;
use crate::{Margin, Real, SupSpeed};
use std::collections::VecDeque;

/// How little of what it varies by along a rectangle's shorter side a reading
/// may vary by along the longer one, for the shorter to be halved instead
/// ([`halve_along_u`]).
///
/// It decides no answer: whichever side is halved, both halves are read. What
/// it trades is how soon a walk is done. Where the share is large, a proof that
/// needs the shorter side halved comes later, or not before the walk gives up.
/// Where it is small, pieces stay square for longer beside a line that the
/// reading hardly varies along: at zero that is the whole way down, thousands
/// of pieces for tens. So it is as small as still cures those.
///
/// The figure is a measurement taken once, on 2026-12-29, that nothing
/// re-takes. It was taken with this rule tried in `geom-brep`'s regularity
/// sweep of a spline wall against an implicit surface, over that sweep's rows
/// and six seeds of its fuzz rows. At one and at a quarter the sweep lost its
/// proof of several poses, at a sixteenth of one, and at this share of none.
/// A line read against a spline wall would do with a sixteenth, and with fewer
/// cells beside a twisted wall's straight row.
const FLAT_SHARE: f64 = 1.0 / 250.0;

/// **The side of a chart's rectangle that a walk halves**: whether it is the
/// one along `u`. `varies` is how much what the walk reads may vary over the
/// rectangle along `u` and along `v`, and `longer` whether `u` is the longer
/// side. The longer side is halved, unless the reading varies along it by less
/// than [`FLAT_SHARE`] of what it varies by along the other. A `NaN` leaves
/// the longer side, and so does no bound along it; no bound along the shorter
/// alone halves that one.
///
/// Halving the longer side keeps the pieces square. Where the reading varies
/// along one side alone, as beside a line that runs along a surface, square
/// pieces on that line double in number at every halving, and long ones do
/// not.
///
/// **The choice is free.** Both halves are read, and what a walk proves it
/// proves of any pieces that cover its rectangle. The choice moves how many are
/// read, and so whether a walk ends or runs out, and never what a proof is of.
#[must_use]
pub fn halve_along_u(varies: [f64; 2], longer: bool) -> bool {
    let [u, v] = varies;
    let (long, short) = if longer { (u, v) } else { (v, u) };
    let flat = long < FLAT_SHARE * short;
    longer != flat
}

/// The most pieces one walk reads, past those it starts from
/// ([`Budget::past`]), before it gives up. Sized from a
/// measurement taken once, on 2026-10-13, that nothing re-takes: a count
/// is a property of the bounds and not a contract, so no row pins one
/// and the figures are dated. The walks are not in this crate, so no
/// row here can re-take it either; what GUARDS the budget is the `topo`
/// and `sweep` suites the figures come from, where a walk that ran out
/// before answering refuses and the row that expected its answer reds.
/// Over the `topo` and `sweep`
/// suites at ε 1e-9 a walk that answered read at most 117 pieces in
/// `half_angle`, 249 in `carrier_touch` and 367 in `census::curved`. Two rows run a walk past
/// it by construction, each a reading with no answer outside the band:
/// `sweep`'s `a_ruling_in_band_of_the_wall_but_not_on_it_is_not_on`
/// (`carrier_touch`) and `a_spiric_bounded_face_answers_off_its_spiric_edge`
/// (`spiric_arc`'s ray reading). The tangency floor and the
/// tangency's own half-length both scale with `√(K·ε)`, so the pieces a
/// touch keeps open per level do not depend on K; the levels down to the
/// floor grow as `½·log₂(1/(K·ε))`, a few more per decade of either.
// work-bound: cap — the walk ends `Exhausted`, and its caller refuses or leaves its question open
pub const PIECE_BUDGET: usize = 4096;

/// What a visit makes of a piece.
pub enum Step<P, R> {
    /// Nothing more to read in it.
    Settled,
    /// Read its two halves, the first before the second.
    Halve([P; 2]),
    /// [`Self::Halve`], for want of these one-sided tests
    /// ([`crate::k_stats::one_sided`]): the halves cover the piece, so they
    /// leave nothing unless the walk runs out.
    HalveWanting([P; 2], Wanting),
    /// The walk's question is answered, by `R`: stop.
    Stop(R),
}

/// The walk ran past its budget. What it halved for want of
/// ([`Step::HalveWanting`]) is on the record already.
#[derive(Clone, Copy, Debug)]
pub struct Exhausted;

/// **The pieces a walk may still read** ([`bisect_within`]): a wall the
/// caller names, spent one piece a read, and shared by every walk it is
/// passed to.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct Budget {
    left: usize,
}

impl Budget {
    /// A wall of `pieces` reads.
    #[must_use]
    pub const fn new(pieces: usize) -> Self {
        Self { left: pieces }
    }

    /// **[`PIECE_BUDGET`] reads past the `roots` pieces a walk starts
    /// from**, each of which is read once: so the wall is on the halving,
    /// and an input of many pieces is read whatever its count.
    #[must_use]
    pub const fn past(roots: usize) -> Self {
        Self::new(PIECE_BUDGET.saturating_add(roots))
    }

    /// **The reads a walk capped at `halvings` halvings in all can
    /// make** from `roots` pieces: each halving reads two more. A walk
    /// whose wall is its halvings, kept in its visit, passes this, which
    /// that wall spends before it.
    #[must_use]
    pub const fn implied_by_halvings(roots: usize, halvings: usize) -> Self {
        Self::new(roots.saturating_add(halvings.saturating_mul(2)))
    }

    /// **The reads a walk capped at depth `depth` can make** from `roots`
    /// pieces: each root's full tree, `2^(depth + 1) − 1` pieces. A walk
    /// whose wall is a depth cap, kept in its visit, passes this, which
    /// that wall spends before it.
    #[must_use]
    pub const fn implied_by_depth(roots: usize, depth: u32) -> Self {
        let tree = match 2usize.checked_pow(depth + 1) {
            Some(n) => n - 1,
            None => usize::MAX,
        };
        Self::new(roots.saturating_mul(tree))
    }

    /// The reads left; a fresh budget's size.
    #[must_use]
    pub const fn left(&self) -> usize {
        self.left
    }
}

/// [`bisect_within`] a budget of its own, [`PIECE_BUDGET`] past `roots`
/// ([`Budget::past`]).
///
/// # Errors
///
/// [`Exhausted`] past that many reads.
#[track_caller]
pub fn bisect<P, R>(
    roots: impl IntoIterator<Item = P>,
    visit: impl FnMut(P) -> Step<P, R>,
) -> Result<Option<R>, Exhausted> {
    let roots: Vec<P> = roots.into_iter().collect();
    let mut budget = Budget::past(roots.len());
    bisect_within(roots, &mut budget, visit)
}

/// Walks `roots` in order, each depth first, earlier half first, until
/// every piece is settled (`Ok(None)`) or a visit stops the walk with
/// its answer (`Ok(Some(_))`), each read spending one piece of `budget`.
///
/// # Errors
///
/// [`Exhausted`] where a piece is due with `budget` spent.
#[track_caller]
pub fn bisect_within<P, R>(
    roots: impl IntoIterator<Item = P>,
    budget: &mut Budget,
    visit: impl FnMut(P) -> Step<P, R>,
) -> Result<Option<R>, Exhausted> {
    walk(roots, budget, visit, |due, [first, second]| {
        due.push_front(second);
        due.push_front(first);
    })
}

/// [`bisect_within`], breadth first: every piece of one size is read
/// before any half of one.
///
/// **Which order.** Depth first where the first answer along the parameter
/// is the one wanted, or where every stretch settles: it holds few pieces
/// at once and reads in order. Breadth first where any answer will do and a
/// stretch may never settle, a distance inside the ambiguity band along a
/// run of the curve: depth first spends the whole budget in that stretch,
/// and never reads the answer past it.
///
/// # Errors
///
/// [`Exhausted`] where a piece is due with `budget` spent.
#[track_caller]
pub fn bisect_breadth_within<P, R>(
    roots: impl IntoIterator<Item = P>,
    budget: &mut Budget,
    visit: impl FnMut(P) -> Step<P, R>,
) -> Result<Option<R>, Exhausted> {
    walk(roots, budget, visit, |due, halves| due.extend(halves))
}

/// The walk, `halve` putting a piece's halves among the pieces `due`,
/// whose front is read next.
#[track_caller]
fn walk<P, R>(
    roots: impl IntoIterator<Item = P>,
    budget: &mut Budget,
    mut visit: impl FnMut(P) -> Step<P, R>,
    halve: impl Fn(&mut VecDeque<P>, [P; 2]),
) -> Result<Option<R>, Exhausted> {
    let mut due: VecDeque<P> = roots.into_iter().collect();
    let mut wanting = Wanting::default();
    let search = Search::open();
    while let Some(piece) = due.pop_front() {
        search.round();
        if budget.left == 0 {
            let _ = wanting.rests();
            return Err(Exhausted);
        }
        budget.left -= 1;
        match visit(piece) {
            Step::Settled => {}
            Step::Halve(halves) => halve(&mut due, halves),
            Step::HalveWanting(halves, want) => {
                wanting = wanting.then(want);
                halve(&mut due, halves);
            }
            Step::Stop(answer) => return Ok(Some(answer)),
        }
    }
    Ok(None)
}

/// The most metres a point of a piece `(a, b)` lies from its middle
/// point, on a carrier whose speed is at most `hi`: half the run,
/// metered.
pub fn reach<T: Real>(hi: SupSpeed<T>, (a, b): (T, T)) -> T {
    Margin::metered_sup((b - a).abs(), hi).value() * T::from_f64(0.5)
}

/// **The piece size a walk near a tangency stops at**, in metres: an
/// eighth of `√(ρ·escalate)`, `ρ` a lower bound on the radius over which
/// the two curves part (the reciprocal of their summed curvature; a
/// surface's reach). A curve tangent to another stays within `escalate`
/// of it over a half-length of about `√(2ρ·escalate)`, and no bound
/// clears a piece in there, so cutting finer only multiplies pieces;
/// an eighth of it keeps the piece that holds the touch within
/// `escalate/128` of the other.
pub fn tangency_floor<T: Real>(rho: T, escalate: crate::BandWidth) -> T {
    (rho * escalate.at::<T>()).sqrt() / T::from_f64(8.0)
}

#[cfg(test)]
#[allow(clippy::panic)]
mod rows {
    use super::{
        Budget, Exhausted, FLAT_SHARE, PIECE_BUDGET, Step, bisect, bisect_breadth_within,
        bisect_within, halve_along_u,
    };

    /// The longer side is halved, unless the reading hardly varies along it;
    /// a `NaN` leaves the longer. Either side may be `u`, and
    /// the reading's scale changes nothing.
    #[test]
    fn a_rectangle_is_halved_across_the_side_a_reading_is_flat_along() {
        for scale in [1e-9, 1.0, 1e9] {
            for (long, short, flat) in [
                (1.0, 1.0, false),
                (2.0 * FLAT_SHARE, 1.0, false),
                (0.5 * FLAT_SHARE, 1.0, true),
                (0.0, 1.0, true),
                (0.0, 0.0, false),
                (f64::NAN, 1.0, false),
                (0.0, f64::NAN, false),
            ] {
                let (long, short) = (long * scale, short * scale);
                assert_eq!(halve_along_u([long, short], true), !flat, "{long} {short}");
                assert_eq!(halve_along_u([short, long], false), flat, "{long} {short}");
            }
        }
    }

    /// **The two walks read the same pieces in their own order**: one
    /// root's halves named by their path, to depth two.
    #[test]
    fn a_breadth_walk_reads_every_piece_of_a_size_first() {
        let order = |breadth: bool| {
            let mut read = Vec::new();
            let mut budget = Budget::implied_by_depth(1, 2);
            let visit = |path: String| -> Step<String, ()> {
                read.push(path.clone());
                if path.len() == 3 {
                    return Step::Settled;
                }
                Step::Halve(["a", "b"].map(|half| format!("{path}{half}")))
            };
            let roots = [String::from("r")];
            let walked = if breadth {
                bisect_breadth_within(roots, &mut budget, visit)
            } else {
                bisect_within(roots, &mut budget, visit)
            };
            assert!(matches!(walked, Ok(None)));
            read
        };
        assert_eq!(order(false), ["r", "ra", "raa", "rab", "rb", "rba", "rbb"]);
        assert_eq!(order(true), ["r", "ra", "rb", "raa", "rab", "rba", "rbb"]);
    }

    /// **A walk that runs out leaves what it halved for want of**, whatever
    /// its caller makes of [`Exhausted`]; one that settles leaves nothing.
    #[test]
    fn a_walk_that_runs_out_leaves_what_it_halved_for_want_of() {
        use crate::k_stats::{Bracket, Wanting, one_sided};
        let band = crate::Band::new(1e-9, 1e-6).unwrap_or_else(|e| panic!("{e:?}"));
        let run = |reads: usize| {
            let bracket = Bracket::open();
            let visit = |depth: u32| -> Step<u32, ()> {
                if depth == 3 {
                    return Step::Settled;
                }
                let mut wanting = Wanting::default();
                wanting.note(&one_sided(
                    crate::test_support::StandIn::Reading,
                    crate::Margin::of(1e-7),
                    band,
                    "a row's own",
                ));
                Step::HalveWanting([depth + 1; 2], wanting)
            };
            let walked = bisect_within([0], &mut Budget::new(reads), visit);
            (walked.is_ok(), bracket.finish())
        };
        let whole = Budget::implied_by_depth(1, 3).left();
        let (settled, left) = run(whole);
        assert!(settled && left.escalations.is_empty() && left.verdicts.is_empty());
        let (settled, left) = run(whole - 1);
        assert!(!settled && left.escalations.len() == 1 && left.verdicts.is_empty());
    }

    /// **The pieces a walk starts from are not its budget; the ones it
    /// halves are**: a walk that settles every root reads them all, past the
    /// budget's number too, and one that settles nothing reads exactly
    /// [`PIECE_BUDGET`] pieces past them, from one root or from many.
    #[test]
    fn the_budget_walls_the_halving_and_not_the_roots() {
        for roots in [1, 3, PIECE_BUDGET, 2 * PIECE_BUDGET] {
            let mut read = 0;
            let walked = bisect(vec![(); roots], |()| -> Step<(), ()> {
                read += 1;
                Step::Settled
            });
            assert!(matches!(walked, Ok(None)), "{roots} roots");
            assert_eq!(read, roots);
            let mut read = 0;
            let walked = bisect(vec![(); roots], |()| -> Step<(), ()> {
                read += 1;
                Step::Halve([(), ()])
            });
            assert!(matches!(walked, Err(Exhausted)), "{roots} roots halved");
            assert_eq!(read, PIECE_BUDGET + roots);
        }
    }

    /// Walks `roots` pieces, halving every piece above `depth` and
    /// counting halvings, within `budget`: the most a depth- or
    /// halving-capped walk reads.
    fn full(roots: usize, depth: u32, budget: Budget) -> Result<usize, Exhausted> {
        let mut halvings = 0;
        bisect_within(vec![0u32; roots], &mut { budget }, |d| -> Step<u32, ()> {
            if d == depth {
                return Step::Settled;
            }
            halvings += 1;
            Step::Halve([d + 1, d + 1])
        })
        .map(|_| halvings)
    }

    /// **The implied budgets are exact**: a walk that halves every piece
    /// to its cap reads exactly `implied_by_depth` pieces, and the
    /// halvings it spends imply exactly that budget too; one read fewer
    /// exhausts either way.
    #[test]
    fn an_implied_budget_is_the_full_walk_of_its_wall() {
        for (roots, depth) in [(1, 0), (1, 4), (8, 10), (3, 7)] {
            let read = Budget::implied_by_depth(roots, depth).left();
            let halvings = full(roots, depth, Budget::new(read))
                .unwrap_or_else(|_| panic!("{roots}×{depth}: the implied budget binds"));
            assert_eq!(
                Budget::implied_by_halvings(roots, halvings).left(),
                read,
                "{roots}×{depth}: the halvings imply the same reads"
            );
            assert!(
                full(roots, depth, Budget::new(read - 1)).is_err(),
                "{roots}×{depth}: one read fewer exhausts"
            );
        }
    }
}
