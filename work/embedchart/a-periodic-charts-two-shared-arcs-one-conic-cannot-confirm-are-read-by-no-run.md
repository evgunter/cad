---
id: a-periodic-charts-two-shared-arcs-one-conic-cannot-confirm-are-read-by-no-run
kind: issue
title: A periodic chart's corner of two shared arcs of one curve is read as one run on a cylinder (periodic-both-shared), a cone (PR 8806) and a torus (the fat corner bar, fat-bar)
status: closed
closed: 2026-12-16
pr: 9443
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
`wall_image(s, e).is_none()` guard then left the torus's two shared walls
to no reading (lifted on 2026-12-16, below). The same branch argued `curve_onward` on a torus for two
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
  undecided. The `wall_image(s, e).is_none()` guard blocked them then.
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

## 2026-12-15: re-measured after `Form::Cap` (`embedchart/fat-bar`)

Measured on main `ce76702ed2` (after PR 9422) through the census door on
`origin/embedchart/fat-bar-measure` `066183b0de` (dev profile at
opt-level 1, about 7 min a run). The witness is
`germ_plane_torus_spiric::the_fat_corner_bars_lens_is_the_true_body`:
265 solids at the door, all `f64`.

| tree | Embedded | Refused | plane × torus corner | torus × torus seam |
|---|---|---|---|---|
| main | 241 | 24 | 12, depth 0, both-stuck return | 12 |
| `TMP_WALLS` (the guard lifted, `walls_run`) | 241 | 24 | 12, at the depth floor (depth 68 to 74) | 12 |
| `TMP_RUNCAR` (the carrier arm reads a run) | 241 | 24 | 12, depth 0 | 12 |
| both | **253** | **12** | **0** | 12 |

No `Crosses` in any tree. Seen at the door, the 12-07 count of 68 refused
asks is 24 refused solids today.

**Trace (main, the guard lifted).** The stamp on the both-shared arm
reads the torus corner as two spiric wall images. Both are read
(`reads_curve`), the lean is undecided, `lies_back` is false and
`walls_run` was true. Only `wall_image(s, e).is_none()` failed. With the
guard lifted, the torus presented at depth 0 (`Of(Curve)`), and
`graphs_of` offered separators (`n = 1` or `2`; on 12-07 it offered
`sep=[]`). Each separator signs one face and leaves the other unsigned,
`[None / At(..)]`, so none parts the pair. In the refusing cells at the
floor (pair `4v7`/`5v5` at `10v1` and `13v1`, and `6v1`/`7v5` against
`16v5` at `24v1` and `30v1`), the plane is `Of(Curve)`, and its curve is
a run through the vertex (`run=true`): the plane's own both-shared
reading takes its two spiric arcs as one run. The torus is
`Local(None)`: `present_curved` fails on both column axes (one `Local`,
one `Structural`), and so does every corner pair of 3 or 4 walls. The
torus carrier reads the plane's `Form::Cap` as zero along the run's
first arc (`is_zero` true). But `sign_on`'s carrier arm then read no
run (`(None, _) => run.is_none() && ..`), so it signed nothing, and the
plane's carrier had no torus presentation to sign. Both are what the
2026-12-16 section changed.

**What would read it.** The plane's run is two shared spiric arcs, and
both lie on the torus. A carrier arm that signs a curve's run where the
next edge's image is zero under the carrier too turns every plane ×
torus solid. The probe (`TMP_RUNCAR`) skips that next-edge check, so it
is not a fix. A sound version reads the next edge's own image (its
`Form::Cap` or `Wall`) against `ψ` and asks it to be zero at the band.
That changes what separator 1 reads, but it needs no graph separator.
Neither half alone turns anything.

`a_wall_and_a_cap_sharing_two_arcs_of_one_ellipse_hold` holds on main at
both scalars in all 10 poses: 40 / 40 `Embedded` at the door, 22 `f64`
and 18 `Interval`. Its parked reading has landed (PR 8776), and nothing
here waits on it.

The other 12 refusals are filed:
`two-torus-faces-across-a-seam-in-the-seamed-fat-torus-are-both-unpresented-at-the-seam`.

## 2026-12-16: the torus read (`embedchart/fat-bar`)

Landed on the orchestrator's go (option A plus the guard lift):

- `reading_in`'s both-shared arm reads a torus's corner of two shared
  wall images at a straight angle as one run (`walls_run`), as it already
  reads a cylinder's (`ruled_run`).
- The carrier arm signs a curve run on along its next edge only where
  the carrier also vanishes along the next edge's own image, read at the
  band over its whole span in 16 pieces (`Curved::run_zero`, the image
  in `Curved::next`). `present_curved` fills that image for a run of two
  shared curves. Every other run is refused as before.

At the census door, `the_fat_corner_bars_lens_is_the_true_body` went from
241 `Embedded` / 24 refused to 253 / 12, with no `Crosses`. The six bodies
it turns are the fat one-face torus with its vertex at `π`, the ops
`T ∪ P`, `P ∪ T` and `T ∖ P` at B5 and B5′. They are now pinned in all
five poses at both scalars
(`a_torus_wall_corner_against_its_cutting_plane::the_fat_one_face_ring_holds_its_corner_bars_at_its_vertex_in_every_pose`).
The 12 refusals left are the seamed torus's
(`two-torus-faces-across-a-seam-in-the-seamed-fat-torus-are-both-unpresented-at-the-seam`).

## 2026-12-16: the cone half re-measured

EMBEDCONE's `a-cones-section-arc-is-presented-as-a-curve-by-no-reading`,
which this row cited as the cone's blocker, closed on 2026-12-10 (PR
8806). A cone's focal section row is now read as a curve (`Form::Row`),
and `ruled_run` reads the wall's two shared focal arcs as one run through
their vertex. Re-measured on `embedchart/fat-bar` (main `8fb286f5f3`
merged) through the census door, on the `reach_cone_split` and
`a_cone_apex_on_a_plane_through_it` suites (19 tests, 1236 asks):

- 1233 asks are `Embedded`.
- 1 is refused, `a_wedge_cut_along_two_rulings_through_its_apex_refuses_two_apex_vertices`,
  at its apex (the test's own pin).
- 2 read `Crosses`, `a_plane_meeting_a_tipped_cone_at_its_apex_alone_keeps_it_whole`,
  a coincidence at the apex.

None of these is a corner of two shared arcs. The counts are identical
with the carrier arm of main, before this PR. The row's two
`self_intersection_proves_injectivity` cone witnesses are no longer in
the tree under those names. So the cone's both-shared corner is read,
and nothing measured waits on this row. It closes when PR 9443 merges.

## Closed (2026-12-16, PR 9443)

PR 9443 merged at `e905b93a7a` after dual Opus review and one fix pass.
- The torus half: the guard lift (`walls_run`) and the carrier arm's run read (`Curved::run_zero`, a run signed only where its next edge's own image is zero at the band over its whole span). The fat bar moves from 241 / 24 to 253 / 12, with no `Crosses`.
- The cone half: landed earlier by PR 8806 (`ruled_run`). Re-measured as byte-identical to main.
- Every next-image form is pinned with a negative and a crossing (Cap, Wall, Harmonic). Every mutant is red, M1–M7 and M10.
- Residue: the seamed torus's 12 refusals (`two-torus-faces-across-a-seam-in-the-seamed-fat-torus-are-both-unpresented-at-the-seam`, P2) and the stuck typing (`a-face-whose-both-shared-run-the-carrier-signs-is-still-typed-stuck-by-unsigned-against`, P3).
