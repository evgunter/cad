# EMBEDCHART — review: unparted-vertex

Read `briefs/review-common.md` (same branch) first; it binds.

- **PR**: evgunter/cad 8044, branch `embedchart/unparted-vertex`.
- **Frozen head**: `69719f2497fb1a9d0a0d56f7f78eb0b65ef8d031`.
- **Implementer brief**: `briefs/unparted-vertex.md` and
  `briefs/trace-then-fix-common.md`.
- **Row**: `work/embedchart/a-shared-vertex-the-chart-holds-on-one-clip-only-reads-no-zero.md`.
- **Probe branch**: `embedchart/unparted-vertex-review-<your letter>`.

This is a new separation between two faces that touch at a point,
which is exactly where a reading certifies too much: PR 7320's first
`curve_onward` was unsound in a way no suite row caught. Spend most of
your effort on claims 1–3.

## Claims to falsify

1. **`zero_of` names a circle's side through a lone vertex soundly.**
   Where the edge at the vertex is a circle on its own circle's chart
   line (`iso_is_circle`, `Along::of` whole), the side through the
   vertex is the face's zero.
   - Try a circle edge that leaves the chart line inside the cell.
   - Try a circle on a cone or torus parallel.
   - Try a spindle or sphere at a pole.
   - Try a seam at the vertex (a whole turn).
2. **The sphere through the circle holds every point of each member's
   circle, and its sign is read soundly.** The sphere is centred at
   `q + h·n` with radius `√(r² + h²·n·n)`, and `sphere_height` picks
   `h` by Gordan. Build a pair the circle's plane cannot part, where a
   sphere then certifies two faces that do cross near the vertex. The
   prism-edge body keeps 4 honest `Crosses`; find a body that should
   be `Crosses` and now reads `Embedded`. Then:
   - check that the interval evaluation of the sphere is outward at
     `Interval`;
   - run poses that are turned, moved far off and mirrored, beyond the
     body row's.
3. **`through_read`'s argument carries over unchanged.** It claims
   that `ψ` vanishes on the side's whole chart line, so `sign_on`
   reads the derivative across that line, and that the partner's zero
   is nothing or the vertex. Check what happens when `ψ` is a sphere
   and the chart line is a circle on a curved chart, so that the
   derivative across is not constant.
   - Does the mean-value argument hold over the whole rectangle?
   - Does the one-vertex path's comment, that the zero sets meet at
     `v` alone, still hold?
4. **Mutants M1–M5 go red on their rows.** Run at least M2 and M3.
   Write the mutant the PR did not run: for example, a sphere centred
   off the axis, or the wrong sign of `h`.
5. **No `Crosses` became `Embedded`, and no pinned refusal turned.**
   Use the census door on bodies the PR did not ask:
   - `contact11_*`;
   - the `germ_*` families;
   - `parallel_cylinder_join`;
   - `intent_s6_d_tangency`;
   - the tour.
6. **The re-pin is honest.** The old row
   `a_wall_and_a_corner_at_a_vertex_mid_line_certify_under_the_lines_plane`
   pinned a split; that case now certifies, under the new row. Check
   the new row's tangent-corner case still splits for the right
   reason.
7. **The §5 sweep and its second pass are complete.**

## Siblings

PR 8046 (`embedchart/clip-end-cover`) is under review on the same
file. If this PR's reading depends on what that one changes (the
fillet group, the half rod's remaining refusal), say so. Do not review
8046.

## Out of scope

- The design question on tangent rims refusing `SecondOrder` at the
  root (filed P2).
- The red rustdoc gate on main.
- The `ruled_region_rows` census count, which is GREEN's.
