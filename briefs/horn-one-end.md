# EMBEDCORNER unit: a plane horn at one tied end, read from its line (P1, M)

**Row:** `work/embedcorner/a-plane-horn-at-one-tied-end-is-read-from-its-line.md`. Read it, then `briefs/junction-stack-common.md` on this branch, which holds the stacking, measuring and checks. **Branch:** `embedcorner/horn-one-end`.

**The work:** generalise the lens reading (`lens_leaves`) from a tie at both ends to a tie at each end in reach, feeding `present_plane_corner` (and `present_line_corner` if it shares the decision). The horn's side is taken from tier 3's tie and not decided again.
- **Check first:** `Tie::parting_dir`'s documentation says it is the whole parting, "never a horn's part of it in its face's plane". Establish whether, on a plane face, that is the side you need, and say how in the PR body.
- **Witnesses:** the 16 `a_box_along_an_inflection_ruling` asks that the base leaves `Departure` at a shared line (`10v5/14v1`, `5v1/12v5`, `2v1/16v1`, `10v3/15v1`), and form 1 of `work/embedcorner/a-plane-cell-where-a-line-and-an-arc-leave-a-vertex-tangent-is-presented-by-no-reading-on-the-departure-path.md`.
  - Some may then refuse at a vertex on Cylinder/Plane pairs at `6v1`. That is the other unit's ground and a question for Ev; report it, and do not chase it.
- **Coordination:** a sibling lane, `embedcorner/corner-unshared`, stacks on the same base and edits `corner_of` and `reading_in`. Keep your change out of those where you can, and say in the PR body where you touched them.
