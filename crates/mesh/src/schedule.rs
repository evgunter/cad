//! **Where an edge's chord points sit along its carrier's parameter.**
//!
//! The chord pass (`chords::tighten`) asks each piece `[a, b]` of an
//! edge's span how many chords it needs ([`PieceAsk::count`]: the most
//! any of its sides and its carrier ask there, each read over that
//! piece alone), and this module answers the pieces the edge is cut
//! into. **The schedule is a dyadic partition of each root (the span,
//! or its sub-arcs), each piece chorded uniformly in the parameter at
//! its own count, never more chords in all than the roots' own counts;
//! where the search finishes inside its budget, it is the least such
//! partition under the pieces' asks as the search reads them (each half
//! at most half its piece, below), and where it does not, no piece it
//! leaves uncut asks more than the last piece it cut.** A piece is cut
//! only at its midpoint `½(a + b)`.
//!
//! **Where the search stops cutting.** A piece is not cut where its
//! count is at most two (two halves ask at least one chord each), or at
//! most its [`PieceAsk::floor`] rounded up: the floor is a lower bound on
//! what any partition of the piece asks in total, and a total is a whole
//! number, so no partition of such a piece asks fewer. Every other
//! piece is cut, and a cut is kept whenever the halves' best partitions,
//! not the halves themselves, ask less than the piece. So a plateau does
//! not stop it: a piece whose count does not drop at one cut and drops
//! at two is still cut twice. The floor is additive the right way (the
//! halves' floors sum to at least the piece's), so it reads every piece
//! the same whatever its depth.
//!
//! **The order of the cuts.** The search cuts the open piece of
//! greatest count next (pieces of equal count in the order they were
//! made), asking both halves of a piece before it cuts either, and settles
//! the tree bottom-up once it stops. A half never asks more than its
//! piece: its count is the lesser of its own and half its piece's, rounded
//! up, which is a count for the half, since every bound that holds over
//! the piece holds over the half. So the pieces are cut in an order of
//! counts that never rises.
//!
//! **What stops it.** The search asks at most [`MAX_PIECE_ASKS`] pieces
//! per edge, its roots counted, and that is its work bound. Past it,
//! every piece not yet cut is a leaf at its own count, and none of them
//! asks more than the last piece the search cut: the pieces of every
//! root are one frontier, so the work runs out on the smallest pieces the
//! search would have cut, never on one side of the edge or one sub-arc
//! before another. A piece whose midpoint is not strictly inside it in
//! `f64` is a leaf, and so is a root whose count does not read (`∞`, no
//! bound on it). A half whose count does not read takes half its piece's,
//! as every half's count is at most that: the piece's count holds over
//! the half. Every leaf is
//! chorded at its own count, so stopping anywhere leaves a schedule that
//! keeps the rule, no finer than its roots' own counts.
//!
//! **What bounds an edge's chords.** Nothing here: the partition's total
//! is what the edge needs, and `sizing::MAX_COUNT` caps it
//! (`chords::Schedule::of` refuses `ResolutionOverflow` past it). The face
//! the edge bounds lays its own lattice at the same δ, and that lattice,
//! not its boundary, sets what the face's triangulation holds.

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

/// **The search's work bound**: the pieces one edge's search may ask
/// ([`PieceAsk`]), its roots counted, `2¹²`, so under `2¹¹` cuts. Each ask
/// reads every side's speed bound over the piece. A choice of work, not a
/// derived number. The cuts go to the pieces of greatest count first, so
/// what the bound leaves uncut asks no more than the last piece cut
/// ([module docs](self), "What stops it"). A circle passing a sphere's
/// pole at a fine δ reaches it (`chords::tests::at_a_fine_delta_…`).
pub(crate) const MAX_PIECE_ASKS: usize = 1 << 12;

/// A search's answer ([`partition`]).
#[derive(Debug)]
pub(crate) struct Partition {
    /// The pieces' total count.
    pub total: f64,
    /// Pieces `(a, b, count)` in order, root by root, each root's first
    /// starting where the root does and its last ending where it does.
    pub pieces: Vec<(f64, f64, f64)>,
    /// The pieces the search asked ([`PieceAsk`]), the roots counted.
    pub asks: usize,
}

/// The dyadic partition of each root `(a, b, ask)` ([module docs](self)),
/// searched as one frontier over all of them, at most `budget` asks in
/// all, the roots' own counted. A refusal of `ask` is the search's.
pub(crate) fn partition<E>(
    roots: &[(f64, f64, PieceAsk)],
    budget: usize,
    ask: &mut dyn FnMut(f64, f64) -> Result<PieceAsk, E>,
) -> Result<Partition, E> {
    struct Node {
        span: (f64, f64),
        p: PieceAsk,
        halves: Option<(usize, usize)>,
    }
    fn settle(nodes: &[Node], i: usize, out: &mut Vec<(f64, f64, f64)>) -> f64 {
        let (span, own) = (nodes[i].span, nodes[i].p.count);
        let Some((l, r)) = nodes[i].halves else {
            out.push((span.0, span.1, own));
            return own;
        };
        let mark = out.len();
        let split = settle(nodes, l, out) + settle(nodes, r, out);
        if split < own {
            split
        } else {
            out.truncate(mark);
            out.push((span.0, span.1, own));
            own
        }
    }
    let mut nodes: Vec<Node> = roots
        .iter()
        .map(|&(a, b, p)| Node {
            span: (a, b),
            p,
            halves: None,
        })
        .collect();
    // Greatest count first; of equal counts, the one made first. Counts
    // are nonnegative, so their bits order as they do.
    let mut open: std::collections::BinaryHeap<_> = nodes
        .iter()
        .enumerate()
        .map(|(i, n)| (n.p.count.to_bits(), core::cmp::Reverse(i)))
        .collect();
    let mut left = budget.saturating_sub(roots.len());
    while let Some((_, core::cmp::Reverse(i))) = open.pop() {
        let ((a, b), p) = (nodes[i].span, nodes[i].p);
        let m = 0.5 * (a + b);
        let leaf =
            !p.count.is_finite() || p.count <= 2.0_f64.max(p.floor.ceil()) || !(a < m && m < b);
        if leaf {
            continue;
        }
        // A cut asks both its halves, or is not made.
        let Some(after) = left.checked_sub(2) else {
            break;
        };
        left = after;
        let half = (0.5 * p.count).ceil();
        let n = nodes.len();
        for (k, span) in [(a, m), (m, b)].into_iter().enumerate() {
            let mut q = ask(span.0, span.1)?;
            q.count = q.count.min(half);
            nodes.push(Node {
                span,
                p: q,
                halves: None,
            });
            open.push((q.count.to_bits(), core::cmp::Reverse(n + k)));
        }
        nodes[i].halves = Some((n, n + 1));
    }
    let mut pieces = Vec::new();
    let total = (0..roots.len())
        .map(|r| settle(&nodes, r, &mut pieces))
        .sum();
    Ok(Partition {
        total,
        pieces,
        asks: nodes.len(),
    })
}

#[cfg(test)]
#[allow(clippy::unwrap_used, clippy::expect_used, clippy::panic)]
mod tests {
    use super::*;

    /// One root `[t0, t1]`, asked first, searched at `budget` asks.
    fn search(
        t0: f64,
        t1: f64,
        budget: usize,
        ask: &mut dyn FnMut(f64, f64) -> PieceAsk,
    ) -> Partition {
        let root = ask(t0, t1);
        partition::<std::convert::Infallible>(&[(t0, t1, root)], budget, &mut |a, b| Ok(ask(a, b)))
            .unwrap()
    }

    /// **Every piece keeps the premise**: its count is at least its
    /// floor, the chart displacement across it in steps, which no
    /// partition of it covers in fewer chords. A half's cap at half its
    /// parent's count cannot break it: the parent's count is at least its
    /// sup speed times its length over the step, half of which bounds the
    /// half's displacement.
    fn keeps(found: &Partition, ask: &mut dyn FnMut(f64, f64) -> PieceAsk) {
        for &(a, b, c) in &found.pieces {
            let floor = ask(a, b).floor;
            assert!(
                c >= floor * (1.0 - 1e-12),
                "[{a}, {b}] at {c} chords, under its displacement {floor}"
            );
        }
    }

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
    /// outer quarters. The search cuts on, to a partition, which
    /// is far below the whole span's count.
    #[test]
    fn a_plateau_one_cut_deep_is_cut_through() {
        let mut ask = peaked(0.5, 1e-4, 0.1);
        let whole = ask(0.0, 1.0).count;
        let halves = ask(0.0, 0.5).count + ask(0.5, 1.0).count;
        assert!(halves >= whole, "the plateau: {halves} against {whole}");
        let found = search(0.0, 1.0, MAX_PIECE_ASKS, &mut ask);
        keeps(&found, &mut ask);
        let Partition { total, pieces, .. } = found;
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
    /// cuts of every depth from the fourth. The partition's total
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
                let found = search(0.0, 1.0, MAX_PIECE_ASKS, &mut near_pole(at, d, h));
                keeps(&found, &mut near_pole(at, d, h));
                found.total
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
            let Partition {
                total, pieces: cut, ..
            } = search(0.0, 1.0, MAX_PIECE_ASKS, &mut ask);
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
        let Partition {
            total,
            pieces,
            asks,
        } = search(0.0, 1.0, MAX_PIECE_ASKS, &mut ask);
        assert_eq!((total, pieces.len()), (37.0, 1));
        assert_eq!(asks, 1, "the root's ask alone");
    }

    /// An arc passing a pole at distance `d` at parameter `at`, its
    /// azimuth bound read at step `h` as a projected circle's is: its
    /// speed over its least distance from the axis, `1/√(d² + x²)` at the
    /// piece's nearest point, while the floor is the true turn,
    /// `atan(x/d)` across the piece, far below the bound away from the
    /// approach.
    fn loose_near_pole(at: f64, d: f64, h: f64) -> impl FnMut(f64, f64) -> PieceAsk {
        move |a, b| {
            let sup = 1.0 / d.hypot(at.clamp(a, b) - at);
            PieceAsk {
                count: (sup * (b - a) / h).ceil().max(1.0),
                floor: (((b - at) / d).atan() - ((a - at) / d).atan()) / h,
            }
        }
    }

    /// **Exhausting the budget leaves no piece larger than the last one
    /// cut, and a total near the least.** The loose near-pole profile at
    /// `d = 10⁻⁹`, step `10⁻³`, whose least partition takes some 58,000
    /// asks, searched with 2¹⁰, which it spends and does not overspend.
    /// Every piece the search asked and left open
    /// (not cut, not a leaf by its count or its floor) asks no more than
    /// the last piece it cut, each count read as the search reads it, at
    /// most half its piece's; and the total is within a twentieth of the
    /// finished search's, where a search cutting left first leaves the
    /// rest of the span at its uniform count.
    #[test]
    fn an_exhausted_search_leaves_no_piece_larger_than_the_last_cut() {
        use std::collections::HashMap;
        let (at, d, h) = (0.4498, 1e-9, 1e-3);
        let finished = search(0.0, 1.0, 1 << 20, &mut loose_near_pole(at, d, h));
        assert!(finished.asks + 2 < 1 << 20, "the reference search finishes");
        let mut asked: HashMap<(u64, u64), PieceAsk> = HashMap::new();
        let mut profile = loose_near_pole(at, d, h);
        let mut ask = |a: f64, b: f64| {
            let p = profile(a, b);
            asked.insert((a.to_bits(), b.to_bits()), p);
            p
        };
        let capped = search(0.0, 1.0, 1 << 10, &mut ask);
        keeps(&capped, &mut loose_near_pole(at, d, h));
        assert!(
            capped.asks + 2 > 1 << 10 && capped.asks <= 1 << 10,
            "the budget runs out, and is not overspent: {} asks",
            capped.asks
        );
        let read = |a: f64, b: f64| asked.get(&(a.to_bits(), b.to_bits())).copied();
        // Each asked piece as the search reads it (at most half its
        // piece), split into the pieces it cut and those it left open.
        let (mut walk, mut cut, mut open) =
            (vec![((0.0, 1.0), f64::INFINITY)], Vec::new(), Vec::new());
        while let Some(((a, b), parent)) = walk.pop() {
            let p = read(a, b).expect("an asked piece");
            let count = p.count.min((0.5 * parent).ceil());
            let m = 0.5 * (a + b);
            if let (Some(_), Some(_)) = (read(a, m), read(m, b)) {
                cut.push(count);
                walk.extend([((a, m), count), ((m, b), count)]);
            } else if count > 2.0_f64.max(p.floor.ceil()) {
                open.push(count);
            }
        }
        let last_cut = cut.iter().copied().fold(f64::INFINITY, f64::min);
        for &count in &open {
            assert!(
                count <= last_cut,
                "an open piece asks {count}, past {last_cut}"
            );
        }
        assert!(!open.is_empty(), "the search stopped with pieces open");
        assert!(
            capped.total <= 1.05 * finished.total,
            "capped {} against finished {}",
            capped.total,
            finished.total
        );
    }

    /// **A half asks no more than half its piece.** The span's left half
    /// over-reads, a piece of length `ℓ` asking `1000/√(2ℓ)`, more the
    /// smaller it is (a bound read looser on a half than on its piece), and
    /// its right half is the loose near-pole profile. Read at half its
    /// piece, an over-reading piece's count falls as it is cut, so it
    /// stops taking the budget once it asks less than the right half's open
    /// pieces, and a budget of 2¹⁰ ends within a twentieth of the finished
    /// search. Read at its own count, it would stay the greatest open count
    /// and take every cut.
    #[test]
    fn a_half_asks_no_more_than_half_its_piece() {
        let near_pole = |_: ()| loose_near_pole(0.75, 1e-6, 1e-3);
        let profile = |mut right: Box<dyn FnMut(f64, f64) -> PieceAsk>| {
            move |a: f64, b: f64| {
                let over = PieceAsk {
                    count: (1000.0 / (2.0 * (b - a)).sqrt()).ceil(),
                    floor: 0.0,
                };
                if b <= 0.5 {
                    over
                } else if a >= 0.5 {
                    right(a, b)
                } else {
                    let r = right(0.5, b);
                    PieceAsk {
                        count: over.count.max(r.count),
                        floor: r.floor,
                    }
                }
            }
        };
        // The least partition: the left half uncut at 1000, the right half
        // searched on its own.
        let least = 1000.0 + search(0.5, 1.0, 1 << 20, &mut near_pole(())).total;
        let capped = search(0.0, 1.0, 1 << 10, &mut profile(Box::new(near_pole(()))));
        assert!(
            capped.asks + 2 > 1 << 10 && capped.asks <= 1 << 10,
            "the budget runs out, and is not overspent: {} asks",
            capped.asks
        );
        assert!(
            capped.total <= 1.05 * least,
            "capped {} against the least {least}",
            capped.total
        );
    }

    /// **One budget, one frontier over every root.** Two sub-arcs: the
    /// first's count falls slowly as it is cut (`2000·ℓ^0.9`, a cut never
    /// kept), the second is the loose near-pole profile. Searched as one
    /// frontier at 2¹⁰ asks, the second is cut as though alone, within a
    /// twentieth of its finished search, and the first is left one piece.
    /// Searched root after root, the first would spend the budget and
    /// leave the second at its whole count.
    #[test]
    fn a_later_sub_arc_is_cut_though_an_earlier_one_could_spend_the_budget() {
        let slow = |a: f64, b: f64| PieceAsk {
            count: (2000.0 * (b - a).powf(0.9)).ceil(),
            floor: 0.0,
        };
        let mut near = loose_near_pole(0.75, 1e-6, 1e-3);
        let alone = search(0.5, 1.0, 1 << 20, &mut loose_near_pole(0.75, 1e-6, 1e-3));
        let roots = [(0.0, 0.5, slow(0.0, 0.5)), (0.5, 1.0, near(0.5, 1.0))];
        let both = partition::<std::convert::Infallible>(&roots, 1 << 10, &mut |a, b| {
            Ok(if b <= 0.5 { slow(a, b) } else { near(a, b) })
        })
        .unwrap();
        let second: f64 = both.pieces.iter().filter(|p| p.0 >= 0.5).map(|p| p.2).sum();
        assert!(
            second <= 1.05 * alone.total,
            "the second sub-arc asks {second} against {} alone",
            alone.total
        );
        assert_eq!(
            both.pieces.iter().filter(|p| p.1 <= 0.5).count(),
            1,
            "the first sub-arc stays one piece"
        );
    }

    /// **A half whose count does not read takes half its piece's.** A
    /// root of count 8 whose right half asks `∞` (no bound reads there)
    /// and whose left half asks 3: the right half is one piece at 4, half
    /// its root's count, the left one at 3, and the total is 7, finite.
    ///
    /// *Breaks if* an unread half keeps `∞` (the total is then infinite)
    /// or is dropped from the partition.
    #[test]
    fn a_half_whose_count_does_not_read_takes_half_its_pieces() {
        let found = search(0.0, 1.0, 64, &mut |a, b| PieceAsk {
            count: if (a, b) == (0.0, 1.0) {
                8.0
            } else if a >= 0.5 {
                f64::INFINITY
            } else {
                3.0
            },
            floor: 0.0,
        });
        assert_eq!(found.pieces, vec![(0.0, 0.5, 3.0), (0.5, 1.0, 4.0)]);
        #[allow(clippy::float_cmp)]
        let finite = found.total == 7.0;
        assert!(finite, "the total is the pieces', finite: {}", found.total);
    }
}
