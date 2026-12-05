REVIEWER lane — ADDENDUM REPORT, PR 7573 at 56f3ec37d0 against the main it holds, 080fefddfef6.

## Verdict: APPROVE-WITH-FIXES
No MAJOR. The fixes are one missing row (F1) and two sentences (F2, F3). The three-face family stands as I measured it, and I agree it does not block.

Rebuilt: nothing was lost; I moved two worktrees to the new base and head and built both fresh, the head with env-switched mutants.

## R-A: agree
- The family row's table is true in kind on this head. My own search, 1,376 three-face cells on both trees: head below 0.02 / 0.05 / 0.10 / 0.25 of the body's on 3 / 16 / 22 / 86 cells (base 0 / 0 / 0 / 12); least 0.014 of the body's, 0.018 of the base's. My counts are of fewer cells than its 1,968 because fewer of my bodies build on this main.
- Nothing in the family is refused, non-positive or open: 0 of 1,376.
- Nothing of the wider form is left in `join::census`: it is the rule I reviewed plus the two delta fixes. I did not measure H1, V2 or V3 myself.
- The ground is the owner's sentence, and with it this is a filed P2. One caveat is F2.

## R-B: agree on the purpose, and I would merge on it; restate the condition
- Reproduced, same build, trigger off then on, the `spheres_crossing_off_every_edge`, `tilted_sphere_pair`, `snowman` cap rows and `bisector_nodes::slanted_bores…` (616 calls): `a_circle_beside_a_pole…` 189,772 → 433,656 (+243,884); `a_trimmed_face_cut_beside_its_pole…` 132,172 → 301,672 (+169,500); slanted bores +1,224; snowman rows +228 and +20; near tangency +32. The first three are the PR's figures to the triangle.
- "Already sound, for nothing" is true. One lens mesh goes 62,872 → 143,540 triangles and its volume 1.6743e-6 → 1.6836e-6, half a percent. The bores' volume does not move in its fifth figure.
- These lenses are bodies of the trigger's own class (two faces on one circle, volume 1.7e-6): it fires where it should. The cost is that class multiplied by 16,001 and 31,430 chord points on one small circle, which is the open density row's defect, not the trigger's.
- A body without that density: I did not re-take `mesh` on this head (at the delta head I measured +0.005%); in the rows above everything outside the two lens rows adds 1,504 triangles.
- What I would change: the condition as written is not met and "held met" should not be the record. Say what it now is: per body outside the density row's class, about 1%; and put the multiplier (2.3 times on those two rows) on that P1 row so whoever fixes the density re-takes it.

## R-C: the description states both corrections
"The foot is not what recovers the lost bodies" and the wider trigger "superseded by `a2d3b83f0f`" are both there, and neither is overstated.

## Claims
1. **Held**, by reading `join::census` on both heads.
2. **Held.** On the 87 nearest `mesh` rows (baseline 87 of 87): two corners swapped whole, 8 red, every row through `split` among them; pieces on another face's row, 4 red, `every_lane_reads_the_pieces_of_its_split` among them; pieces unread, 4 red, the natural-body row among them. My delta mutant (chart points swapped, positions kept) still passes; I accept the answer that the certificates read corners as a set and `Corner` makes it unwritable by accident. `point_at`'s range is now code, with a row. The typed refusal for a side used past twice has no row (F1).
3. **Held by the rows, not probed apart.** `lift_probes`' three lone-ring rows are green in my head run; the key folds an edgeless loop at the ring's slot, by reading.
4. **Held by effect; the conflict resolutions I did not read** (the merges are 3,573 and 1,599 files). Two-face class, 1,520 cells meshed on both trees: 0 lost, 0 non-positive, 0 open, least head/base 0.558. The family: as R-A.
5. **Held on `mesh`.** Base 13,901 calls, head 14,038 (I ran without the 5-minute cap); 12,470 paired keys, 12,337 identical; no mesh on the base refuses on the head; flips are 7 `OverusedSide`, 3 `FoldedTriangle`, 2 `UnclearedSharedSide` keys and the lone-ring wall, all base refusing; none non-positive or under half; no sampled deviation past δ in 13,765 readings. `sweep` not re-taken beyond R-B's rows.
6. **Held.** The 30 cells and the three witnesses read 0.5 to 1; the three-face cell asserts closed and positive; `SHELL_MARGIN` 0.45. Under the chart midpoint each of the three witnesses refuses `FoldedTriangle`, run singly; at the foot each meshes. Trigger off: cap row red.
7. **Held on `080fefddfef6`**, which holds PR 7478: `sweep degree1_loft_slabs::an_interior_arc_refined_by_its_neighbours_lofts` passes. Not run on today's `origin/main`.
8. **Held.** Hosted: every job that ran is green; tools, demos, step export, viewer app, corrupt input, interval and the sym instrument are skipped by the filter. `d9_mesh_goldens`' two rows at ε 1e-12 are red on the base alone and on the head alike. `perf1_torus_sizing` not run. `mesh` whole at the default ε: head 580 of 581, base 568 of 569, the same row uncounted on both (F4).
9. Nothing else found broken in `join.rs`, `memo.rs`, `tessellate.rs`, the cap, shell and lone-ring rows and the tracker rows I read.

## Findings
- **F1 MINOR, BY-INSPECTION.** `join::census`, the new `Triangulation` refusal for a face using one id pair past twice (join.rs:219): no row reaches it; every `census` call in the tests unwraps. It replaced a panic with a typed refusal for a case the PR says nothing shows is unreachable, so it is the one branch of the census with neither a body nor a unit row.
- **F2 NOTE, DEMONSTRATED.** `work/tesslane/a-thin-cap-clipped-by-a-third-face-meshes-nearly-flat.md` and the PR description cite `crates/mesh/README.md`'s "δ does not bound volume". That text is on `origin/main` (`21835d7f6f`) and not in this head's tree; `080fefddfef6` predates it. True once main is merged again.
- **F3 NOTE.** The condition's record, as under R-B.
- **F4 NOTE.** `quadric_pair_sections::a_loops_edges_read_simple_knots_at_every_scale` ran past 11 minutes on the head (I stopped it) and was killed for memory on the base. Main's, and the reason the PR's counts are capped; my `mesh` totals exclude it on both sides.

## Style and rubric
Exercised on the delta: Q3 (each new row against a mutant), Q4 (the citation in F2), Q5 (`point_at`'s doc against its code, now in step), Q6 (R-B's condition). Rubric moved: test quality 2 → 4 (every mechanism I could mutate is now held by a row through the production path, but for F1); doc honesty 3 → 4 (the description says where the trigger buys nothing and where its own condition fails); structure unchanged at 4.

## Executed
My class and three-face probes on both trees; the per-patch differential over `mesh` at the default ε; four mutants on the 87 nearest rows; the trigger off and on over R-B's rows; the cap row under two mutants and its three witnesses singly; the golden rows at ε 1e-12 on both trees; the loft row on the base; hosted check runs.
## Read only, or not run
The two merges' resolutions (not read); `sweep`'s other modules, `mesh` at ε 1e-6 and 1e-12 whole, `editor-core`, `pncad-py`, the gates and clippy (hosted lint is green). No comment thread, no `analysis/` branch, nothing of the other PRs; nothing committed, pushed or posted.
