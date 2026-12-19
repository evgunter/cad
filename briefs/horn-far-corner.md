# EMBEDCORNER: horn-far-corner (implementer brief, 2026-12-19)

- **Branch:** `embedcorner/horn-far-corner`, from `origin/main` (`89ff4c4324` or later; PRs 9512, 9513, 9515, 9516 and 9520 are in).
- **Common terms:** `briefs/duet-common.md` is binding. Lane name `horn-far-corner`.
- **Review tier: DUAL, letter M.** Relaxing a guard of a cut lets more corners certify.
- **Sibling:** lane `horns-tip-to-tip` works at the same time on two horns meeting tip to tip (`injective.rs`, the tie readings). Your change is `present_plane_corner`'s cut; keep out of the tie readings.

**Unit:** `work/embedcorner/a-horns-line-read-from-both-ends-keeps-its-reach-past-a-vertex-alone.md` (P1, E). Read it whole. Guard (3) of the cut PR 9515 added (`second.is_none()`) fails when the horn is read in its face's root cell, which holds its line's far corner in reach, so no cut is made and the gate refuses a valid union at `Interval`.

**The row's own proposal** (the first remainder; the walk's choice of cell is EMBEDWALK's and not yours): decide the far corner's edge `O′` against the vertex's line `x = vx` (the `wall_past` test that `walls_read` runs for the line), so the cut is sound with a far corner in reach. The row carries an argument that this refuses no valid face passing guards (1) and (2). Check it, do not take it on the row's word; if it holds, write it at the guard. Say whether the same test relaxes guard (2), and do that only if it is as small and as well argued.

**Witnesses:**
- On main: `sweep`'s body row `rest_nested_strut::a_horn_and_a_sector_at_a_fillets_joint_are_parted_in_every_pose` (from PR 9515). On main the door refuses the body at `Interval` as built and a hundred out; after the fix it should read. Move the row's pins to what is now true, at both scalars in every pose.
- Gate-only: the same row on a MEASUREMENT ONLY merge with `origin/embedgate/main-into-gate-1217` (or the gate's tip if it merges), where the union itself refuses `EmbeddingUncertified` at `9v3 × 11v5`, `Vertex(18v1)`. Say what it does after your fix, and whether `rest_nested_strut::a_pinch_apex_meeting_one_vertex_builds_in_either_order` moves.

**Guards to pin:** the new far-corner test with a mutant and a red `topo` row built in the root-cell shape the row describes (the far corner in reach); the existing cut rows stay green.

**Report:** open a PR against `main` (title in plain words, body per `docs/prompts/implementer-discipline.md`, with the mutant table and what each witness does), push, poll until `gate ok` concludes, run the conic-centre census, and end with: the PR number and head, `gate ok`'s result, the claims a reviewer should try to falsify (numbered), and the files you changed. Do not merge.
