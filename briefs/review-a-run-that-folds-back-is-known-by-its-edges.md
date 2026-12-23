# Review brief: PR 10104, a run that folds back is known by its edges

- **The PR:** 10104, branch `scalar/a-run-that-folds-back-is-known-by-its-edges`, FROZEN HEAD `002fc531f971691f2890528b07f1ddbae1ae8c01`, a merge of main (`05d1cfe405c`) into the unit. Diff: `git diff 05d1cfe405c...002fc531f97`; compare with main at `05d1cfe405c`. The PR body is the author's account, and what it says ran is a claim.
- **Unit row:** `work/scalar/a-run-that-folds-back-is-known-by-its-zero-area-and-an-errors-text.md` (on the branch).
- **Implementer brief**, on `scalar/briefs`: `a-run-that-folds-back-is-known-by-its-edges.md`.
- **Tier:** SINGLE, letter M, FULL. A wrong order here puts the material on the wrong side.
- **Ratified text:** `docs/DESIGN.md` `[intrinsic.epsilon]`, `[verdicts.consumers]` and `[coincidence]`.
- **Your rows** go on `scalar/review-folded-run`, pushed. Commits there carry no trailer of any kind, the attribution lines of your session's reminder included. Your report names no model.

## Claims to falsify

Each is my belief about the head, not a finding.

1. **No run that a record used to order is now refused.** This is the claim I trust least. A folded run whose points coincide and hold *different* point keys is not recognised: it takes the area path, reads Zero, and is now a `JoinDesync`, where the tie or the slit answered before. The author measured none in `topo` and `sweep`. Find how one could arise: a copy that one solid's operand minted at the other's vertex, a vertex split by a null edge, a second operation on a body that already holds a slit or a pinch, a placed copy. Build the body if you can, and run base against head.
2. **The same for a run that keeps more than one edge.** Two collinear edges in a row with a vertex between them, back along one chord, fold back and are not "one edge". So are three edges out and back along pieces that were split differently on the two sides. Say what main answers there and what the head answers.
3. **What `folds_back` calls folded encloses nothing.** Steps 1 to 3 leave edges out by keys. Look for a run where leaving an edge pair out hides a region: a stem that goes out to a ring and back, twins that were re-seated or split since they were minted (`twins` is keyed by edge, and an edge key can outlive its geometry), and a null edge between two points that are not one place.
4. **`(from, to) == (back_to, back_from)` tells opposite from alike**, with point keys that repeat.
5. **The chord is straight where the code says so.** `curve.spec().is_none_or(…)` counts a chord with no spec as straight. On a cylinder wall the author argues that a section plane holding both ends of a ruling cuts the wall in rulings alone. Try a plane tangent to the wall, and a wall whose two ends lie on one ruling while the section is a conic that meets it twice.
6. **A definite run never took the tie before, and takes nothing new now.** Order of the questions: the fold is asked before the area. A run that main reads definite by rounding, and that folds back, changes sides. The author counted none.
7. **The tie answers right for a folded run**, for the run read from either end and for both operands. `tie_winding` did not change its logic, but it is asked at more places: `wall_ordered` runs before the curve.
8. **The order of the refusals did not change what an author is told.** `PinchRaysInAFace`, `SlitFaceGlued` with each gap, and the new words of the desync: compare base and head on the bodies that end in each.
9. **`FoldedWall` cannot reach `resolve`.** Both arms are written. If the second cannot run, it should not be there, or should say so.
10. **The suites outside `topo` and `sweep` are unmoved.** The author is running them on this head while you read, and will put what they say in the PR body. Do the reading first, then sample what the body claims rather than repeat all of it. The list is the fast sets of the crates that depend on `topo`, with `editor-core`'s first, and the parity rows with a Boolean in them (`the_lanes_record_alike_at_the_nominal_interval`: `boss_union`, `crossing_slots`, `die_pips`, `plate_param`, `kiss_carry`; `RUST_MIN_STACK=8388608`; not `cut_cylinder`, which takes 41 minutes). A run that is no longer asked for its area leaves one decision fewer on the log, and a parity row compares the log between scalars. `loft_prism` is main's red.
11. **The rows can go red.** Each of the three steps, the tie, and the arc has its row. Find a change to `folds_back`, `folded_order` or `ring_winding_order` that stays green and should not.
12. **Docs say what the code does**: the module docs of `join.rs`, `slit.rs`, `loop_winding.rs`, and what cites the names that went (`DEGENERATE_RING_WINDING`, `pinch_ray_refusal`, `glued_slit_roles`, `TieWinding`), tracker rows included.

## Out of scope

What replaces `2·A/P` (an open question to Ev), and the other readers of a Zero winding, which the PR lists. Report a defect there as a NOTE.

## Running things

- The PR is a draft and its hosted jobs are skipped. Do not wait for them.
- The slow sets hold long tests: the seven `a_rod_crossing_a_cones_side_at_a_tangency` tests take 28 to 53 minutes each, and `every_poked_crowns_crossing_faces_are_never_read_embedded` over an hour. Leave them out.
- Build with `CARGO_INCREMENTAL=0`, one target directory for each tree, and fewer jobs if a build is killed.
- Aim to report within about an hour and a half. If a claim is not settled by then, say so and what would settle it.
