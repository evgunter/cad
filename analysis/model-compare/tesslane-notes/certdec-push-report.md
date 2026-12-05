PR 7615 — the one push is made. Head 8851f0af83 on tesslane/certificate-decides (was 0c8419b36d). No PR opened, no GitHub comment, no attribution lines. The full PR body follows in a second message.

## History of the push
62ab3ba31f merge of tesslane/join-split @ 0ac014e78ff (the integration, reported earlier: trimmed.rs 20 hunks, curved.rs 1, two pins files, two work rows both kept) → 65c13b56fc integration pins → 54aa50ecb7 delta fixes A, D, E, G → 3abc4784ae delta fixes B, C, E, H–N → 32dd21f5eb merge of main @ 983d60ed2f (PR 7573 in it) → 8851f0af83 merge of main @ 8c59af5f8e (PR 8301 in it).
- Merge of 983d60ed2f: ONE conflict, work/tesslane/a-tilted-circle-near-a-sphere-pole-refuses-at-the-sphere-arm.md (both sides appended; both kept, mine then main's section). What main's 46a827de015 touches of mine: nothing — in curved.rs and walk.rs it rewords two doc comments about the ring torus (`geom::RingTorus`), no code of the correction or the sizing.
- Merge of 8c59af5f8e (PR 8301): no conflict. `curved::grid_counts` carries both: main's `wrap_strip` argument and row floor, and `row.steps(correction::first_guess_target(delta))`; the floor applies after the sizing.

## A–N
- A. crates/mesh/tests/loops_the_meridian_guard_admits.rs:42 and :217, work/tesslane/mesh-walk-refuses-a-face-holding-a-lone-ring.md:35 (condition 2), PR body "The spur cap": the "no builder exists" sentence is corrected in all three; the "meshes watertight" cells are on the valid seamed cap (`the_one_face_ball::wrap_tip_hemisphere`).
- B. crates/mesh/tests/rowless_cylinders.rs:103: the table is `BEYOND_THE_BOUNDARY` with each cell's mechanism as measured from a per-face attempt log on the integrated tree: bar 0.6 @ δ 0.1, 10 points, the correction, one round on each of two faces; bar 0.9 @ δ 0.1, 6 points, the join's split, three sides on each of two faces, no round; notch beside the seam and two notches @ δ 1e-3, 1 point each, one correction round on one face. Faces holding more triangles than main, re-traced on the integrated tree (15,606 matched face keys, ε 1e-9): 18 patch records — 4 cylinder faces of the cut-wall row (two by the correction, two by the join's split), 2 planes of that row (join's split, one side each), 10 plane records of the needle funnel and 2 of the ringless cone row (join's split of the plane's sides: 20, 55, 9 sides). No cone face holds more than on main.
- C. crates/mesh/src/trimmed.rs:326 (new bullet "Across attempts the two interleave") and the PR body: on the integrated tree `a_trimmed_face_cut_beside_its_pole_builds` reads 24 sphere meshings — 18 with no rebuild, 3 with four fold rounds, 3 with six, no correction round on any, worst certificate 0.952 δ, all mesh. Nothing in the body credits the correction for that face.
- D. Done in 54aa50ecb7 as ruled in the interim findings (reported with that commit's items; no change since).
- E. crates/mesh/src/correction.rs:37 and crates/mesh/src/curved.rs:503–521: each arm says what was tried and no more. At a vertex: reached only by the strutted cap; 245 cells of valid bodies (154 corrected) reach it nowhere, and a build that skips where this one refuses answers every cell alike. On a constraint: reached only with the rule changed to prefer a constraint side. Both refusals stay typed; the docs say no row holds either arm on a valid body.
- F, G. crates/mesh/src/correction.rs:139 (`first_guess_target`): the seam coarsens the target (δ·scale²), so rims and grid coarsen together and `sizing::MAX_ANGULAR_STEP` holds; re-probed over the 245 cells, no panic. (Its square is now `scale.powi(2)`: the interval-square gate flagged `scale * scale`.)
- H. crates/mesh/src/correction.rs:158–167: `chart_centroid` states its f64 premise (four epsilons of the largest coordinate); trimmed.rs `inside_point` cites it.
- I. crates/mesh/src/trimmed.rs:5011 (row doc: "a fit to this cell and shows no better rule"), crates/mesh/src/correction.rs:191 ("Not shown better than a centroid"), and the new P3 row work/tesslane/the-corrections-point-rule-is-not-shown-better-than-a-centroid.md. The grid is cited as the review's, NOT reproduced: three mutant builds over 21 forced cells was not cheap beside the build queue.
- J. loops_the_meridian_guard_admits.rs:193–214 (scan history out; the sliver explanation "true of this body only", :203), reach_probes.rs quarter-turn row, winding_rows.rs, route_rows.rs, snowman.rs cap row: present tense. `MAX_GRID_RETRIES` no longer exists (PR 7573's loop). The history is in the PR body's new section "History and numbers moved out of the docs".
- K. Re-counted on 32dd21f5eb (580 tests each, listings checked for this unit's rows): correction off 19; a correction round counted against the fold budget 1; centroid 7; longest free side 8; `free` filter dropped 2; constraint side preferred 12 (twelve on this tree, the strutted cap's row among them because the mutant changes its cells). Table with row names in the PR body.
- L. correction.rs:55–62 and :104–111, crates/mesh/README.md:140, trimmed.rs:1497: the numbers are out; the docs keep the claim in words and name PR 7615; the numbers are in the PR body.
- M. crates/mesh/src/correction.rs:319 `tests::farthest_from_its_sphere`; both forced rows call it.
- N. crates/mesh/src/correction.rs:37–70: two bullets (at a vertex; on a constraint), where each lane refuses each.

## Ruling 2's outcomes (the cap row)
The latitude-68° δ 0.1 cell is held as closed and of positive volume beside the latitude-45° cell; its δ 0.05 cell is the third foot's witness (split lists 6 and 9 sides; 0.6576 at the foot, `FoldedTriangle` at the chart midpoint); the row's doc is trued at ε 1e-9; the family row `a-thin-cap-clipped-by-a-third-face-meshes-nearly-flat` has its evidence line.

## (a) / (b) / (c)
- (a) pins the two units move together, each shown on either unit alone: the quarter-turn funnel [1214,420] / [558,420] → [544,420]; route_rows' slab K-stream row; rowless_cylinders' table six cells → four. d9_mesh_goldens did not move.
- (b) pins moved by the two merges of main in this push: none.
- (c) interactions: the cap row's latitude-68° cell (ruled, above). None new.

## The cure-order doc section
Before (0c8419b36d): this unit's own loop, three causes in the order shared side, fold, correction. After: join-split's loop with two causes, "fold, correction", the shared side cut in `mesh::join`; three consequences as built (a fold at the fold budget's end refuses without a correction tried; both cures' points are kept; two budgets are two counts) and a fourth added for C: the order is within one attempt, and across attempts a face can run fold, correction, fold.

## What ran
On 32dd21f5eb (before the last merge of main), the whole list after its last commit: fmt, work.py lint, run-gates, doc gate, clippy ×3 green; budget run lib 271/271 and tests/all.rs 324/324; mesh with its slow set ε 1e-9 592/592; ε 1e-6 591/591 less the 37-minute knots row; ε 1e-12 582/586 less the `quadric_pair_sections` module, the four reds main's own at that ε (both d9 goldens rows and the_one_slit_band: the fixture's fillet refuses; perf1_torus_sizing); viewer 1,360/1,360; sweep's meshing modules (130; one of the 131 is gone on main) ε 1e-9 uncapped 952/965, the 13 reds exactly the 13 shown red on main alone earlier (not re-shown on today's main); the six mutants. No fold cell is red anywhere.
On 8851f0af83 (the pushed head), only what you named: fmt, lint, gates, workspace clippy green; mesh's fast set (goldens in it) ε 1e-9 588/588, ε 1e-6 582/582, ε 1e-12 578/582 (the same four), the last two less `quadric_pair_sections`; `the_football_revolves` with its slow rows 17/17 at each of the three ε.
A first pre-push run on 3abc4784ae was stopped at your PR 7573 note and is not counted. Not run locally: sweep at 1e-6/1e-12 beyond the football file, step-import, the tour, editor-core.

## Said plainly
- The rule mutants' sweep rows were not re-run on this tree.
- I's grid is not reproduced.
- The base log that B's comparison reads was taken on main at 080fefddfe, not today's main.
