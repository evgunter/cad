near-pole-circle, PR 8331: MAJOR 1 built locally; MAJOR 3 measured. Nothing pushed.

MAJOR 1 — local commit 38802e3fd7 on top of c02b6b71e7:
- schedule.rs: best-first. The open piece of greatest count is cut next (ties by creation order). Both halves are asked before either is cut, and the tree settles bottom-up. MAX_PIECE_ASKS stays 2¹².
- A half's count is read as min(its own, ⌈its piece's / 2⌉). That is sound: the piece's bound holds over the half. It makes "a half never asks more than its piece" true for every image kind, so the cuts run in non-rising counts, and past the cap no piece left open asks more than the last one cut. Stated in the module doc and on MAX_PIECE_ASKS, present tense, no numbers.
- Where MAX_COUNT reads: the edge's TOTAL, once the search settles, in Schedule::of (ResolutionOverflow). Pieces' counts are unbounded f64 inside the search.
- Carrier share: read as n on the whole span. `the_carriers_share_is_its_own_count` passes n = 1..2000 exactly, and goes red with the old spelling. Cut pieces' shares sum within [n, n + k] (k = 4…32), asserted.
- Rows:
  (a) `at_a_fine_delta_the_search_finishes_inside_its_budget`: tilted pair d 1e-5 and 1e-6, δ 1e-4. The count under 2¹² equals a 2²⁰ search's, < 4,000 / 5,000 chords, the whole span > 1e7. Slow set, 0.37 s.
  (b) `an_exhausted_search_leaves_no_piece_larger_than_the_last_cut`: the loose near-pole profile at d 1e-9, h 1e-3, cap 2¹⁰. Every open piece ≤ the last cut, total within 5% of finished.
  (+) `a_half_asks_no_more_than_half_its_piece`: an over-reading half (1000/√(2ℓ)) beside the near-pole half. Red without the clamp, measured.
  (+) `an_edges_total_is_what_max_count_caps`: 2²⁴ − 1 meshes, 2²⁴ refuses.
  (c) The side-order row now asserts both faces read the approach (each side > 10⁴ over the whole span). Plateau and switch rows unchanged and green.
- Filed: work/tesslane/a-projected-circles-azimuth-bound-is-loose-away-from-its-pole-approach.md (P2), with the measurement and the tight form, |u′| = |(C − c)⊥ × C′|/ρ². The sibling spline row is in review, so this is a new row.
- mesh, every test including slow, on 38802e3fd7: all pass, no golden moved. The one red was my uncommitted scratch module, since removed.

MAJOR 3 — reproduced on the head; the mechanism measured at the raising site; ONE mechanism for all three families.
- The folded triangle has three corners lying nearly in one meridian plane:
  - a boundary chord a few mrad from the pole that runs along a meridian in 3-D;
  - and a third corner further along that meridian: a lattice node a whole v-row below, or the pole vertex itself.
  Its normal is ⟂ the outward one, so its winding sign is noise.
- Beside 1e-3, δ 1e-1: chord (v 1.565→1.567) to nodes at v 1.18–1.44. Beside 1e-5, δ 7e-2 and 1e-3: a fan of consecutive chords at v 1.5688–1.5702 to one node at v 1.18 / 1.22 / 1.527. Rod gap 1e-6, δ 1e-1: the pole vertex plus consecutive chords at u ≈ 0.96, v 1.30–1.41 (both trees).
- Why the CDT makes them: the sphere arm triangulates in the chart scaled by one 1/cos(mid v) for the whole face (chart_table::trimmed_metric), so near a pole a triangle that is well-shaped in the chart can be edge-on on the sphere.
- The fold point's inserted points (inside_point) land on the same meridian band and remake the edge-on shape, round after round.
- Is it the lane's, older than this unit? Yes:
  - The rod at gap 1e-6, δ 1e-1 folds on the base too.
  - On the base the near-pole circles never reach it, because the uniform schedule is densest exactly within a few mrad of the pole, so its boundary fans boundary-to-boundary there.
  - The tilted pair at d 1e-2…1e-1, δ 3e-1…5e-2 (the base sparse at 40–1,007 points, but not near the pole) folds on neither tree.
- Fold rounds, measured with MAX_FOLD_ROUNDS raised to 20 (scratch):
  - Beside 1e-3, ×3 ops, δ 2e-1…1e-3: all mesh, at most 12 rounds, the δ 1e-1 cell at 205 vertices.
  - Beside 1e-5, ×3, δ 2e-1…1e-3: all mesh, at most 18 rounds (7e-2) and 13 (1e-3).
  - Beside 1e-7, ×3: δ 2e-1, 5e-2, 2e-2 mesh (≤ 3 rounds); δ 1e-1, 7e-2, 5e-3, 1e-3 still fold with all 20 spent.
  - So more rounds is a cover that cures the 1e-3/1e-5 cells and not the 1e-7 ones.
- Cost in triangles where it meshes: the cells cured by rounds carry 200–10,500 vertices, against the base's ~1,800 at 1e-3 and ~31,000+ at 1e-5. Nothing that meshes today changes, since rounds only run where a fold is found.

PROPOSAL for MAJOR 3 (not built): the cure is the lane's CDT plane near a pole, not the schedule.
- (A, preferred) Triangulate a sphere face whose boundary comes within one v-step of a pole in that pole's azimuthal plane: (π/2 − |v|)·(cos u, sin u) for the cap within the step, as the cone arm triangulates in its development.
  - There a chord along a meridian and a node further along it are collinear in the plane too, so the CDT does not make that triangle.
  - It reaches the 1e-7 cells that rounds cannot, and the rod's pole-vertex fans on the base.
  - Cost not yet measured; I would prototype it on these cells and measure triangles and timings before you rule.
- (B, the cover) Raise MAX_FOLD_ROUNDS to 20 (cures 1e-3 and 1e-5 at every δ measured, leaves 1e-7's four δ), and file the remainder on the lane's row.
- Per cell, as it stands:
  - beside 1e-3 δ 1e-1 (×3) and beside 1e-5 δ 7e-2 / 1e-3 (×3): this unit's to cure (the schedule uncovered them), by A, or by B as a cover;
  - beside 1e-7 at δ 1e-1, 7e-2, 5e-3, 1e-3 (×3) and the rod gap 1e-6 δ 1e-1 (both trees): the lane's CDT-plane mechanism, to cure by A or file on its row with these cells.
I need your ruling: prototype A now, or take B and file?
