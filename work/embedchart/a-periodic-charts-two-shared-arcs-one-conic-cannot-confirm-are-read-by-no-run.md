---
id: a-periodic-charts-two-shared-arcs-one-conic-cannot-confirm-are-read-by-no-run
kind: issue
title: A torus's corner of two shared wall images at a straight angle is read by no run, and no graph separator parts two spiric runs (the fat corner bar); the cylinder's corner is read since periodic-both-shared, the cone's waits on EMBEDCONE
status: dispatched
branch: embedchart/fat-bar
opened: 2026-12-03
priority: P1
cost: H
refs: [a-corner-whose-two-edges-are-both-on-the-shared-cell-is-read-on-no-chart, two-arcs-of-one-ellipse-stated-a-quarter-turn-apart-are-not-one-conic, a-pair-sharing-two-arcs-of-one-conic-and-the-vertex-between-them-has-no-corner-reading]
---

## Finding

Left by `embedchart/both-shared` (the both-shared corner unit). `corner_of`
now names a corner whose two edges are both on the shared cell
(`Corner::both`), and `reading_in` reads it at a straight angle only: as one
conic (`Reading::Conic`, `continues`), or as one run of the two curves
(`Reading::Curve`, `curve_onward`) on a chart with no periodic axis. On a
cylinder's or a cone's chart, where `one_conic` does not confirm the two arcs
one conic, the corner has no reading at any depth, the face is `Structural`
at the vertex, and the partner, which reads the corner (a plane's run), is
stuck against it (`unsigned_against`): the pair refuses
`Uncertified { Departure }` at `departure`'s both-stuck return.

Witnesses:

- `self_intersection_proves_injectivity::a_pencils_cut_holds_above_and_refuses_below_at_its_walls_seam`:
  below each cut the cylinder's section ellipse is cut by the wall's own seam
  into two arcs, both shared with the cap, `one_conic` false (two stated
  ellipses), cosine −1. 8 asks at `f64`, 6 at `Interval`.
- `self_intersection_proves_injectivity::a_wall_and_a_cap_sharing_two_arcs_of_one_ellipse_hold`
  at `Interval`, every pose: the lifted ellipses' frames are brackets, never
  one conic (`one_conic`'s lifted arm reads `one_value`), so the wall's
  corner is unread; at `f64` the same bodies hold.
- the cone witnesses (`reach_cone_split`, `a_cone_apex_meets_a_vertex`,
  `a_split_cone_refuses_on_a_pair_holding_its_wall`): the cone's two
  `focalsection` arcs, both shared, which no reading presents as a curve
  (EMBEDCONE's `a-cones-section-arc-is-presented-as-a-curve-by-no-reading`).

## What a fix needs

The run through the vertex on a periodic chart: `curve_onward`'s periodic
gate lifted, the next edge's lift chosen by the whole turn that puts it on
the vertex and that turn carried into the reach. The curve-corner trace
probed it (`TMP_PROBE_PERIODIC` on `origin/embedchart/trace-curved-corner`,
`bb19a1bbd`/`5535a5aad`): it reads the pencil's wall as a run. With the
graph over two runs (`graph_of`, this unit) the pair would then be asked of
the graph; that is not measured. Or `one_conic` read up to the statement
problem (EMBEDCONE's parked row), which would read the pencil's and the
`Interval` wall's arcs as one conic and the existing reading would take them.

## 2026-12-05: a torus's two shared wall images (the fat corner bar)

Measured by `embedchart/torus-wedge` (census door on
`embedchart/torus-wedge-measure`, dev opt-level 1):
`germ_plane_torus_spiric::the_fat_corner_bars_lens_is_the_true_body` has
12 asks that refuse at depth 0 (`departure`'s both-stuck return) with the
torus side `Structural` at a corner whose two wall images are both on
the shared cell (`reading_in`'s both-shared arm, stamped there, then
`beside_curve`'s unread corner) and the plane side `Local`. That arm's
`wall_image(s, e).is_none()` guard leaves the torus's two shared walls
to no reading. The same branch argues `curve_onward` on a torus for two
wall images (`walls_run`: their reach on either axis is under a turn),
which is the periodic gate lifted for wall images; whether the both-shared
arm may take it at a straight angle is not checked.


## A reading parked on this row (2026-12-07)

`a-planes-four-walls-at-one-vertex-are-read-by-no-presentation` is parked
on this row. Its reading (`embedchart/plane-four-walls` at `fee65f4046`)
presents the cap of `a_wall_and_a_cap_sharing_two_arcs_of_one_ellipse_hold`
at `Interval`, but the pair still refuses while the wall's corner here is
unread. Once this row lands, the two must be re-measured together.

## 2026-12-07: the cylinder read, the torus and the cone left (`embedchart/periodic-both-shared`)

Traced on main `84ff9bfa26` through the census door, with a stamp on every
guard of `reading_in`'s both-shared arm
(`embedchart/periodic-both-shared-measure`, dev profile at opt-level 1):

- **Cylinder** (the pencil, the `Interval` wall): two `Ellipse` arcs, both
  shared and read, lean undecided, tangents opposed, `one_conic` false.
  **Only `runs_through` failed.**
- **Torus** (the fat bar): two `Spiric` wall images, both read, lean
  undecided. The `wall_image(s, e).is_none()` guard blocks them.
- **Cone**: `reads_curve` is false on both focal arcs in all 50 stamps.

**Landed:** a cylinder reads its corner of two shared conic arcs, the other
under a turn (`cylinder_run`), as one run through the vertex, in
`reading_in`'s both-shared arm and in `graph_read`'s `runs_on`.
`curve_onward` already lifts the other edge by the turn that puts its end
on the vertex. The two need not be one conic.

What moved at the census door (before → after):

| Witness | before | after |
|---|---|---|
| pencil | 8 / 32 f64 and 6 / 20 Interval refused | every ask `Embedded`, now in five poses (56 f64, 38 Interval) |
| wall + cap | 8 Interval refused (cap and wall stuck) | 8 Interval refused (cap stuck at its four walls, wall read) |
| wall + cap with `embedchart/plane-four-walls` merged over the lane | — | 10 / 10 poses hold at `Interval`, 18 / 18 `Embedded` at the door |

Unchanged: the fat bar (68 refused), `a_split_cone_refuses_on_a_pair_holding_its_wall`,
`reach_cone_split` and `a_cone_apex_meets_a_vertex` (297 E, 54 R, 2
`Crosses`, before and after).

**Left on this row: the torus.** A probe that also lifted the torus guard
(`walls_run`) presents the torus side (`Torus:Curve`). `graphs_of` then
offers the pair no separator (`sep=[]`), so 8 asks split to the depth
floor instead of refusing at once, and none turns. Reading it needs a graph
over two shared spiric runs, which is EMBEDSMOOTH's separator ground (noted
on `work/embedsmooth/log.md`). The cone waits on
`work/embedcone/a-cones-section-arc-is-presented-as-a-curve-by-no-reading.md`
(note there).

## Released (2026-12-08, PR 8747)

The cylinder half landed in PR 8747 (`cylinder_run`, dual review). The torus residue above stays open, and needs a graph separator over two spiric runs (EMBEDSMOOTH's ground).
