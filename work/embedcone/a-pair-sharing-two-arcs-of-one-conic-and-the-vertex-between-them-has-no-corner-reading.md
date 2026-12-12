---
id: a-pair-sharing-two-arcs-of-one-conic-and-the-vertex-between-them-has-no-corner-reading
kind: issue
title: A cone wall and a cap that share two arcs of one section ellipse and the vertex between them refuse at depth 0: the wall reads its focal arcs as no curve, and no run crosses the cone's seam
status: closed
opened: 2026-11-30
priority: P1
cost: H
pr: 8806
branch: embedcone/cone-two-arc-run
closed: 2026-12-10
---



## Finding

From `embed/cone-image` (2026-11-30), traced on the landing branch at
`c4b7aaf991` with that unit merged in; the exit is in code that unit
does not change.

**The body.** A frustum revolved a full turn (one band wall, LATHE)
and split by a tilted plane that runs out through the top cap, the side
below: `CAP_CUT` in
`crates/sweep/tests/self_intersection_proves_injectivity.rs`,
`((0.7, 0.31, 0.9), (0.86, 0.3, 0.7), false)`, and the same shape with
the tilt toward a ruling, `(0.86, 0.3, 0.0)`. The section through the
wall is cut in two by the wall's wrap edge, so the cone wall and the
cut cap share BOTH arcs of the section and the vertex where they meet.

**The pair and the exit.** `topo::clearance::embedded` refuses
`Uncertified { Departure }` on the cone wall against the cut cap across
one of the arcs, at depth 0, at `f64` and at `Interval`, in every
placement (as built, turned, a hundred out, mirrored). Both faces are
`Structural`, both at `beside_curve`'s unread corner
(`crates/topo/src/injective.rs`), at that one vertex: its two walls are
the two arcs, both on the shared cell, and `corner_of` answers `None`,
since it names a corner by a wall read on the shared cell and another
that leaves it. `reading` is never asked. So neither the one-conic
admission (`one_stated_conic`) nor any chart's curve reading decides
it: with the tilt toward a ruling the two arcs are stated a half turn
apart, one the other restated, and the pair refuses all the same.

**It is a corner kind with no reading on any chart.** For two straight
sides the presentation has `Zero::Corner`; for two arcs of one conic
through a shared vertex there is nothing. A cylinder cut out through a
cap by the same split has the same pair.

**Band P1**: a valid body a kernel verb builds every day (a cone or a
cylinder cut obliquely through a cap) that the certificate refuses, and
a special case of "two shared sides meeting at a shared vertex" that
the straight sides already have a reading for.

## What a fix needs

An argument, on both charts of the pair:
- on the plane cap, the two arcs as one run of one conic through the
  vertex (the conic's own presentation, `plane_conic`, continued across
  the vertex), where the two are one stated conic; where they are two
  statements a rounding apart
  (`work/conic/a-sections-two-arcs-seamed-a-quarter-turn-apart-are-two-statements-a-rounding-apart.md`)
  that reading is not available and the corner needs another;
- on the cone or cylinder wall, the two arcs as one chart curve through
  the vertex, with the wrap edge ending there on the face's far side:
  three edges at one vertex of the face, which no corner reading takes.
  On a cone it also needs the section arc read as a curve at all, which
  no reading does
  (`work/embedcone/a-cones-section-arc-is-presented-as-a-curve-by-no-reading.md`);
  the cap cut would be that reading's first verdict-bearing body.

## Rows it turns over

`self_intersection_proves_injectivity::a_split_cone_refuses_on_a_pair_holding_its_wall`
(the cap cut, both scalars, every placement),
and any body through a cap cut's wall, whose crossing is not reached
because the body refuses here first.

## Note (2026-12-03, `embedchart/chart-image`, PR 8050)

The certificate's `plane_conic` is deleted by that PR: a plane's chart
curve is the image `geom_brep::chart_pcurve_over` derives
(`injective::plane_curve`), a harmonic row for a conic. The reading
named above would continue that row across the vertex. The claim is
unchanged.

## Since `embedchart/both-shared` (2026-12-03)

`corner_of` names the corner (`Corner::both`) and `reading_in` reads it at a
straight angle, as one conic or as one run on a chart with no periodic
axis. The cap's side is now read; the cone wall's is not (its section arcs
are `focalsection` rows, which `reads_curve` reads as no curve, and its chart
is periodic), so the wall stays `Structural` at the vertex and the pair
still refuses `Uncertified { Departure }`: at once, by `unsigned_against`,
which holds the cap stuck against the stuck wall where its corner has no
one-conic reading. Not closed by that unit: the wall's reading is this
row's and EMBEDCHART's
`a-periodic-charts-two-shared-arcs-one-conic-cannot-confirm-are-read-by-no-run`.

## Re-measured on main (2026-12-09, embedcone/cut-remeasure)

**Narrowed to the cone.** The cylinder half is answered by EMBEDCHART's
PR 8747 (`cylinder_run`): every cylinder cap cut measured holds at both
scalars. On a cone the exit is unchanged after PR 8129 and PR 8747: the
wall's two section arcs are `focalsection` rows, which `reads_curve`
reads as no curve, so the wall is `Structural` at the vertex, the cap is
held stuck against it by `unsigned_against`, and the pair refuses
`Uncertified { Departure }` at the vertex at depth 0. One case moved: a
cap cut whose two arcs are stated a half turn apart now holds at `f64`,
by the cap's side alone; it still refuses at `Interval`.

Measured on `embedcone/cut-remeasure-measure` at main `c090d42943`
(the census door harness, and read-only prints: `TMPBOTH` at every guard
of `injective::reading_in`'s both-shared arm, `BOTHSTUCK` at
`departure`'s both-stuck return with both faces' stored row kinds),
release build, ε default.

**The named bodies** (`tmp_row3_cap_cuts`; splits; four poses: as built,
turned, a hundred out, mirrored):

| body | `f64` | `Interval` |
|---|---|---|
| cone `CAP_CUT` (arcs a rounded quarter turn apart) | refused at `4v3`, 3 splits, 4 / 4 | refused at `4v3`, 3 splits, 4 / 4 |
| cone, the same cut toward a ruling `(0.86, 0.3, 0.0)` (arcs a half turn apart) | `Embedded`, 144 / 325 / 144 / 385 | refused at `4v3`, 2 splits, 4 / 4 |
| cylinder `(0.7, 0.7, 1.9)` cut `(1.75, 0.3, 0.7)` below | `Embedded`, 38 / 58 / 38 / 55 | `Embedded`, 63 / 94 / 63 / 101 |
| cylinder, the same toward a ruling `(1.75, 0.3, 0.0)` | `Embedded`, 75 / 81 / 75 / 89 | `Embedded`, 89 / 116 / 89 / 127 |
| cone `THROUGH_BASE` (no two-arc vertex) | `Embedded`, 188 / 374 / 188 / 386 | the same |

On main before PR 8747 (`40a4c3e886`, the same harness) the two cylinder
cuts refused at `Interval` in all eight asks, at `4v3`, wall
`Structural` with `one_conic` false; the cone rows read as above.

**The trace at the refusal** (cone `CAP_CUT` as built, every pose and
scalar alike): the pair is the wall `6v1` (`Cone`) and the cut cap `7v1`
(`Plane`). The wall's boundary is `1v3` and `5v1` (rim circles,
`Harmonic`), `3v3` (the wrap edge, a line with two uses), `9v5` and
`13v1` (the section's two arcs, `Ellipse` carriers, `FocalSection`
rows); the cap's is `9v5`, `11v1` (its chord on the top cap) and
`13v1`. At depth 0 the wall is `Structural(Vertices([1v3, 4v3, 6v3]))`
(`beside_curve`'s unread corner; `1v3` and `6v3` are the arcs' ends on
the top rim, unread there only because the cell is the whole face, where
the line arm of `reading_in` reads nothing), the cap is `Local`, and
`unsigned_against` types the cap stuck at `[4v3]`, the vertex where the
two arcs and the wrap edge meet. At the wall's corner there `TMPBOTH`
reads both arcs `curved`, `reads_curve` false on both, `runs_through`
false, `cylinder_run` false; `one_conic` false for `CAP_CUT`, true at
`f64` for the half-turn cut. The cap's corner reads `one_conic` false
(`both:plane:other`) in every refusal.

So the f64 half-turn cut holds because `reading_in`'s first arm reads the
CAP's corner as `Reading::Conic` (one stated conic, `one_stated_conic`'s
half-turn restatement), which `unsigned_against` exempts: the cap is not
stuck, the pair is not both stuck, and the walk parts it with the wall
left unread. At `Interval` the cap's two arcs are lifted brackets
(`a-cut-cones-cap-arcs-are-enclosures-at-interval-so-it-refuses-where-f64-holds`),
the cap is held stuck, and the pair refuses at once.

**The census** (the census door, `TMP_GATE`: every finished body's
solids asked through `topo::clearance::embedded` at its finish; the
cone/cylinder-bearing slice of `sweep::all`, 227 tests listed on the
measurement branch, 12,738 asks; the 15 tests with a vertex refusal
re-run one thread so each refusal's trace precedes its census line):

356 census asks refuse `Uncertified { Departure }` at a vertex. By the
trace before each:

| exit at the vertex | `f64` | `Interval` | census solids |
|---|---|---|---|
| **cone** wall `Structural`, both arcs `focalsection` (`reads_curve` false), cap held stuck (`BOTHSTUCK`) | 148 | 16 | **164** |
| **cylinder** wall read (`Local`, `cylinder_run`), the cap `Structural` at its four walls, `BOTHSTUCK` | 0 | 8 | 8 |
| two cones both `Structural` at a shared apex (not this row's) | 9 | 0 | 9 |
| a walk to the depth floor typed at a vertex (`site=budget`, plane/plane, cone/cone at an apex, cylinder/plane at a strut or a tangent rim; not this row's) | | | 175 |

The 164 cone solids, by test: `self_intersection_proves_injectivity::a_splits_section_is_one_ellipse_through_the_wall_and_one_or_two_arcs_through_a_cap`
80, `reach_cone_split::an_upright_cone_splits_at_every_pose_through_its_apex_faces`
46, `…::a_split_cone_refuses_on_a_pair_holding_its_wall` 12,
`…::a_cone_cut_out_through_its_base_is_embedded_by_its_line_corner_at_the_rim`
12 (`BASE_CUT_WRAPPED`'s two-arc vertex), `…::a_cone_below_a_steep_cut_is_embedded_by_its_line_corner_alone`
8 (intermediate bodies only; its own eight asks hold),
`…::a_cones_split_states_one_ellipse_through_its_wall_and_two_arcs_a_rounded_quarter_apart_through_its_cap`
6. The 8 cylinder solids are all
`…::a_wall_and_a_cap_sharing_two_arcs_of_one_ellipse_hold` at `Interval`:
the cylinder's side of this row is read there, and what refuses is the
cap's four walls (EMBEDCHART's
`a-planes-four-walls-at-one-vertex-are-read-by-no-presentation`). Before
PR 8747 (main `40a4c3e886`, same slice) the cylinder count was 58 (44
`f64`, 14 `Interval`), the pencil's 14 and the cylinder cuts of
`a_splits_section…` among them, all with the wall `Structural`; the cone
count was 164 then too.

**Suite bodies** (the tests' own door asks, not the census door):

| exit | cone | cylinder |
|---|---|---|
| wall unread at the two-arc vertex (this row) | **16**: `a_split_cone_refuses_on_a_pair_holding_its_wall` 7 (the cap cut; its eighth ask refuses alike, its trace not told apart from a census line by the classifier), `a_cone_cut_out_through_its_base_is_embedded_by_its_line_corner_at_the_rim` 7 (`BASE_CUT_WRAPPED`), `a_cones_split_states…` 1, `a_splits_section…` 1 | **0** |
| cap unread at its four walls, wall read | 0 | 8 + 2 (`a_wall_and_a_cap_sharing_two_arcs_of_one_ellipse_hold`, `Interval`) |

Plus the named bodies in the table above (`tmp_row3_cap_cuts`: 8 cone
`CAP_CUT` asks and 4 `Interval` asks of the half-turn cut refuse; no
cylinder ask does).

**What a fix would have to read on the cone wall's side** (facts, from
the trace and the code; not a design):

- The two arcs at the vertex are each one edge with a stored
  `geom_brep::Pcurve::FocalSection` row on the cone face. `Form::of`
  gives a focal row no form, so `reads_curve` is false and neither the
  conic arm (`curved(e) && reads_curve(e) && continues`) nor the
  both-shared run arm of `reading_in` can fire, whatever `one_conic`
  says. The focal form (`Form::Focal`, on `embed/cone-form`, the P3
  `a-cones-section-arc-is-presented-as-a-curve-by-no-reading`) is the
  only reading of the arc as a curve built anywhere.
- The vertex is where the wall's wrap edge (`3v3`, a seam: one edge,
  two uses) ends on the section, so in the wall's chart the two arcs
  leave the vertex on the two copies of the seam a turn apart: three
  edge uses at one vertex of the face. A run through it is a run across
  the period, the case `cylinder_run` admits on a cylinder (the other
  arc lifted by the turn that puts its end on the vertex;
  `curve_onward` already does that lift). `runs_through` is false on a
  cone's chart (periodic `u`), and `cylinder_run` is scoped to
  `Surface::Cylinder`.
- The two arcs are one ellipse, but `one_conic` confirms it only at
  `f64` and only where the split states them a half turn apart; at a
  rounded quarter turn (`CAP_CUT`, the parked
  `two-arcs-of-one-ellipse-stated-a-quarter-turn-apart-are-not-one-conic`)
  and at `Interval` (bracket frames) it is false. So a wall reading that
  rests on `one_conic` would move only the `f64` half-turn cut, which
  already holds by the cap. A run reading that does not need one conic
  (as `cylinder_run` does not) is what reaches the other cells above.
- The verdict rests on the pair's typing, not on either side alone:
  `unsigned_against` holds the cap stuck only while the wall is
  unpresented there. A wall presented at the vertex (any reading) takes
  the pair off the both-stuck return and into the walk; whether the
  walk then parts it (the cone's carrier signing the cap, or the cap's
  plane signing the wall's run) is not measured. On the cylinder, the
  same change (8747) turned all eight `Interval` refusals `Embedded`.
- The wall face also carries the line corners at the arcs' ends on the
  top rim (`1v3`, `6v3`); they read in cells smaller than the face (they
  are unread only in the whole-face cell), so they are not part of the
  fix.

**PR 8195** (`embedcorner/two-shared-arcs`, open), by reading: it adds
two guards (`both_arcs`: the join at the far common end, and `one_way`)
to `reading_in`'s conic arm where the corner is `OnShared::Both`. On the
cone wall that arm is never reached (`reads_curve` is false), so no cone
verdict above changes. On the cap of the `f64` half-turn cut the arcs
meet at one vertex only (their far ends are on the top rim at two
vertices), so the far-end join does not apply, and `one_way` holds on a
valid loop: that `Embedded` should stand. Likely, not run.

## Disposition (2026-12-09, EMBEDCONE orchestrator)

Narrowed to the cone and retitled: the cylinder's side is answered on main
(PR 8747, `cylinder_run`). The fix reads the cone wall's two focal arcs as one
run through the vertex across the seam, without resting on `one_conic`.
`a-cones-section-arc-is-presented-as-a-curve-by-no-reading` (the focal form on
`embed/cone-form`) is the half of that reading which presents a focal arc as a
curve at all; it rides with this row at P1 and they land as one unit, this row's
`CAP_CUT` bodies its verdict-bearing body.

## In review (2026-12-09, `embedcone/cone-two-arc-run`, PR 8806)

The cone wall now reads its two focal section arcs as one run through the
vertex across its seam. Two changes in `crates/topo/src/injective.rs`:
`Form::of` gives a focal row on a cone the enclosure-only form
(`Form::Row`; the row's checks are `ChartCurve::of`'s), so `reads_curve`
is true there; and the cylinder's run of two shared conic arcs
(`cylinder_run`, renamed `ruled_run`) admits a cone, on the same argument:
a circle or ellipse on a cylinder or a cone is a plane section that
meets each ruling once, so its `u` is monotone and a turn over its period.
The reading does not rest on `one_conic`.

What moved (census door, `probe.yml` on
`embedcone/cone-two-arc-run-measure`, main `b050e07283` before and after):
all 164 census refusals at the vertex read `Embedded` after
(`a_splits_section…` 80, `reach_cone_split` 46, the split cone row 12,
`a_cone_below_a_steep_cut…` 8, `a_cones_split_states…` 6, the base cut
12); no census ask refuses and none reads `Crosses` in the six tests. The
named bodies: `CAP_CUT` and the half-turn cut read `Embedded` at `f64`
and `Interval`, as built, turned, a hundred out, off the dyadic grid and
mirrored (`a_split_cone_holds_through_its_wall_and_out_through_its_cap`,
renamed from `a_split_cone_refuses_on_a_pair_holding_its_wall`), and so
does `BASE_CUT_WRAPPED` in every pose. A flap from the vertex out through
the wall reads `Violated` on its pair at both scalars
(`a_flap_through_a_cap_cut_cones_wall_at_its_two_arc_vertex_never_holds`).
With either change reverted the cap cuts refuse `Departure` again (all
ten `CAP_CUT` legs and the half-turn cut's five `Interval` legs).

## Review fix pass (2026-12-09, PR 8806)

Review findings taken on the same branch: the seam fixtures are shared
by surface (`presentation_rows`' `seam_boundary`); the cone's twin of
the conic-guard row; the arc's presented side and rectangle pinned;
the suite's cone rows re-pinned to what they read at 1e-12, every leg
gathered; the census re-measured over its 227 cone and cylinder
tests, before and after (164 refusals to `Embedded`, none the other
way). Details in the PR body.

## Closed (2026-12-10, EMBEDCONE orchestrator)

Landed by PR 8806 (`embedcone/cone-two-arc-run`): a cone's focal section row is
read as a curve (`Form::Row`, its set named once by `ChartCurve::enclosed_on`),
and `ruled_run` reads the wall's two focal arcs as one run through the vertex its
wrap edge ends on. The `CAP_CUT` bodies hold in five poses at both scalars; the
227-test census slice moved 164 asks `Departure` → `Embedded` and none the other
way. Dual review (two reports, both APPROVE-WITH-FIXES, no false certificate),
every finding taken in the fix pass; gate green on `a369c5a443`.
