//! **Where an edge's chord points sit along its carrier's parameter.**
//!
//! The chord pass (`chords::tighten`) asks each piece `[a, b]` of an
//! edge's span how many chords it needs ([`PieceAsk::count`]: the most
//! any of its sides and its carrier ask there, each read over that
//! piece alone), and this module answers the pieces the edge is cut
//! into: the **dyadic partition of the span whose total count is
//! least**, a piece cut only at its midpoint `½(a + b)`, each piece
//! chorded uniformly in the parameter at its own count. One piece, the
//! whole span, is among the partitions, so the total is never more
//! than the whole span's own count.
//!
//! **Where the search stops cutting, and what that costs.** A piece is
//! not cut where its count is at most two (two halves ask at least one
//! chord each), or at most [`PIECE_SLACK`] times its
//! [`PieceAsk::floor`], rounded up: the floor is a lower bound on what
//! any partition of the piece asks in total, so such a piece asks at most
//! an eighth more than its least partition, rounded up. Every other
//! piece is cut, and a cut is kept whenever the halves' best partitions,
//! not the halves themselves, ask less than the piece. So a plateau does
//! not stop it: a piece whose count does not drop at one cut and drops
//! at two is still cut twice. The floor is additive the right way (the
//! halves' floors sum to at least the piece's), so it reads every piece
//! the same whatever its depth.
//!
//! **What stops it.** A piece whose midpoint is not strictly inside it
//! in `f64` is a leaf, so the depth is at most the span's binary
//! resolution. A piece whose count does not read (`∞`, no bound on that
//! piece) is a leaf, and its parent keeps its own count. And the search
//! asks at most [`MAX_PIECE_ASKS`] pieces per edge: past that every
//! piece not yet cut is a leaf at its own count. Every leaf is chorded
//! at its own count, so stopping anywhere leaves a schedule that keeps
//! the rule, only finer than the least one.

/// What one piece `[a, b]` of an edge asks.
#[derive(Clone, Copy, Debug)]
pub(crate) struct PieceAsk {
    /// The chords the piece needs, chorded uniformly in the parameter: a
    /// whole number, or `∞` where some side's bound does not read the
    /// piece.
    pub count: f64,
    /// A lower bound on the total any partition of the piece asks: a
    /// side's chart displacement over the piece in its own steps, or the
    /// carrier's own share. Nonnegative, and the halves' floors sum to at
    /// least the piece's.
    pub floor: f64,
}

/// **How near its floor a piece's count may stand and not be cut**,
/// `9/8`: a piece asking at most `⌈9/8 · floor⌉` chords is a leaf, since
/// no partition of it asks fewer than its floor. A choice, of work
/// against chords: each leaf asks at most an eighth more than any
/// partition of it could, rounded up.
pub(crate) const PIECE_SLACK: f64 = 1.125;

/// **The search's work bound**: the pieces one edge's search may ask
/// ([`PieceAsk`]), `2¹²`, so at most `2¹¹` cuts. Each ask reads every
/// side's speed bound over the piece. A choice of work, not a derived
/// number: an edge's search spends asks only on pieces whose count stands
/// above `9/8` of their floor, so one that reaches it has an image whose
/// bound stays loose against its chart displacement over two thousand
/// cuts. Past it, every piece not yet cut keeps its own count, which
/// keeps the rule ([module docs](self)) and is no finer than the whole
/// span's own count.
pub(crate) const MAX_PIECE_ASKS: usize = 1 << 12;

/// The least dyadic partition of `[t0, t1]` ([module docs](self)):
/// pieces `(a, b, count)` in order, the first starting at `t0` and the
/// last ending at `t1`, with the work spent (the asks made).
pub(crate) fn least_partition(
    t0: f64,
    t1: f64,
    budget: &mut usize,
    ask: &mut dyn FnMut(f64, f64) -> PieceAsk,
) -> (f64, Vec<(f64, f64, f64)>) {
    let mut out = Vec::new();
    *budget = budget.saturating_sub(1);
    let whole = ask(t0, t1);
    let total = best((t0, t1), whole, budget, ask, &mut out);
    (total, out)
}

/// The least partition of `[a, b]`, whose own ask is `p`. A cut asks
/// both halves before either is cut further, and only while two asks
/// remain, so the asks made never pass the budget.
fn best(
    (a, b): (f64, f64),
    p: PieceAsk,
    budget: &mut usize,
    ask: &mut dyn FnMut(f64, f64) -> PieceAsk,
    out: &mut Vec<(f64, f64, f64)>,
) -> f64 {
    let m = 0.5 * (a + b);
    let prunes = !p.count.is_finite() || p.count <= 2.0_f64.max((PIECE_SLACK * p.floor).ceil());
    if prunes || *budget < 2 || !(a < m && m < b) {
        out.push((a, b, p.count));
        return p.count;
    }
    *budget -= 2;
    let (left, right) = (ask(a, m), ask(m, b));
    let mark = out.len();
    let split = best((a, m), left, budget, ask, out) + best((m, b), right, budget, ask, out);
    if split < p.count {
        split
    } else {
        out.truncate(mark);
        out.push((a, b, p.count));
        p.count
    }
}

#[cfg(test)]
#[allow(clippy::unwrap_used, clippy::expect_used, clippy::panic)]
mod tests {
    use super::*;

    /// A speed profile `s(t)` with its sup over `[a, b]` read exactly at
    /// the nearest point to `peak` (a single extremum), chorded at step
    /// `h`: the piece's count, and its floor from the exact integral.
    fn peaked(peak: f64, width: f64, h: f64) -> impl FnMut(f64, f64) -> PieceAsk {
        let s = move |t: f64| 1.0 / ((t - peak).abs() + width);
        let integral = move |a: f64, b: f64| {
            let g = |t: f64| (t - peak).signum() * ((t - peak).abs() + width).ln();
            g(b) - g(a)
        };
        move |a, b| {
            let near = peak.clamp(a, b);
            PieceAsk {
                count: (s(near) * (b - a) / h).ceil().max(1.0),
                floor: integral(a, b) / h,
            }
        }
    }

    /// **A plateau one cut deep is cut through.** The extremum sits on
    /// the first midpoint, so both halves keep the whole span's sup and
    /// one cut lowers nothing (`c(L) + c(R) ≥ c`); a second cut drops the
    /// outer quarters. The search cuts on, to the least partition, which
    /// is far below the whole span's count.
    #[test]
    fn a_plateau_one_cut_deep_is_cut_through() {
        let mut ask = peaked(0.5, 1e-4, 0.1);
        let whole = ask(0.0, 1.0).count;
        let halves = ask(0.0, 0.5).count + ask(0.5, 1.0).count;
        assert!(halves >= whole, "the plateau: {halves} against {whole}");
        let mut budget = MAX_PIECE_ASKS;
        let (total, pieces) = least_partition(0.0, 1.0, &mut budget, &mut ask);
        assert!(total * 20.0 < whole, "cut through: {total} against {whole}");
        assert_eq!(pieces.first().unwrap().0, 0.0);
        assert_eq!(pieces.last().unwrap().1, 1.0);
        assert!(pieces.windows(2).all(|w| w[0].1 == w[1].0), "contiguous");
        assert_eq!(total, pieces.iter().map(|p| p.2).sum::<f64>());
    }

    /// An arc passing a pole at distance `d` at parameter `at`, read at
    /// step `h`: its azimuth speed `1/√(d² + (t − at)²)`, a piece's count
    /// its sup over the piece, its floor the exact integral.
    fn near_pole(at: f64, d: f64, h: f64) -> impl FnMut(f64, f64) -> PieceAsk {
        move |a, b| {
            let near = at.clamp(a, b) - at;
            let sup = 1.0 / d.hypot(near);
            PieceAsk {
                count: (sup * (b - a) / h).ceil().max(1.0),
                floor: (((b - at) / d).asinh() - ((a - at) / d).asinh()) / h,
            }
        }
    }

    /// **Where the approach falls against the cuts moves the count by
    /// less than a quarter.** The near-pole profile at `d = 10⁻⁶` slid
    /// through 512 phases across the span's middle eighth, which crosses
    /// cuts of every depth from the fourth. The least partition's total
    /// moves with the phase, since which pieces neighbour the approach
    /// does; its spread is held under a quarter of its least. What that
    /// rests on: at every phase the approach is closed in from both sides
    /// by a chain of pieces each at least its own length from it, so the
    /// phase changes only how the levels' pieces split between the two
    /// chains, one piece a level at most.
    #[test]
    fn the_approachs_phase_against_the_cuts_moves_the_count_by_under_a_quarter() {
        let (d, h) = (1e-6, 0.1);
        let totals: Vec<f64> = (0..512)
            .map(|k| {
                let at = 0.4375 + 0.125 * f64::from(k) / 512.0;
                let mut budget = MAX_PIECE_ASKS;
                least_partition(0.0, 1.0, &mut budget, &mut near_pole(at, d, h)).0
            })
            .collect();
        let least = totals.iter().copied().fold(f64::INFINITY, f64::min);
        let most = totals.iter().copied().fold(0.0, f64::max);
        let uniform = near_pole(0.5, d, h)(0.0, 1.0).count;
        assert!(most < 1.25 * least, "spread {least}..{most}");
        assert!(
            most * 1000.0 < uniform,
            "graded {most} against uniform {uniform}"
        );
    }

    /// **A cut is kept only where it asks strictly fewer.** The span asks
    /// 10, its halves 5 and `right`, and anything shorter 100. With the
    /// halves one chord under the span the cut is kept; with them equal
    /// to it the span stays one piece, so a tie goes uncut.
    #[test]
    fn a_cut_is_kept_one_chord_under_and_a_tie_stays_uncut() {
        for (right, pieces) in [(4.0, 2), (5.0, 1)] {
            let mut ask = |a: f64, b: f64| PieceAsk {
                count: if b - a == 1.0 {
                    10.0
                } else if b - a < 0.5 {
                    100.0
                } else if a == 0.0 {
                    5.0
                } else {
                    right
                },
                floor: 0.0,
            };
            let mut budget = MAX_PIECE_ASKS;
            let (total, cut) = least_partition(0.0, 1.0, &mut budget, &mut ask);
            assert_eq!(
                (total, cut.len()),
                (5.0 + right.min(5.0), pieces),
                "right half {right}"
            );
        }
    }

    /// **The whole span is a partition**: a flat profile is never cut,
    /// at one ask, and a profile cut anywhere asks no more than its
    /// whole span.
    #[test]
    fn a_flat_profile_is_one_piece_at_one_ask() {
        let mut ask = |a: f64, b: f64| PieceAsk {
            count: ((b - a) * 37.0).ceil(),
            floor: (b - a) * 37.0,
        };
        let mut budget = MAX_PIECE_ASKS;
        let (total, pieces) = least_partition(0.0, 1.0, &mut budget, &mut ask);
        assert_eq!((total, pieces.len()), (37.0, 1));
        assert_eq!(budget, MAX_PIECE_ASKS - 1, "one ask");
    }

    /// **Exhausting the budget leaves a schedule that keeps the rule.** A
    /// piece asks its length's worth but floors at nothing, so nothing
    /// prunes and the search cuts until the budget runs out: every piece
    /// it leaves is chorded at its own count, and the total is between
    /// the least partition's and the whole span's.
    #[test]
    fn an_exhausted_search_keeps_every_piece_at_its_own_count() {
        let mut asks = 0usize;
        let mut ask = |a: f64, b: f64| {
            asks += 1;
            PieceAsk {
                count: ((b - a) * 1e6).ceil() + 1.0,
                floor: 0.0,
            }
        };
        let mut budget = MAX_PIECE_ASKS;
        let (total, pieces) = least_partition(0.0, 1.0, &mut budget, &mut ask);
        assert!(
            budget < 2 && asks == MAX_PIECE_ASKS - budget,
            "the budget is reached and kept: {asks} asks, {budget} left"
        );
        assert!(
            total <= 1e6 + 1.0,
            "never more than the whole span: {total}"
        );
        for &(a, b, c) in &pieces {
            assert!(c >= ((b - a) * 1e6).ceil(), "a piece at its own count");
        }
    }
}
