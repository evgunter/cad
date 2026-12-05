PR 7615 addendum — pushed. Head 56a7b247db on tesslane/certificate-decides (056ebc29b5, the fixes, on 8851f0af83; then a merge of main @ f16174367c: `git merge-tree` clean, nothing conflicted, the log included; main touched nothing under crates/mesh or the two sweep files). Docs and tests only: no non-test code changed. Main has moved 19 commits since that merge. The PR body, whole, with every changed passage: `PR-7615-body.md` on tesslane/certdec-pr-body @ 83b40ccd01.

## Each item
1. TAKEN. Grid retaken on this head through `correction::tests::forced` (below); written in `correction::point`'s doc, the one-cell row's doc, the tracker row (id kept; its body says its question is narrower than its title) and the PR body. "A wash", "each mesh bodies the other refuses" and "the longest meshes fewer" are gone. "The side chosen is the one whose split lowers the reading" is cut, not measured.
2. TAKEN. `MAX_CORRECTION_ROUNDS`' doc: a margin and no derived bound; the forced rows assert rounds within the budget, none ends at it, one row pins a count (the new one, 3). The counts are in the PR body (yours for the logged 3 / 4 / 4 / ≤3, attributed; mine for the one-cell row's 4 and the new row's 3).
3. TAKEN. My log agrees with the reviewer once read correctly: 18 no rebuild, 3 mesh after four fold rounds, 3 refuse `FoldedTriangle` at six (6v1, 4v3), no correction. I had read a refused face's rounds line as an accepted one; the body says so.
4. TAKEN. My own scan, head against main @ 8c59af5f8e: 16 caps × 8 δ = 128 cells (a 17th does not build on either tree); every cell closed and positive on both, none refused; under half 24 on head, 16 on main; 8 fall, none rise; 7 with h < δ and one with h = δ (lat 80°, h 0.03, δ 0.03 — so "all with h < δ" is not true of my list). Least share on head 0.020 (lat 72°, az 20°, δ 0.05, from 0.695). Your two quoted cells are in my table to the digit. The family row has both scans, each named as whose; the snowman doc presents a family. R-A's mechanism is kept for the row's own cell and said not to be shown for every cell.
5. TAKEN. The `rowless_cylinders` "Pins moved" bullet now states the four cells with mechanisms; "the fold and shared-side budget" → "the fold budget"; the neighbours' table is headed with its tree (1cfa09180c, not re-taken); the mutant line names itself as the one that GATES the correction on the fold count.
6. TAKEN. `curved.rs` and `correction`'s module doc say a grid of forced first guesses over seven bodies, not a search aimed at the arms.
7. A ROW, no seam added. Below.
8. TAKEN. `mesh_agrees` and the slanted-bores loop read `check_volume` at δ·A. No row moved, no finding. Below.
9. TAKEN. List below.

## Item 1's grid (rounds where it meshes, — = CertificateExceeded at six)
δ 1e-2 — rule: 2 4 4 4 4 4 4 · centroid: 2 4 5 — — — — · longest: 3 3 4 — — — —
δ 3e-3 — rule: 2 3 6 6 — — — · centroid: 2 4 6 6 — — — · longest: 3 3 5 6 — — —
δ 1e-3 — rule: 2 3 6 — — — — · centroid: 3 4 — — — — — · longest: 3 3 6 — — — —
(columns 1.5, 2, 3, 4, 5, 6, 8 times coarse.) Rule 14, centroid 9, longest 10; the rule meshes every cell either other meshes; δ 1e-2 × 3: rule 4 rounds, centroid 5; no `FoldedTriangle`. Agrees with the reviewer on all three counts. I did not verify that δ 1e-2 × 4…8 are one lattice; I report equal rounds and attribute "one capped lattice" to the review.

## Item 7's search and row
- Natural faces: 2,766 chart-lane meshings of `mesh` and 741 of `sweep`'s meshing modules: none takes both cures.
- Forced, with a per-attempt trace: nine chart-lane bodies (tilted pair, ball under a box face, rod sliver, six pairs of unit balls leaning toward a pole) × δ 0.1, 4e-2, 1e-2, 5e-3 × first guess 1, 1.5, 2, 3, 4, 6: 216 cells. 192 face meshings take both cures, none at a first guess of 1. Your rectangle-lane bodies were not searched: that lane has no fold arm.
- The row: `trimmed::tests::a_face_takes_both_cures_fold_first_on_two_counts` (the pair whose circle passes 1e-3 from a pole, δ 4e-2, twice coarse; a face runs fold, fold, correction, fold, correction…). It uses the existing seams only (`LAST_ATTEMPT`, `ROUNDS`, `USED`). Asserted: fold budget 3 → meshes, 3 correction rounds; fold budget 2 → `FoldedTriangle` after 1 round; fold budget 0 → `FoldedTriangle`, 0 rounds; fold 3 with correction budget 2 → `CertificateExceeded` at 2. Green at ε 1e-9, 1e-6, 1e-12.
- The three mutants, each over `mesh` less the four body-building slow rows (581 tests): (a), (b), (c) each red on this row alone, 580 of 581. Seen on (a): the fold arm tests `folds == budget`, so a correction that bumps the count past the budget is let through, not refused; (a) therefore MESHES the fold-budget-2 line and later hits the loop's `unreachable!`. That equality is the code as built; I changed nothing and flag it for you.
- "The order of the two cures" now says no face with its own first guess takes both and names the row.

## Item 8
Whole `bisector_nodes` file with slow rows: 23 of 26. The change is seen on the two rows that reach `mesh_agrees`, `a_rod_against_a_bore_builds_every_operation` and `slanted_bores_build_every_operation_one_difference_pinched_to_itself`: both green at δ·A. It cannot be seen on main's three reds (`a_rim_near_a_node…`, `an_edge_near_a_node…`, `the_near_node_poses_at_the_witness_band`): each stops on a Boolean refusal before any mesh, and none calls `mesh_agrees`.

## Item 9's sweep (added comment lines under crates/, shapes: a bare count or ratio; "any more", "used to", "old", "retired", "no longer", "former", "while the lane")
Moved to the PR body: `curved.rs` "245 cells, 154 of them corrected" and "the old silent skip"; `correction.rs` "a search of 245 cells"; `trimmed.rs` "no cure of this loop any more" and the ceiling's "= 13"; snowman's 0.673–0.858, 0.658 / 0.582 / 0.582, 0.238 / 0.244, "ten sphere triangles"; `bisector_nodes::assert_volume`'s "288 calls … 0.38 … 0.29% … 28 times … 0.987 δ"; `route_rows`' 116 / 228 / 106 / 208; the strutted cap's "about two cells in three".
Left, with reason: `curved.rs` "residual ulps that used to make the CDT emit slivers" (main's text since #653, only re-indented here); `curved::tests` "sampled 45 times" (what the row's sampler does); `reach_probes` 544 / 420 (asserted); `route_rows` "185 vertices, 366 triangles" (main's sentence); `trimmed::tests` "δ = 0.0185" (a row's parameter).

## What ran, on 56a7b247db after its last commit
fmt (and benches'), work.py lint, run-gates, doc gate, clippy on the workspace less viewer and on mesh --features budget: green. `mesh` whole with its slow set, ε 1e-9: 593 of 593. The four forced rows at ε 1e-6 and 1e-12: 4 of 4 each. `sweep`'s `bisector_nodes` and `snowman` files with slow rows: 54 of 57, the three reds main's. The three order mutants ran on the tree before the merge of main.
Not re-run this pass: mesh at 1e-6 / 1e-12 beyond those rows, viewer, sweep beyond the two files, the budget run, the six earlier mutants.
