# EMBEDCORNER re-measure, tree STUCK: report

Lane `embedcorner-remeasure-stuck`. Tree: `origin/embed/stuck-typing` at
`e8d3e2cd5f`, measured as it stands. Its base is EMBED's landing branch
`66370b338c`, **not current main**; main was not merged in. Per-row
tables: `measure/remeasure-stuck.md` on `embedcorner/remeasure-stuck`.

In this tree, "the both-stuck return" is `departure`'s `stuck_together`
refusal: both parts `Structural` and stuck at a common vertex or edge,
refused with no split. Every such return traced here is a plane and a
cylinder both stuck at `beside_curve`'s unread corner, at the same
vertices.

## Rows

1. `a-plane-corner-where-a-line-runs-on-tangent-into-an-arc-reads-no-leaving`:
   **PARTIAL.** Of 42 tests, 31 hold, 11 MOVED and 0 SAME (943 door asks:
   897 embedded, 46 refused). No traced refusal is `leaves_line`'s: the
   plane is never `Local`. Of the 11, one is row 4's exit (the compound
   corner). One refuses at f64 at depth 40 with both faces presented and
   no separator parting them: the plane by the one-run reading
   (`Of[Curve]`), the cylinder by `Of[Side]`. The other nine refuse only
   at `Interval`, with both faces presented and unparted at the depth
   floor (or the walk's own depth or pair budget).
2. `a-cell-holding-two-converging-walls-is-left-to-a-smaller-cell-that-never-comes`:
   **SAME, but not throughout.** Of 12 tests, 8 SAME, 2 MOVED and 2
   mixed; none holds. Most refusals end with a face `Local` at
   `beside_curve`'s last arm, the row's site (instrumented). MOVED:
   - `tang_circle_cylinder`: the plane is typed `Structural` at
     `beside_curve`'s unread corner;
   - `split_section_rings::a_split_across_a_ringed_wall…`: the both-stuck
     return.

   Mixed:
   - `split_across_a_revolve_seam::a_plane_touching_a_bore_rim…`: 24 of
     its 64 refused asks are the both-stuck return;
   - `reach_split_gate_window`: 7 both-stuck, and some pairs of two
     presented `Of[Curve]` faces that nothing parts.
3. `a-vertex-alone-quadrant-a-cell-holds-along-one-edge-has-no-width-to-depart-across`:
   **HOLDS** (4 of 4; 559 f64 asks, all embedded).
4. `a-corner-of-two-curves-is-read-as-no-run`: **SAME.** The barrel and
   the compound corner refuse plane × torus across an arc at depth 40:
   the plane is `Structural(Vertices[20v1]/[21v1])` at `beside_curve`'s
   unread corner and the torus is presented, so this is not the
   both-stuck return. The barrel now also refuses at `Interval`. The
   three `presentation_rows` pins pass as pinned, and the suite row's
   bodies (without the barrel) all embed.
5. `a-lunes-cavity-refuses-its-shell-at-interval`: **HOLDS** (3 of 3).
   The row's pin is gone on this tree, re-pinned as
   `a_two_arc_lunes_hollow_holds_at_both_scalars_in_every_placement`,
   which passes: the `Interval` hollow builds and every placement
   embeds. The old exit was the both-stuck return, which this unit
   narrowed.
6. `a-cell-whose-side-lies-a-rounding-off-a-curved-edge-reads-local-at-every-depth`:
   **SAME.** The radius-0.7 drum still runs out of depth (its pin
   passes). The disc `1v3` is `Of[Curve]` at the half-circle `u = 0.35`
   and the half-annulus `2v1` is `Local` in the cell just outside it.
   That `Local` is neither `beside_curve`'s last arm nor `unread`;
   `graph_read`, the row's site, was not instrumented. The collinear-cap
   drum holds.
7. `a-plane-cell-holding-an-arc-and-a-line-across-a-thin-face-reads-local`:
   **PARTIAL.** Of 11 tests, 10 hold and 1 MOVED. The census's
   plane/plane exits are all gone. The one left is
   `wedge_end_doors::a_plane_tangent_to_a_hole_answers_every_op`: a plane
   × cylinder pair sharing vertex `5v1` alone, both presented
   `Zero::Point` and not parted at depth 40 (the plane is tangent to the
   hole, by the fixture's name).
8. `two-plane-faces-on-one-line-through-a-vertex-they-share-alone-refuse-at-interval`:
   **HOLDS** (2 of 2; 32 f64 and 22 `Interval` asks, all embedded; the
   whole body holds at both scalars in every pose).
9. `the-line-edges-plane-bisects-by-headings-read-off-the-rectangles-middle`:
   **MOVED.** 42 of 189 asks refuse, and none at the bisector. 30 reach
   depth 40 with a plane `Structural` at `beside_curve`'s unread corner
   or a cylinder `Local`. 12 are the both-stuck return at the root
   cells. Only the first refused pair per solid is seen, so this shows
   the bisector's pairs are no longer first, not that they are gone.

**Across rows:** `beside_curve`'s unread-corner `Structural` is the most
common exit that isn't a row's own cause. It appears in rows 1, 2, 4
and 9, and is under every both-stuck return seen here.

## Harness port

- **The door.** `tmp_gate` from `d06731f949`, adapted. `embedded` takes
  a `Geometric` on this tree, so the door is asked from
  `AtRestBody::validate` with `done.geometric()` (the verdict's own
  facts).
- **The trace.** Replaces `3eba5ca7ca`'s inline `[T]`/`[B]` prints, which
  don't apply to this tree's `departure`. `departure` is wrapped, and
  each refusal prints both presentations, with the `stuck_together`
  return tagged. Each depth or pair floor prints its last split's pair.
  `Structural` carries its site (18 sites); `Local` carries a site only
  at `beside_curve`'s last arm and at `unread`.
- **Trace caveat.** A `Budget` verdict comes from the walk's other split
  path, so its `[D]` pair can be stale. The tables flag those.
- **Commits:** `b639a5172e`, `cb5375f02b` (the `Local` sites). Both are `MEASUREMENT ONLY:`.

## Broken or inexact

- **Release builds don't fit.** Compiling `sweep`'s and `editor-core`'s
  `all` test crates at opt-level 3 was OOM-killed (SIGKILL) in this
  container, even at `-j1`. I used the dev profile throughout, so every
  timing is dev.
- **Not run to the end.** `reach_split_gate_window::a_cut_clear_of_the_faces_window_splits`
  timed out at 2,400 s (dev). Its counts are the 441 asks made before
  that.
- **Inexact enumerations.**
  - Row 2: 12 tests for the row's 11, because `split_section_rings` has
    two cylinder-bucket tests where the row implies one.
  - Row 7: 11 for the row's 10, because `wedge_end_doors` has seven
    plane/plane tests against the row's six.
  - Row 1: exact (42, as its latest measurement section scoped it).
- Row 6's refused-cell count isn't recorded (the passing pin prints no
  receipt).
- Nothing on the tree is broken: every test passed except the one that
  timed out.

## Where

- Branch `embedcorner/remeasure-stuck` (never merged).
- Results file `measure/remeasure-stuck.md`: blob `007e4636ce`, commit
  `bfe14afe5c`.
- Wall time about 2 h 25 min (08:53 to 11:18 UTC). Builds took about
  35 min of that, including two OOM-killed release attempts; test runs
  took about 1 h 20 min, partly in parallel.
