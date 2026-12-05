# EMBEDCHART — an end at a corner is the corner (K) (implementer brief)

- **Branch**: `embedchart/clip-end-k`, from main `bf27674e5da9a24ba51c66a7cad4e886490ae299`.
- **Review tier: dual.**
- **Rows it closes**:
  - `work/embedchart/a-clips-edge-end-a-rounding-wide-at-interval-reads-as-reaching-the-cell-past-it.md` (P1);
  - `work/embedwalk/two-definitions-of-a-coordinate-line-lifts-corner-and-clearances-iso-of.md` (P3, EMBEDWALK's: note it in `work/embedwalk/log.md`);
  - likely `work/embedchart/a-crosss-cap-and-wall-refuse-across-their-rim-at-interval.md` (P2). Confirm it, don't assume.

Read `briefs/trace-then-fix-common.md` (same branch) first; it binds.
Then read the two designers' reports. Designer A's is on
`origin/embedchart/design-clip-end-A`, with the probes `PROBE_K`,
`PROBE_MISS` and `PROBE_CLIP`, and designer B's gate
`CLIPEND_RATE_EXACT` included. Designer B's probes are on
`origin/embedchart/design-clip-end-B`. Both designers recommend K.

## The defect (measured on main by both designers)

At `Interval`, the bore wall's floor arc is a `Harmonic` rim:
`u = Angle{phase 0, winding 1}`, with `v` constant. Its `u` end is
`pcurve.eval` at the stored `t1`, which gives
`[2π − 3e-15, 2π + 6.2e-15]` in every non-mirrored pose. Moved back a
turn, it reaches 5.3e-15 past `u = 0`, against `few_ulps(0)` = 1.8e-15.
So `meets` reads the floor as reaching the cell `u ∈ (0, ·)`. In the
same cell, the touch reads the seam ruling the floor ends on (vertex
`6v3`) as **outside**.

That is two readings of one vertex that disagree. In the turned pose
the cell's `v` side lands at −3.44e-15, so the floor's line is inside
the cell, and the cell refuses `Local` at every depth. The crossing
rods' `Local` (`curved_walls` → `beside_line` → the inner
`present_chart_in`) is fed by the same end values.

## The fix (K)

**Where a coordinate-line image ends at a vertex shared with a line
holding the other axis, its end in `boundary_of`'s `images` is the
lift's meet.** That is the corner itself, the one spelling
`Lift::joint_point` states. It is not `pcurve.eval` at the stored
parameter.

1. **One definition of a coordinate line (the P3 row).** `Lift::corner`
   and `Pcurve::held_line` see only `IsoLine`/`IsoArc`.
   `clearance::iso_of` also sees a harmonic with a constant channel.
   Unify them into one definition that both read. Callers it reaches:
   `Lift::runs` and `stored_corners`, `quad_lane`, `chart_region`,
   `spline_trim`, `boolean::spline_known` and `replace_face`. Trace
   each caller and say in the PR body what changes for it.
2. **The images' ends read the corner.** Read the meet period-aware,
   through `Lift::corner`, not designer A's `|Δ| < 1e-9` probe guard.
3. **The tie.** Under K, at the pin cell, the floor's copy ends at
   exactly `few_ulps(0)` = 1.7763568394002505e-15. That is the touch's
   own comparison read once, so the reach and the touch cannot disagree
   (designer A). Designer B asks that the meet's held value be read on
   the stored branch and moved by an integer count of turns once,
   relative to the cell, as `Lift::stored_corners` does, not by a
   round trip of TAU-enclosure moves.
   - Do that if it is not already how `Lift::corner` reads.
   - In either case, land a **unit row that pins the tie**: the reach
     and the touch read the same value against the same bound, so a
     one-ulp drift goes red.
4. **No new ε concession.** The reach entry in `injective.rs`'s "ε
   concessions" gains one sentence: an end at a corner is read as the
   corner, so there the reach is the touch.

**Do not** change `geom_brep::angle_rate` in this unit. The exact slope
lands after K as its own unit. Measured alone, it reddens two green
rows (`a_nodes_corners_hold` on-grid ∪ mirrored, and
`a_two_arc_lunes_hollow…` split at 0 mirrored); under K they are green.
In the PR body, report the result of B's `CLIPEND_RATE_EXACT` gate on
your branch, so the follow-on unit starts measured.

## Rows (measured moves under designer A's probe)

- `a_wedge_through_a_collar_holds_beside_the_seam_in_every_pose`:
  Embedded in all 5 poses at both scalars. Retire
  `assert_refuses_at_the_wall_beside_the_seam`, or re-pin it.
- `the_crossing_rods_booleans_are_embedded_in_every_pose_at_a_vertex_alone`:
  `A ∪ B` and `A ∖ B` mirrored at `Interval` go Embedded. Re-pin
  them, and correct the comment that says they are "stamped at the
  guard".
- `a_nodes_corners_hold`: off the grid, ∪, mirrored at `Interval`
  holds. Re-pin it, and close or annotate the a-crosss-cap row.
- A mutant: `images`' ends read by eval again. All of the above go
  red.

Every re-pin needs its argument. A moved verdict is true only if K
certifies that cell.

## Siblings

`embedchart/grid-on-line` (open PR, in flight) cuts a cell holding a
chart corner strictly inside it, at the corner's stored line. K reads
an end **at** a corner. Designer A proposes one helper on `Boundary`
(vertex → its two lines) read by `corner_cut`, `run_on` and the image
ends. Don't name it `corners`: `Boundary::corners` already exists for
`extent_of`.
- Grid-on-line may land first. Merge main when it does (a merge
  commit, never a rebase), and fold its corner read onto the helper if
  that is small.
- If it is not small, file a row.
- Grid-on-line's tip changes the wedge-through-collar pin (Embedded at
  `33126c47e`, panicking at `582bdc11a`). Reconcile that pin on the
  merged tree.

Also file:
- `inward`, `meets` and `covered` grant `few_ulps` at the cell's
  scale on a periodic axis, where `sheets` reads `chart_slack` at the
  scale of a turn (designer B);
- `on_cell_side` reads the raw cell, not the rect clipped to the
  extent (designer A, unsure).

Hosted CI's per-PR gate selects only the slow tests the diff names, or
whose files it edits. Run the rows above yourself, plus the injective
rows, `sweep::all` filters `self_intersection_proves_injectivity`,
`a_reflex_corner`, `embed` and `clearance`, and `topo --lib`.
Open a PR and do not merge it. Report via send_message to "@parent".
