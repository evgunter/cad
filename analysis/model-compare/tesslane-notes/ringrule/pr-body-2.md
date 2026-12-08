**Not mergeable as it stands (2026-12-08, 06:20Z); the fix is in hand.** Two things, both this PR's:

- **Hosted CI is red on `ec75117cf4a`**: the new plate row does not validate at the ε 1e-6 row (`small_holes_far_from_the_planar_charts_origin_mesh`: the hole of radius 3e-6 escalates `VertexSeparation` there). The implementer had run the default ε only.
- **The review's one MAJOR, demonstrated:** anchoring the sum at the loop's first point loses the exact zero of a retraced ring. Summed about the chart origin a retraced loop cancels exactly; about its first point it does not, so a loop of no area reads a rounding sign. The reviewer measured 370 of 380 retraced rings reading nonzero, 194 of them refusing on the planar lane where main meshes all, and the suite's own retraced-ring face accepted at five of fourteen δ on the chart lane where main refuses at all fourteen. The reviewer found no valid face that refuses (3462 tessellations of thin slots, spiked and many-sided holes).
- **My ruling:** neither anchor is the definition. A loop's orientation is the sign of the exact area of the polygon its points draw, computed exactly: zero for a retraced loop wherever it sits, and the right sign for a ring of any size anywhere. One function, beside `PolygonOrientation`, read by every site. The text below describes the head the review read and is rewritten when the fix lands.

---

**The rule "no ring of a face winds with its outer loop" gets one home that both mesh lanes read before they fill, and the area sum it reads is anchored at the loop so a small ring far from the chart's origin reads its true sign.** Closes `work/tesslane/the-planar-lane-reads-no-ring-orientation.md` (P1) and `work/tesslane/shoelace2-sums-about-the-chart-origin-so-a-thin-face-far-up-a-chart-can-read-the-wrong-orientation.md` (P3). Follows PR 8771, whose reviews found the first.

## What was wrong

- **Two spellings of one rule.** The chart lane refused loops wound against each other up front (`trimmed::trim_orientation`). The planar lane had no such read; PR 8771 gave it a copy that only renamed a failed fill check. So a ring wound with its outer loop and lying outside it meshed on the planar lane (a square of area 16 came back with area 17).
- **The sign both spellings read could be rounding.** `planar::shoelace2` summed about the chart's origin: each term is the size of the loop's distance from the origin squared, while the sum is the loop's area. The implementer stopped, as briefed, before building the up-front read on the planar lane and measured the hazard: a plate [-700, 700]² with a round hole of radius 3e-6 down to 3e-8 near a far corner, 200 valid bodies through the public doors. With the up-front read on the old sum, 58 of the 200 refuse `TrimLoopOrientation`; without it all 200 mesh and pass `check_mesh`. (`planar::chart_frame` puts the chart origin at the outer walk's first point, a corner of the plate.) On main that misread was harmless on the planar lane, since nothing read a ring's sign before the fill; the chart lane has carried the exposure since before the P3 row was filed.

## The change

- **`planar::shoelace2` sums about the polygon's first point.** My ruling on the stop: fix the sum itself rather than add an anchored copy beside it, so the planar lane's winding flip and the chart lane's orientation read get the same cure. Terms are then of the loop's own extent. Its doc says what it guarantees and what it cannot (a loop whose extent is within its coordinates' ulps has no readable sign). No digest or golden moved (the implementer's run of the ci set, goldens included): only the sum's sign reaches a mesh, and no fixture's sign changed.
- **`region::orientation_of`** (a loop's orientation off that sum) and **`region::require_ring_against_outer`** (the rule; `TrimLoopOrientation` where a ring winds as its outer loop does). `trim_orientation` reads through both, its order and its treatment of a loop of no area unchanged. `planar::triangulate_chart` reads the rule first, before any triangulation, on loops that have an orientation; a loop of no area (a slit) meshes as before, and the home's doc says how the two lanes differ there.
- **The planar renaming of PR 8771 is gone**; `require_fill_bounds_face` returns its own refusal. Docs in `region.rs`, `types.rs` and `trimmed.rs` say what is now true.

## What it leaves

- A clockwise island inside a clockwise ring still refuses under the chord words (no ring there has the outer loop's sign). It is pinned as a row so a change of its name is seen; no valid face has a ring inside a ring.
- The chart lane still pays for its rounds before `require_fill_bounds_face` speaks (noted in the closed row; not a defect).
- The P3 row's own witness (a cylinder wall trimmed to a sliver far along its axis) was not built: by the implementer's reading a misread there needs a face far round the turn, for which it found no cheap door. The unit row covers the arithmetic.
- The planar lane does not read its outer loop against the face's sense as the chart lane does on its analytic arms. By the implementer's reading that is not the same missing read (the planar chart's normal is the outer walk's own Newell normal, so the outer sum is positive by construction). Not filed; the reviewer is asked.

## Tests (each with the mutation that reds it, run by the implementer)

- `planar::tests::shoelace2_reads_a_tiny_loop_far_up_the_chart_as_at_the_origin`: red with the anchor removed.
- `a_ring_outside_its_face_refuses::small_holes_far_from_the_planar_charts_origin_mesh`: four of the 58 plates, through the public doors: red with the anchor removed while the up-front read stays.
- `planar::fill_rows::a_ring_wound_with_its_outer_loop_outside_it_refuses_as_orientation` (the area-17 ring): red with the planar up-front read removed.
- `planar::fill_rows::a_clockwise_island_inside_a_clockwise_ring_refuses_as_chords`: pins the input left above.
- The slit and notch rows still mesh.

## Runs

- The implementer, on `ec75117cf4a`: `mesh` ci set 508 of 508, its `budget` set 516 of 516, clippy, fmt and the gates clean. The 200-plate sweep: 0 refusals, 200 pass `check_mesh`. A further 144 tessellations aimed at breaking the anchored sum (holes at the far corner at the smallest radii profile validation admits, the hole's loop started at 12 angles, three δ): 0 refusals.
- Hosted CI on this PR is also the first hosted gate over PR 8771's merged tree (merging cancelled that PR's last run).
- Hosted slow probe (every row of `mesh` and `sweep`, slow sets included): run 47997991825, running. The claim it tests: no face that meshes on main refuses `TrimLoopOrientation` here.

## Review

Single review, FULL (the tier and its reason are in the row). This body is updated with the review and the probe.

🤖 Generated with [Claude Code](https://claude.com/claude-code)

https://claude.ai/code/session_01BJC3B1cF4p5C8uaoTcK91p
