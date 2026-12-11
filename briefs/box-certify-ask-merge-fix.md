# PR 7272 (`oneround/box-certify-ask`): fix list after the delta read of the merge

The read of the reconciliation (frozen head `9195af0685`) is APPROVE-WITH-FIXES: no MAJOR, the per-wall finding on the head is main's on every comparison executed. What follows is the whole fix pass. ONE push to the PR branch when it is all done (interim commits to `oneround/box-certify-ask-wip`); `docs/prompts/implementer-discipline.md` binds as before. The unit then merges on my read of this pass and its run; the two inherited slow-set reds stay annotated, not fixed here.

## Take

1. **m1. The finished-body fold's read of an edge's own points has no failing row.** `crates/topo/src/session_box.rs` `reach_of`: with `points = points.max(edge_walls(..))` removed, topo's lib fast set stays green (3909/3909) on the head; on main the same mutant turns sweep's `session_box_reach::an_arc_whose_middle_alone_is_past_the_box_refuses_past_it` red (`SessionBoxUnshown`, margin -5.0), and on the head that row pins the certifier instead. Add a topo row that builds the arc inside the box, carries the body out as an image (as the `beyond` rows do, so no certification is asked), and reads the fold: it must be red under that mutant, and say which arm it expects (`OutsideSessionBox`, not `SessionBoxUnshown`). Correct the sweep row's "Breaks if" sentence to what it now holds. Leave a dated note for the row's owner (OFFER) on its item, as you did for BOXFINISH's bulge row.
2. **m2.** `crates/geom-brep/src/session_box.rs`, `edge_points_reach`'s doc: it names topo's fold as a caller; topo reads `edge_walls`, and this has one caller. Say what is true.
3. **m3.** `crates/topo/src/session_box.rs` module header: "exact on lines and circle arcs" is main's premise; on the head the exact arm is every conic arc. Say what is true.
4. **m4.** `crates/geom-brep/src/extent.rs` `an_exact_cover_reads_each_signed_coordinate_at_its_corners` no longer fails for "the box of a carrier whose cover is not its own" (the ellipse half now rightly reads the box). Put a carrier whose box must be ignored back into the row (a spline or a spiric half), so the mutant `cover_is_exact(_, Coordinates)` always true is red on THIS row too, not only on the certifier's spline-limit row.
5. **n2.** `crates/mesh/tests/split_rulings.rs` `a_split_beside_a_large_cones_rim_end_meshes` matches the refusal by parsing `Debug` text (`"OutsideSessionBox { margin: MarginDiag(Value("`). Match the typed refusal where the test can reach it; if it cannot, say in one line why and match the least text that names the variant.
6. **n3.** `crates/editor-core/tests/revalue_corpus.rs` `revalue_boss_union_apart_to_its_parting`: its two counters move +51 and +42 while the plate row moves +78/+78 under the stated mechanism (one `session_box_reach` per certified edge). Find why they differ and say it in one sentence at the pin; if the cause is not the ask, stop and tell me.
7. **S8, the class: a row re-pinned to the box keeps a name or a "Breaks if" that is no longer what it does.** Three instances are named (m1's row, n2's row, BOXFINISH's bulge row, whose owner is told). Sweep every row this PR re-pinned (the PR body's fixture table) for a name or doc sentence its body no longer does at some ε; fix the sentence where the row is this unit's, note the owner where it is not, and put the hit list with dispositions in the PR body.
8. **n7.** The hosted run skipped the demos, and the PR body's tour evidence is from a head about 5,000 commits of main ago. Run the tour suite on the head (`demos/tour`, default ε; locally in its own target dir, or `probe.yml`) and replace the stale sentence in the PR body with what it shows on this head: steps built, steps refused, and any step that refuses here and builds on main (name it; that would be a body the unit newly refuses, and I am told before the push).
9. **n4.** Two of main's rows the unit does not own moved to the slow set by the 0.25 s bar (`sweep` `a_revolved_circles_latitude_over_a_centre_box_is_exact`, `geom-brep` `plane_eq::tests::a_sign_factor_in_either_normal_or_both_costs_no_proof`). Name them in the PR body with their timings.

## File, do not fix here

10. **S1, S4, S5, S6 as one row** on the program whose ground `crates/geom-brep/src/session_box.rs` is (`python3 scripts/work.py territory --files -`): an edge's inside read against the box is written twice (`edge_points_reach` in geom-brep, six closures, ends folded in and non-finite points dropped; `edge_walls` in topo, `BoxWall::ALL.map(along)`, neither), a third reading sits in `topo::points_reach_in_session_box`, "a finite reading" has two spellings (`reads_finite`, `geom_core::is_finite_length`), and `region_in_box`'s doc spends eight lines reconciling the two sites; n6 is where they already differ (a non-finite point beside a far end leaves by different arms). The scalar is the fold of the walls and the code does not say so. Cite by name.
11. **S2, S7** as notes in that same row or their own, your call: `BoxRefusal<U, P>`'s field `margin: P` documented in metres while topo's `P` is `PastWalls`; `crates/sweep/tests/common/mod.rs` `refused_by_the_session_box` accepts any margin in `[want − 1e-9·reach, 0)`, so a refusal of the wrong edge 1 µm past the box passes it.

## Not taken

- S3 (the `BoxReach` trait against one reach type): taste, and the single-function form costs six decisions per edge by your own measurement. Stays.
- n1 is the brief's error (the contract is `crates/geom-core/README.md`, not geom-brep's README). n5: the owner is told. n6: main's behaviour, unchanged; it goes in row 10.

## Report

Head sha after the one push; per item: done / filed where / stopped why; the mutant results for 1 and 4 (red on the new rows); the tour's counts; the hit list of 7. Then wait.
