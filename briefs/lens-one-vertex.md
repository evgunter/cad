# EMBEDCORNER: lens-one-vertex (implementer brief)

- **Branch:** `embedcorner/lens-one-vertex`, from `origin/main` (`8bb750d9d5` or later).
- **Common terms:** `briefs/duet-common.md` is binding.
- **Review tier: DUAL, letter M.** A new corner reading that certifies: one read wrongly certifies a self-intersection.

**Unit:** `work/embedcorner/a-lens-closed-at-one-named-vertex-is-read-by-no-corner.md` (P0, M). Read it whole.
- The gate's `PointTies` / `Named` names a lens's two touch-point copies as one vertex, so each tangent edge is a loop closed on it.
- PR 8188's reading (`lens_leaves`, through `present_line_corner` / `lens_graph` and `present_plane_corner`) reads the lens at its two copies, one end each. Once named one, the corner at the vertex is four wall ends, and no corner reading takes it; both faces are `Structural(Vertices([v]))` and the pair refuses `Departure` at once.
- The fix the row names: read a lens closed at one named vertex, each loop's two ends read from its own tie, as `lens_leaves` reads the two copies today. The naming is ratified (`[topology.tiers]`, PR 8574): do not propose unnaming.

**Read first:** PR 8188's body and reviews; `lens_leaves`, `lens_graph`, `unread_corners`, `stuck_together`, `lens`; the closed rows `a-lens-whose-two-edges-meet-tangent-at-both-ends-is-read-by-no-corner` and `a-tangent-contact-of-two-boundary-edges-at-a-vertex-is-read-at-no-depth` (in git history if deleted from the tree); EMBEDCHART's trace branch `origin/embedchart/concave-crease-measure` (`149da776e4`, `CC_TRACE=<face>`), which you may port into your `-measure` branch.

**Witness** (gate-only): `split_across_a_revolve_seam::a_plane_touching_a_bore_rim_at_its_seam_splits_alike_under_either_normal` (`crates/sweep/tests/common/bores.rs`, tilt 0.2, azimuth 0, s = 1), refused `Uncertified { 1v9, 2v5, Edge(6v1), Departure }` on main merged with `origin/embedgate/gate`, `--profile ci`. Also read, and report whether they are this shape: the second body of `verbs_germarms::a_bar_tangent_to_the_wall_answers_at_its_closed_forms` (Plane `1v1` against Cylinder `10v7` across `32v1`). A body row of the lens's shape in `topo` (not only the sweep witness) is owed, so the reading is pinned on main where the gate does not run yet.

**Guards to pin**: every guard your soundness argument rests on, each with a mutant and a red row. Likely candidates (check them, do not take them on my word): each loop's two ends read from its own tie (not one tie for both); the touch point's naming read from the facts, never inferred by distance; both faces' readings required to part.
