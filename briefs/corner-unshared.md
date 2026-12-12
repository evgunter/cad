# EMBEDCORNER unit: a plane corner read whatever the pair shares (P1, M)

**Row:** `work/embedcorner/a-plane-corner-is-read-whatever-the-pair-shares.md`. Read it, then `briefs/junction-stack-common.md` on this branch, which holds the stacking, measuring and checks. **Branch:** `embedcorner/corner-unshared`.

**The work:** choose the edge a plane corner is read from by geometry: the one the other bends onto, at its order of contact, as the base branch decides it. Then derive the zero from how the shared cells meet that region:
- `Side` where the line is shared;
- `Through(v)` or `Point(v)` at a vertex shared alone;
- none on the distance path.

The sites: `corner_of` (returns `None` with nothing shared), `reading_in` at `OnShared::Alone` (reads only two conics, `alone_run`), and `plane_part_corners` (calls `present_plane(piece, &[], &[])`).

**Witnesses:**
- forms 2 and 3 of `work/embedcorner/a-plane-cell-where-a-line-and-an-arc-leave-a-vertex-tangent-is-presented-by-no-reading-on-the-departure-path.md` (about 40 `a_box_along_an_inflection_ruling` asks at a vertex shared alone);
- `join2_r1_probes::unions_through_ring_vertices_and_like_far_ends_build_sound`, which no one has re-measured on main. Measure it on the base and on your head. Add a dated section to `work/embedcorner/a-plane-cell-holding-a-line-arc-vertex-is-read-whole-on-the-distance-path.md` saying what it shows, and close that row if nothing refuses there any more.

**Expected, and not yours:** forms 2 and 3 may still not part once presented. The 20 Plane/Cylinder `Crosses` at d ≈ 2.28e-10 are being traced for a question to Ev (whether tier 3 keeps an edge–face fact). Report what they reach on your head; do not build a reading for that contact.

**Out of scope:** cutting the distance-path part by the arc as well.

**Coordination:** a sibling lane, `embedcorner/horn-one-end`, stacks on the same base and edits `lens_leaves` and `present_plane_corner`. Say in the PR body where you touched them.
