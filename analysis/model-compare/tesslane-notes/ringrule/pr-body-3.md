**A loop's orientation is now the sign of the exact area of the polygon its points draw, and the rule "no ring of a face winds with its outer loop" has one home that both mesh lanes read before they fill.** Closes `work/tesslane/the-planar-lane-reads-no-ring-orientation.md` (P1) and `work/tesslane/shoelace2-sums-about-the-chart-origin-so-a-thin-face-far-up-a-chart-can-read-the-wrong-orientation.md` (P3). Follows PR 8771, whose reviews found the first.

## What was wrong

- **Two spellings of one rule.** The chart lane refused loops wound against each other up front (`trimmed::trim_orientation`). The planar lane had no such read; PR 8771 gave it a copy that only renamed a failed fill check. So a ring wound with its outer loop and lying outside it meshed on the planar lane (a square of area 16 came back with area 17).
- **The sign both spellings read could be rounding.** `planar::shoelace2` summed in floats about the chart's origin: each term is the size of the loop's distance from the origin squared, while the sum is the loop's area. The implementer stopped, as briefed, before putting an up-front read on that sum and measured it: a plate [-700, 700]² with a round hole of radius 3e-6 down to 3e-8 near a far corner, 200 valid bodies through the public doors. With the up-front read on the old sum 58 of the 200 refuse `TrimLoopOrientation`; without it all 200 mesh. On main that misread was harmless on the planar lane (nothing read a ring's sign before the fill); the chart lane has carried the exposure since before the P3 row was filed.

## The change

- **`geom_brep::PolygonOrientation::of_polygon(&[[f64; 2]]) -> Option<Self>`**: the sign of the exact area of the polygon the float points draw, `None` where that area is zero or a coordinate is not finite. It is computed on `geom_core::exact::Expansion` (the kernel's existing error-free arithmetic; no new dependency). So a small ring far from the origin reads its true sign, and a loop that retraces itself reads none wherever it sits and however it is chorded.
- **Every reader in `mesh` goes through it**: `trim_orientation` (chart lane), the planar lane's new up-front ring read at the top of `planar::triangulate_chart`, and the planar winding flip (now `outer == Some(Clockwise)`, one read of one fact). `planar::shoelace2` is gone from `src`.
- **`region::require_ring_against_outer`** is the rule's one home: `TrimLoopOrientation` where a ring winds as its outer loop does. The planar renaming PR 8771 added is gone; `require_fill_bounds_face` returns its own refusal.
- Docs in `region.rs`, `types.rs`, `trimmed.rs` and `planar.rs` say what is now true ("exact area is zero" in place of "the sum is exactly zero").

**How it got here.** My first ruling on the stop was to anchor the float sum at the loop's first point. The first review showed that this trades one defect for another (below), so the second ruling replaced the float sum with the exact sign. Neither anchor is the definition; the exact area is.

## What it costs

About 70 ns a point in release and 0.38 µs in debug (the implementer's microbench on circle loops), one call a loop a face. The largest loop `mesh`'s ci set reads has 234,234 points: 16 ms release against 0.43 ms for the float sum. The ci set's wall time and the budget job's did not move measurably, so there is no float filter in front of it.

## What it leaves

- **Each lane keeps its own walk over the rings.** The chart lane stops at the first loop with no orientation (`Ok(None)`, the constraint pass then names the refusal); the planar lane skips such a loop and reads the rest. The home's doc says so. Not unified here: what a loop of no area should do is not this unit's question.
- **A clockwise island inside a clockwise ring still refuses under the chord words**, which name δ, and no δ cures it. Pinned as a row, and filed: `work/tesslane/a-ring-nested-in-a-ring-refuses-under-the-chord-words.md` (P4). No valid face has a ring inside a ring.
- **No body through the public doors witnesses the chart lane's half** (the P3 row's cylinder sliver far along its axis); the function's own rows and the retraced-ring face cover it.
- **The planar lane does not read its outer loop against the face's sense** as the chart lane does on its analytic arms. That is deliberate and already written down (the planar chart's normal is the outer walk's own Newell normal; tier 3's `LoopRoleInverted` is the guard). Both the implementer and the reviewer read it so; no row.
- **Other crates' float area sums about the origin** are left to their crates: `topo` `review_m1_pr2::signed_area`, `step-import` `chart::signed_area`, four `sweep` test helpers, `demos/tour` `uvdump`. In `mesh`, `planar_pinch_rows` keeps one for an area (no sign read), and `lift_probes` now reads signs through `of_polygon`.

## Tests (each with the mutation that reds it, run by the implementer)

- `geom-brep` `polygon_orientation::tests`: a tiny loop far from the origin reads its sign; 380 retraced loops (2 to 39 chords at 10 places) all read none; a near-slit one ulp either side reads its sign; a non-finite or pointless polygon reads none. The origin float sum reds the first and third; the first-point float sum reds the second.
- `faces_that_bound_no_region::a_face_holding_a_retraced_ring_refuses_for_its_orientation` now runs seven δ, among them the five where the first-point sum accepted the face; `a_spline_lamina_bounds_no_region_and_refuses` runs the same seven. Both moved to the slow filter (0.52 s and 0.35 s).
- `planar::fill_rows`: a retraced ring meshes as its square (8 places); the area-17 ring refuses as orientation; the island in a ring refuses as chords; the notch and slit rows still mesh.
- `a_ring_outside_its_face_refuses::small_holes_far_from_the_planar_charts_origin_mesh`: four of the 58 plates through the public doors, at the default ε and at 1e-12. At ε 1e-6 and above it stands down with a printed line: the smallest hole that validates there (2e-5) is above the band the float sum misreads (the implementer measured 600 such plates, all read right), so there is no witness to build.

## Runs

- Hosted gate on `85fad62c410`: GATE_PLACEHOLDER. It is also the first hosted gate over PR 8771's merged tree (merging cancelled that PR's last run). The first head, `ec75117cf4a`, was red on this PR's own plate row at ε 1e-6; the implementer had run the default ε only.
- The implementer, on `85fad62c410`: `mesh` ci set 506 of 506, its `budget` set 514 of 514, `geom-brep` ci set 2859 of 2859, the touched test files at ε 1e-9, 1e-6 and 1e-12 (48 of 48 each), clippy, fmt and the gates clean. The 200-plate sweep: 0 refusals. 144 further tessellations aimed at breaking the read: 0 refusals.
- Hosted slow probe (every row of `mesh` and `sweep`, slow sets included): run 48005356730, PROBE_PLACEHOLDER.

## Review

Single review, FULL, twice by one reviewer (the tier and its reason are in the row).

- **First, on `ec75117cf4a`: not mergeable, one MAJOR, demonstrated.** Anchoring the float sum at the loop's first point loses the exact zero of a retraced ring: 370 of 380 retraced rings read nonzero, 194 of them refuse on the planar lane where main meshes all, and the suite's own retraced-ring face was accepted at five of fourteen δ on the chart lane where main refuses at all fourteen. The row passed only because it ran two δ. The reviewer found no valid face that refuses (3462 tessellations of thin slots, spiked and many-sided holes on four sketch planes).
- **Delta, on `85fad62c410`:** DELTA_PLACEHOLDER

🤖 Generated with [Claude Code](https://claude.com/claude-code)

https://claude.ai/code/session_01BJC3B1cF4p5C8uaoTcK91p
