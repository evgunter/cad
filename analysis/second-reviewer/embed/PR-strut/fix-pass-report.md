STRUT FIX PASS 522e8b3354

`embed/strut-departure`: one commit on top of `e510a51dd3`, pushed. No PR opened and PR 9703's body not edited: the body still says "Filed, P2", "sharp on constant-speed charts" and "module doc's concessions paragraph", so it needs updating before merge.

## Items
1. **review_curved (R1 M1).** I checked it myself at `e510a51dd3`, using R1's probe in a scratch worktree. All four verdicts read `Embedded` (lb 0.04 and 0.4, A∪B and B∪A). They also all read `Embedded` on this branch with on_vertex switched to the sum, and to rootsq.
   - The P2 item `review-curveds-union-…-unmoved-by-the-vertex-gaps-length` is **withdrawn** (deleted). Nothing else cited it.
   - The P1 item is now `status: closed`, `closed: 2026-12-21`, `pr: 9703`. Its "The strut, built" section is replaced by "## Closed (2026-12-21, PR 9703)", which says:
     - review_curved's unions read `Embedded` under both measures;
     - its pin is red on this branch and on main, and that red belongs to GREEN's `main-red-review-curveds-…` and is not fixed here;
     - nothing the item names still refuses.
   - `departure_floor.rs`'s module doc now says the strut's solids and review_curved's are both embedded, so that pin is red (citing GREEN's item).
2. **The upper end is pinned.** New row `presentation_rows::a_vertex_gap_is_decided_at_the_upper_end_of_its_bound`.
   - It reads cone_at(0) over R = (0, 0.2)×(0.5, 1.5) with a gap (d, 0) at slant 1.5, d set so the image is 1.2ε.
   - Its premise is asserted: the image is past the band and the bound's middle is within it.
   - It expects two points.
3. **present_walls' widening is pinned.** New row `presentation_rows::a_two_wall_runs_vertex_gap_is_metred_over_the_cell_widened_to_the_vertex`.
   - It uses the two-spiric torus corner, read in the cell (g(1.3)−0.02, g(1.3)−0.01)×(1.25, 1.35), above the vertex.
   - The other arc is shifted by δ of azimuth, with δ set between the cell's speed bound and the speed at the vertex. The premise is asserted: the image is past the band and the cell-only bound is within it.
   - With δ = 0 the corner is presented; with δ as set, it is not.
4. **Docs.**
   - on_vertex's doc now says: exact on a plane's chart; on a curved chart the partials' box over-reads (a cylinder's (−sin u, cos u) boxed is no unit vector) and the bound tends to the true length as R narrows; the upper end is what is decided.
   - It gives what each caller hands as R: present_walls, the cell widened to the read edge's point; graph_read's widened cell, for leaving_edge, leaves_curve and curve_onward; Presented::jet, for leaves_line and lens_leaves.
   - The past-R sentence now reads: second order where the chart is smooth across that side, nothing bounds it where a net is creased there, and it points at the item 8 file.
   - The cone sentence moved to rect_jet's doc. The P1 item's "sharp on every chart" is gone.
5. **rect_jet's doc** now says the whole line bounds nothing, except that it carries an exactly zero lever to zero (so on_vertex reads a zero gap under it as one point). Pinned by the new row `an_exactly_zero_gap_under_the_whole_lines_jet_is_one_point`: its premise asserts the jet is unbounded; a zero gap reads one point and a 1e-13 gap reads two.
6. **Audit doc.**
   - Row 832 (`self_intersection_corner_vertex`) now gives `‖Φ_u·Δu + Φ_v·Δv‖`, upper end decided, plus chord_on's two quantities, and points at the item 8 file.
   - Sweep of the other `self_intersection_corner_*` rows:
     - `_departs` (831): no drift.
     - `self_intersection_corner` (835) had drifted. Its site list lacked curves_lean and its readers, join_smooth (sine·chord), chord_on's far-end sign and straight_through. Fixed.
     - `_depth`, `_bend` and `_straight` had no rows. Added, checked against bends_onto_face, order_two::depth_within, straight_angle and line_away.
   - The sweep found that straight_through decides |d_l × d_m| (a sine of unit directions) at the linear band with no lever. Filed as P3 `work/embed/straight-through-decides-two-lines-turn-a-sine-at-the-linear-band-with-no-lever.md`.
7. **Non-empty union.** `verdicts` in departure_floor.rs now asserts at least one solid, so each_solid_is_embedded and each_solid_refuses_departure both check it. Both docs say so.
8. **Filed** P3 `work/embed/a-corners-vertex-gap-past-its-rectangles-side-is-read-with-the-rectangles-partials.md`. It gives:
   - R2's kinked net: speed 1 → 1000 at u = 0.5; a 1e-11 gap reads 1e-11 m and one point, while its image is 1e-8 m (10ε);
   - that the same holds under the old measure;
   - the strut's count, 24 of 160 gapped leaving_edge readings past R, 11 of which read one.
9. **One decision, one jet name.**
   - New `fn one_vertex(gap, band)` is the only spelling of `decide(SELF_INTERSECTION_CORNER_VERTEX, …) == Zero`. on_vertex, chord_on (three uses: the vertex distance and y0, y1) and the rows' within_band all call it.
   - The constant's doc covers on_vertex's chart gap and chord_on's distances.
   - The triple is now a **type alias** `RectJet`, not a struct. A struct would churn every rect_jet and speeds reader, and the alias already removes the nine spelled-out triples.
   - The rectangle's jet is named `jet` everywhere (matching Reach::jet and curve_onward's parameter). The curve's `Jet` is now `curve_jet` in leaves_curve, graph_read, and leaving_edge's order-two closure. That closure was a third shadow neither review listed.
10. **span_rows.rs.** Dropped the "(the strut's union … refused on that)" history. The row doc now ends at what it checks.

## Mutants (injective:: 760 rows, gate profile, env switch, all reverted)
| mutant | red rows |
|---|---|
| none | 0 (760/760) |
| sum (author 1, R1, R2 1) | cylinder row, skewed row, zero-gap row; strut row red (pose 0) |
| rootsq (author's "G diagonal", R2 2) | skewed row, zero-gap row; strut row green |
| diag (R1) | skewed row + the same 8 plane, lens and posed rows R1 saw |
| noguard (author 3, R2 6) | 138 = R1's 137 + the two-wall row; the rounding row among them |
| **mid** (R1 mid = R2 7) | upper-end row, two-wall row; strut row green |
| lo (R2 8) | both cone focal rows, upper-end row, two-wall row, zero-gap row |
| **midpartials** (R2 3) | upper-end row, two-wall row, zero-gap row; strut row green |
| **unwidened** (R1, R2 4) | two-wall row; strut row green |
| oneslant (R1, R2 5) | both cone focal rows, `rates_on_rows::the_centred_rate_holds_the_rate_on_every_term`, upper-end row |

mid, R2's 3 and 7, and unwidened are now all red.

## Times (each alone, nextest ci profile, gate env)
- upper-end row 0.007 s
- zero-gap row 0.007 s
- two-wall row 0.021 s
- strut row 3.3 s (slow set, unchanged)

## Ran
- fmt --check on topo, sweep and geom-brep.
- clippy -D warnings, --all-features --all-targets, on topo, sweep and geom-brep.
- rustdoc (`-D warnings -A rustdoc::private_intra_doc_links`, --document-private-items --all-features) on topo, sweep and geom-brep: clean. Without --all-features, geom-brep and topo fail on links that were already broken, none of them in my diff.
- scripts/run-gates.sh: rc 0. A first run against a stale local origin/main tripped reader-door-catches on clearance.rs, which I did not touch; with main fetched it is OK.
- work.py lint: ok.
- injective:: whole: 760/760.
- The strut row on the clean tree: 6/6 Embedded.
- review_curved's verdict probe: under none, sum and rootsq on this branch, and none at e510a51dd3.

Not run: hosted CI, other ε rows, the fast sets whole.
