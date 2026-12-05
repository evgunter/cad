# PR 7615 — supplement to the delta interim findings (ruled 04:46Z 2026-12-05)

Both delta reports are in: both APPROVE-WITH-FIXES, no MAJOR. Notes A–G of
`PR-7615-delta-interim-findings.md` stand. This file adds what the final reports
brought. All of it rides the one push you are preparing; nothing here asks for a
second push. Where an item costs more than its note says, stop and tell me.

## Additions to A–G

- **A (builder exists).** Second reviewer's builders, all valid at tier 2 and 3
  and watertight at δ 2 … 1e-3: wrap-edge caps y ≥ 0, 0.3, 0.5, 0.8, 0.95, 0.99,
  a cone cap, the one-face ball. The false sentence is in three places:
  `mesh/tests/loops_the_meridian_guard_admits.rs:36-38`, the tracker row
  `mesh-walk-refuses-a-face-holding-a-lone-ring.md` (condition 2), the PR body.
- **B (`CORRECTED`).** Per-face on the reviewed head: of the six cells only the
  bar 0.6 (10 points) and the two δ 1e-3 cells (1 each) are corrections. Two
  notches at δ 0.1 (2), the comb (10), the bar 0.9 (8) get their points from the
  shared-side cure: one structural rebuild, zero rounds. The four cone faces
  (`a_cone_face_keeps_no_side_its_plane_neighbour_can_make`,
  `a_ringless_cone_face_near_its_apex_meshes_sound`, δ 5e-3, 25 → 26 triangles)
  are one more shared-side point, no round. Re-read on the integrated tree and
  name each cell by the mechanism that actually adds its points.
- **C.** The reviewer's attempt trace for face 6v1 (mesher δ 5e-3): fold (worst
  0.952 δ), correction (1.762 δ), fold five times, `FoldedTriangle`. Read this
  face first on the integrated tree.
- **E (rectangle lane's refusal).** Two arms. *At a vertex*: held by the 65
  strutted-cap cells only. *On a constraint*: the reviewer argues no valid face
  reaches it (the polygon is its box bitwise, so a free side's chart middle has a
  boundary coordinate only if both ends do, which makes it a boundary side); it
  runs only under the constraint-preferred mutant, where it refuses typed. If
  your hour finds no valid body for the at-a-vertex arm either, say so in the
  doc of each arm with the argument, and keep the refusal typed. Do not assert
  what the argument does not cover.
- **F and G (the forcing seam).** The reviewer's cells, all valid bodies, none
  reached by a natural first guess: (i) the ball and the one-face ball with
  `first_guess` ≥ 4× and the budget at ZERO panic in the census (23 cells: the
  seam alone, no correction); (ii) a wrap cap y ≥ 0.8 at δ 0.1, 8× and 10×,
  trips `curved`'s fan assertion (nu = 1) only when corrected, and refuses
  typed when not. G's ruling stands (the seam scales rims and grid together, or
  its doc states the range it is sound on and the row stays inside it); (ii) is
  F's cell. A test seam may not panic on a valid body inside its documented
  range.

## New items

- **H.** `correction::chart_centroid`'s doc hands its premise ("how far down
  f64") to a consumer, `trimmed::TrimmedFace::inside_point`. State the premise
  in `correction`; the consumer cites it, not the reverse.
- **I. The rule's property row is a fit to one cell.**
  `trimmed::tests::a_first_guess_four_times_coarse_meshes_under_the_rule`.
  The reviewer's grid on the tilted pair (δ 1e-2, 3e-3, 1e-3 × 1.5, 2, 3, 4, 5,
  6, 8 times coarse, each rule built): the rule meshes 11 of 21, a centroid 10,
  the longest side 4; only the rule meshes at 4 cells, only a centroid at 2; at
  δ 1e-2 × 3 the rule ends `FoldedTriangle` after six rounds where a centroid
  meshes in five. Ruling: the rule stays (nothing measured prefers another),
  but nothing in the tree may say it is the better rule. The row's doc and the
  rule's doc in `correction` say what is measured: the rule and a centroid are
  a wash on this grid, the longest side is worse. File a P3 tracker row,
  "the correction's point rule is not shown better than a centroid", with the
  grid as its evidence. Reproduce the grid if it is cheap; if not, cite it as
  the review's.
- **J. Present tense.** History in docs that should describe the tree: the
  strutted cap's row doc (three trees' scan counts; and its `Triangulation`
  explanation by a sliver on a free hull side is true of that body only — say
  so), `reach_probes`' needle row ("while the lane sized at δ/2"),
  `winding_rows`, `MAX_GRID_RETRIES` ("7 before the correction had a budget").
  The history goes to the PR body.
- **K.** PR mutant table, "a constraint side preferred: 12 rows … the strutted
  cap's cells": 11 on the reviewed head; the strutted cap's cells already answer
  `Triangulation`. Re-count every mutant row on the integrated tree for the PR
  body.
- **L. Unguarded numbers at claim sites.** `correction.rs:84-87` and the README
  bullet, `correction.rs:55-58` (24,767 faces, 1,218 bands), `trimmed.rs`
  "under 3% of faces ask", each with a pointer to "the PR that introduced the
  constant". A number no row guards moves to the PR body; the doc keeps the
  claim in words and names PR 7615 by number.
- **M.** The `farthest` sampler is written out in both forced rows
  (`trimmed.rs` near 5300, `curved.rs` near 1415): one home.
- **N.** "A point that cannot be inserted" is one paragraph over two mechanisms
  (`insert_points` / `constrain_boundary`, and `curved`'s `locate`): name both.

## Not yours

- Hosted `test (kernel)`'s `topo` red
  (`ruled_region…a_cones_circle_legs_read_no_chart_frame_at_the_escalation`)
  is tracked on `work/green`: it counts 30 on a CI runner and 29 locally, which
  is why it passes in a local build. Nothing owed.
- Whether `first_guess` belongs in `correction` at all (a sizing seam) is left
  as it is.

## Report

One report after the push: A–N each with file:line and one sentence; ruling 2's
outcomes; the (a)/(b)/(c) lists and the PR-body sections as already asked.
