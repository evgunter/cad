---
id: a-cones-section-arc-is-presented-as-a-curve-by-no-reading
kind: issue
title: A cone's section arc is presented as a curve by no reading: the focal form of present_curved, built and unit-pinned on embed/cone-form, bears no verdict on any body measured and waits for one that does
status: closed
opened: 2026-11-30
priority: P1
cost: M
rides_with: a-pair-sharing-two-arcs-of-one-conic-and-the-vertex-between-them-has-no-corner-reading
pr: 8806
branch: embedcone/cone-two-arc-run
closed: 2026-12-10
---



## Finding

From `embed/cone-image` (2026-11-30). That unit built three things on a
cone's chart for a section ellipse's focal image
(`ChartCurve::Focal`): the line's corner (a ruling, a rim's arc or the
wall's wrap edge shared, the arc leaving it), which landed; and the arc
read as a CURVE by `present_curved`, which did not. The second is
`Form::Focal`: the arc shared with a line leaving it
(`Reading::Curve`), the arc alone in a cell as a graph over a chart
axis, a closed section read through its join by its closed form a turn
of azimuth on (`ChartCurve::wind`, an ε concession of the join's kind),
and `Reading::Conic` on a cone. The code and its unit rows are on the
branch **`embed/cone-form`** (`e0e2e2de4`, before the landing branch
took one-band walls).

**Measured** on the landing branch at `c4b7aaf991` with the unit merged
(a read-only verdict door at every finished body; 22 of the 24
cone/cone census tests, `every_op_on_a_cone_wall…` left out for time,
and one more that builds nothing under the door):
- the form FIRES on every cut cone: 10,822 times with the arc shared
  and a line leaving it, 29,241 on open arcs alone, 858,230 on closed
  sections (48 to 189 per wall-cut frustum; 282,214 and 522,636 on the
  needle and funnel census tests);
- it moves NO verdict: with the form switched off the census reads
  989 `Embedded`, 187 `Uncertified`, 7 `Budget`, 2 `Crosses`, the same
  as with it, and every wall cut, needle and kept-apex cut of the suite
  stays `Embedded` at both scalars. A full revolve's wall is one band,
  so a wall cut's section is one closed ellipse and the cone/cap pair is
  signed by the cone's own carrier read along the cap's conic;
- it saves cells: a mirrored wall cut certifies in 337 splits with it
  and 435 without, turned 313 against 388, as built 162 against 170,
  the needle 97 against 111.

**Why it did not land.** It is a certifying arm with a concession: a
place a wrong `Embedded` can come from. Such an arm lands with a body
whose verdict rests on it and a negative body beside it. It has
neither: no verdict rests on it, a cell count is the only thing a body
row could pin, and the one negative tried (a ball through the wall
beside the section) sits on a body that refuses before the crossing is
reached. Its soundness argument was also read by no review as it
stands.

**Band P3**: nothing reads wrong and nothing refuses for want of it; it
is cost (cells) and a reading other rows will want
(`a-pair-sharing-two-arcs-of-one-conic-and-the-vertex-between-them-has-no-corner-reading`).

## What landing it needs

- A body whose VERDICT rests on it. Candidates: the cap cut, once its
  two-arc vertex has a corner reading (the row above); a cone face
  whose section arc is shared with a face that has no carrier arm.
- A crossing body it must not certify, on a body that does not refuse
  first.
- A full review of the join concession's argument for a focal image
  (the gap is ulps of `τ` in the parameter, times the curve's speed, no
  more than `|v|·sin α·(1 + |β|)/(1 − |β|) + |(va, vb)|` per unit of
  parameter, loose as `β → 1`).
- Its unit rows, on the branch: the closed section through its join,
  the period's winding, the arc's graph with its side and rectangle,
  the arc's reading in a tall rectangle (the far-slant speed at
  `leaving`), and the two-arc corner on a cone.

## Note (2026-12-03, `embedchart/chart-image`, PR 8050)

`ChartCurve::Focal` (and `Focal::of`/`on`/`rate`) are deleted by that
PR: a focal image is now the lifted `geom_brep::Pcurve::FocalSection`
row in `injective::ChartCurve`, its checks in `ChartCurve::of`, its
box and rate `Pcurve::chart_box` and `Pcurve::rate_box`. `Form::of`
still gives it no form. The claim is unchanged.

## 2026-12-07: the both-shared corner on a cone waits on this row (`embedchart/periodic-both-shared`)

The `embedchart/periodic-both-shared` unit traced the cone witnesses of
`a-periodic-charts-two-shared-arcs-one-conic-cannot-confirm-are-read-by-no-run`
on main `84ff9bfa26`, using a census door and a stamp on `reading_in`'s
both-shared arm (`embedchart/periodic-both-shared-measure`, dev profile at
opt-level 1). The cone witnesses are:

- `a_split_cone_refuses_on_a_pair_holding_its_wall`: 6 refusals at `f64`, 6 at `Interval`;
- `reach_cone_split`: 46 refusals at `f64`;
- `a_cone_apex_meets_a_vertex`: 5 refusals at `f64`.

Every refusal is at depth 0, with the cone `Structural` and the plane `Local`.

On all 50 stamps of the cone's corner of two shared section arcs (both
`Ellipse`, focal rows), `reads_curve` is `false` for both arcs. In 27 of
them `one_conic` is true and in 23 it is false; the lean is undecided in
all 50. The gate that unit lifts (a periodic chart's run of two shared
conic arcs, `cylinder_run`) is never reached on a cone: the arm refuses
first, because the arcs are read as no curve. A probe that lifted the
gate for every periodic chart moved no cone verdict. This row's
`Form::Focal` is therefore the first step for the cone corner, and that
corner is the verdict-bearing body this row's landing asks for.

## Re-banded P1 (2026-12-09, EMBEDCONE orchestrator)

The verdict-bearing body this row waited for is measured:
`a-pair-sharing-two-arcs-of-one-conic-and-the-vertex-between-them-has-no-corner-reading`
(164 census refusals on main, every one at a cone wall's two-arc vertex whose
focal arcs `reads_curve` reads as no curve). That row cannot close without this
reading, so it carries this row's band (`work/README.md`, a blocker inherits
the band of what waits on it) and rides with it.

## In review (2026-12-09, `embedcone/cone-two-arc-run`, PR 8806)

The focal form lands as `Form::Row` on a cone: a focal image read by its
enclosures alone, with no separator's value read along it, as cone-form's
`Form::Focal` was. Main's chart curves carry the rest. `ChartCurve::of`
certifies `β` strictly inside `(−1, 1)` and the sense exactly `±1`, and
`chart_box` and `rate_box` enclose the row. The row's closed form is read
past its span, so no join concession is taken. A closed section is not
continued through its join, since `ChartCurve::deck` reads no lap on a
row extended past its span, so it costs cells, never soundness. On a torus
a focal image still has no form. Verdict-bearing body: the cone wall's
two-arc vertex
(`a-pair-sharing-two-arcs-of-one-conic-and-the-vertex-between-them-has-no-corner-reading`),
whose 164 census refusals all read `Embedded` with it. Its unit rows:
`focal_rows`' `a_focal_image_is_presented_as_a_curve_on_a_cone_alone`
(re-pinned), `two_shared_arcs_of_a_cones_section_are_one_run_through_the_seam`
and `a_partner_on_a_cones_two_shared_arcs_is_parted_only_from_the_other_side`.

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
