# EMBEDCHART — a face's extent read at its corners (implementer brief)

Unit row:
`work/embedchart/a-cell-just-past-a-curved-faces-line-keeps-a-sliver-of-its-extent-with-no-zero.md`
(P0). Read the row first.

- **Branch**: `embedchart/extent-sliver`.
- **Review tier: dual.** A change to the extent every chart presentation
  reads through `sheets`.

Read `briefs/trace-then-fix-common.md` (same branch) first; it binds.

## The design (two designers agreed after two rounds; build it)

Probe branches with measurements (measurement only — take ideas and
harness, not code): `origin/embedchart/design-sliver-A` (per-axis
`extent_of` in `clearance::boundary_of`, `PROBE_EXTENT`/`PROBE-REFUSED`
prints) and `origin/embedchart/design-sliver-B` (`02ba873`; env switches
`PROBE_JOINT`, `PROBE_AXIS`, `PROBE_TOUCH`, `PROBE_PRINT`,
`PROBE_NOASSERT`; it edits the pocket test to print every leg).

Reading 2 (the touch vacating a cell at a convex corner) is rejected. The
fix is in `clearance::extent_of` / `boundary_of`, local, reading `iso_of`:

1. **One row type.** Replace `Row::Ends` / `Row::Bulging` with one row:
   its ends in chain order (`entry_exit`), its chart box, a monotone flag
   per axis, and the axis it holds as a coordinate line (by `iso_of`), if
   any. Monotone on an axis: an iso line or arc, a harmonic `Angle`
   channel (`phase + winding·t`), a `Free` channel with `a = b = 0`
   (`c + l·t`). Anything else is not monotone.
2. **Meet each joint.** At each consecutive joint of the outer loop's
   lift where row i holds axis k and row j moves monotonically on k,
   j's end on k becomes the **overlap** of the two end enclosures. Where
   they do not overlap, nothing changes (this is what makes a winding
   loop's closing joint safe — the neighbour is a turn away). Skip a
   joint where both rows hold k (a pole meridian pair, a line
   continuing), and **skip joints on the chart's singular set** (poles,
   apexes): there the two rows' ends are different chart points and a
   partial overlap could drop part of a true end.
3. **Hull per axis.** On an axis where a row is monotone, it contributes
   its two (met) ends; on any other axis, its box.
4. Keep `bulged` (the wrap guard) for any row that uses its box on any
   axis.

Soundness: two sound enclosures of one vertex intersect soundly; a
monotone axis's extremes are at its ends. The extent never shrinks below
the face's true hull, and `face_extent`'s check (each line meets the
extent and has room on its face side) still passes. After the change a
cell past a line overlaps the extent's copy by at most the touch's
`few_ulps(hi)` ≤ `chart_slack`, so `sheets` reads it `Missed`. **No new
concession; `chart_slack` unchanged; no change to `injective.rs`.**
Pin the ulp boundary case (designer A): the copy moves by a rounded
`f64` add, the line by an interval add, so at |hi| ≥ a turn they can
differ by an ulp.

Both measured: the per-axis read alone moves nothing; the joint meet
alone closes the pocket legs but not the torus legs; together they
close all of these.

## Witnesses (main `ac5aa95`; pins now proving under the probes)

- the torus/cylinder cut row's two pinned `Interval` legs (turned, a
  hundred off), refused across edge `7v1` → Embedded;
- `sweep::all band_closed_mixed_chain::every_edge_of_a_rounded_pocket_filleted_is_embedded_in_every_pose`:
  three pinned legs (on the grid: as built, turned, a hundred off) →
  Embedded. **This test is red on main** (its pin expects an edge
  refusal, main refuses at vertex `27v3`); GREEN tracks it as
  `work/green/the-rounded-pocket-embedding-row-pins-an-edge-and-reads-a-vertex-on-main.md`.
  Re-pin it here, and say in that GREEN row (dated note) that this unit
  re-pins it, rather than closing GREEN's row yourself;
- `a_nodes_corners_hold` at `Interval` on the grid: `Holds` where a
  refusal was pinned (A only — confirm);
- the crossing rods' three off-grid `Interval` legs: Embedded (A only —
  confirm); and the row `a-crosss-cap-and-wall-refuse-across-their-rim-at-interval`
  that `a_nodes_corners_hold` pins moves: re-measure it and update it;
- the three sweep witnesses the row names
  (`turned_and_moved_rounded_rectangles_chamfer_whole`,
  `the_short_and_close_witnesses_build_at_their_closed_forms_at_interval`,
  `a_turned_l_plates_run_builds_at_interval`) already build on main;
  say so in the row.

Test files are modules of one `all` target: `--test <file>` fails.
Run topo's `clearance`/`injective`/`extent` units and the full kernel
suite; designers ran neither in full.

## Rows to file (separate, with the designers' evidence)

- `Lift`'s corner (`IsoLine`/`IsoArc` only) and `clearance::iso_of`
  (also a harmonic with a constant channel) are two definitions of
  "coordinate line"; unifying them widens `Lift::runs`/`stored_corners`
  callers (`quad_lane`, `chart_region`, `spline_trim`,
  `boolean::spline_known`, `replace_face`). EMBEDWALK or unowned —
  file under `embedwalk`.
- `row_of`'s box over a non-monotone row's whole span is loose; piece
  boxes (as `posed_extent` with `pieces_of`) for axes that turn back.
  File under `embedwalk`, unmeasured.
- Note on the P1 row
  `a-clips-edge-end-a-rounding-wide-at-interval-reads-as-reaching-the-cell-past-it`:
  `boundary_of`'s `images` read each half-edge's ends by `pcurve.eval`,
  feeding reach and cover; the same joint meet likely fixes it. Add a
  dated note there; do not fold it in unless it falls out for free.

## Ownership

`clearance.rs` is EMBEDWALK's; there is no active EMBEDWALK lane. Add a
dated "Note from EMBEDCHART" to `work/embedwalk/log.md` naming this unit,
its branch, and what it changes (other programs do this).

## Fence and couplings

- Live on this track: `embedchart/reflex-present` (injective.rs
  presentation; no overlap expected) and PR 8236
  `embedchart/lens-pencil`. Merge main as things land.
- Not the reflex rows; not `chart_slack`; not `posed_extent` (check once
  whether a pose's extent overhangs the same way and say so).

## Done

The common brief's "What must hold" and "Report", plus before/after on
every witness above, the ulp-boundary pin, and the rows filed.
