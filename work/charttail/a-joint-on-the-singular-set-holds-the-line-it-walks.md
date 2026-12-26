---
id: a-joint-on-the-singular-set-holds-the-line-it-walks
kind: unit
title: a joint on the chart's singular set holds the singular line it walks, stored with its element as a label, and the lift answers its chart point; the mesh's and props' own rules for it go
status: open
opened: 2026-12-07
priority: P1
cost: H
---


## Why

Filed by TESSLANE from its unit 6 (`rectangle-faces-move-to-the-chart-lane`,
PR 8613). The design question was put to Ev in `[ev]` PR 8697 and is
answered (below), so nothing is open on it. Two
designers weighed it and agree on what follows. Everything here was read
by them or by the orchestrator, not run, unless it says measured.

A loop vertex decided to be the chart's singular point (a sphere's pole, a
cone's apex, a spindle sheet's apex, a point of a spline net's collapsed
side) has no one chart point: it fills a line of the chart. `decide_joint`
decides which line the chain runs along there (`singular_at`; `apex_side`
for which copy of a horn's cusp row; `side_walked` for one collapsed side
or two round a net's corner), uses it to pick its azimuth rule, and stores
only the element (`topo::joint::JointElement(Deck)`). So `Lift` cannot
say it, `Lift::joint_point` answers each image's own value where two
columns meet at such a vertex, and every reader that needs the line
rebuilds it:

- the mesh: `trimmed::on_their_rows` (unit 6; the base's
  `walk::loop_polygon` before it), with `singular_vertices` reading the
  incidence a second time at the run's band,
  `chart_table::AnalyticRow::is_singular` and `CollapsedSides::holds`.
  Measured: `work/tesslane/a-singular-vertexs-chart-point-is-moved-by-the-mesh.md`.
- props: `props::quad_lane::trim_rectangle` infers a walk along a
  collapsed side from two consecutive columns at different values, and
  `joint_defect` measures each end against its own corner of that side.
- the singular lines' values are spelled in `topo::chart::Chart::poles`
  (`f64` only), `trimmed::CollapsedSide.held`, `quad_lane`'s `collapsed`
  list and `side_walked`.

## The final state the designers recommend

1. **One home for the singular lines**, beside
   `geom_brep::chart_singularity::singular_points`: each `Singularity`
   with the chart line it is (axis and value), at every scalar; a net's
   collapsed sides with it. The spellings above read it.
2. **The joint decision keeps which line it walks, as a label** stored
   with the joint's element: none; one `Singularity` (`North`, `South`,
   `Apex`, `SheetApexUp`, `SheetApexDown`); one collapsed side; or two
   sides round a net's corner. A label and not a value: the element stays
   the integer half of the row, the horn's copy is in the label, and the
   row's deck moves the line by whole periods, so no nearest-copy rule is
   left. `Lift::read` has it with no band, `Lift::decided` from the same
   call, and tier 3 re-decides it with the element. The element is not
   persisted, so no format changes. How a label composes at a kill
   (`JointElement::then`) is stated; neither designer traced
   `euler_kill`.
3. **The lift answers.** `joint_point`, `exit_point`, `corner`,
   `stored_corners` and `window` read the walked line as a held line: the
   meet where the image holds the crossing axis, and otherwise the
   image's value with the line's coordinate set to the line's value. The
   joint is a side of the loop along the line, from the arriving image's
   corner to the entering image's. No image and no 3-D vertex moves; each
   image's own value there stays readable beside the corner.
4. **The readers' own rules go**: `on_their_rows`, `singular_vertices`,
   `AnalyticRow::is_singular`, `CollapsedSides::holds`, and
   `quad_lane`'s inferred collapsed-side walk. The mesh's collapsed-side
   walk follows what the lift names, the two-sides corner included, which
   closes `work/tesslane/a-spline-vertex-on-two-collapsed-sides-keeps-its-polygons-copies-unwalked.md`.

A joint at a collapsed side's point that walks no side, and a joint of a
net whose whole `u` domain is under the band (`Singular::Collapsed`), are
ordinary joints and are labelled none: `decide_joint` decides both through
`AzimuthRule::Aperiodic` or `Marks` and return the ordinary element (both
designers, reading `decision.rs`). The label is the walk (`SideWalk::Along`
or `Corner`, or an analytic `On`), not the azimuth rule used: where a
walked side frees a channel the net closes, `decide_joint` takes the
ordinary rule for the element and the joint still walks the side.

## The bound

At these joints the corner replaces an image's end by at most
(the band's zero width + 2ε) over the chart's stretch, in the line's held
coordinate only: the vertex is within the band of the point (the
decision), the carrier's end within ε of the vertex, the image within ε of
the carrier. Chained from `decide_joint`'s doc by both designers, likely,
not derived from the code and not run. The unit derives or measures it.
`a-joint-replaces-an-images-end-with-no-bound-on-how-far-the-end-stood-off-it`
keeps ordinary corners; this covers singular joints only.

## Coupled work: EMBED's joint record

`origin/embed/joint-lift` @ `42a1aecdf49` (unmerged; item
`work/embed/the-lift-states-one-held-line-breaks-its-runs-and-gives-a-joint-whole.md`)
holds `Lift::joints(body, band)`, `JointKind` and `JointWhole`: one record
per joint with its point, both images' own values and its kind, which the
embedding certificate's half reads. It decides incidence again at the
reader's band through `singular_at`, and its point at a `Singular` joint is
the entering image's own value. Both designers, shown it: the stored label
is the one statement and that record is built from it. `JointKind::Singular`
carries the label, `joints` loses its band, its `singular_at` loop and its
`Indeterminate`, its point at a singular joint becomes the corner on the
line, and `arriving`, `entering` and the run breaks stay. One accessor, not
two side by side: this unit lands beneath that branch's record, or that
branch is brought onto it. Found by one designer on the branch: it reads
`Singular::Sides(_)` where no side is walked, and `Singular::Collapsed`,
as `Singular`, where `decide_joint` decided both as ordinary.

## Follow-ons, not this unit

`singular_ends` / `on_a_pole` folding into the joint; the spline lane's
own copies at a collapsed side; `boolean::spline_known::corners`, which
matches `joint_point` / `exit_point` against the knot domain's ends
exactly and may miss a corner whose image end is not bitwise the domain
end (one designer, unsure, read from a fragment).

Letter H. Tier: dual (the stored joint record and every reader of a
corner change; hard to take back).

## Ev's answer (PR 8697, 2026-12-09)

Both decisions as recommended: "1. sounds good! 2. yeah this is good". So
a joint that walks a singular line of the chart holds that line, and the
label is stored with the joint's element and read by `Lift::read` with no
band, never decided again at a reader's band.

Ev did not want the sentence in DESIGN's table ("the edit to the table row
is kind of weird though--it's pretty verbose for what is supposed to just
be a pointer"). The `[one-way.places]` row "A loop's position in its
face's chart" is now a pointer to `crates/topo/README.md`, "Where in the
code", whose row for the lift already states what DESIGN's repeated. **This
unit writes the decided sentence there, in the present tense, with the
code that makes it true**: a joint that walks a singular line of the chart
(two, round a net's corner) holds it, recorded with its element, and is a
side of the loop along it; each image's corner there is on that line, at
the image's own coordinate along it.

## Read 2026-12-26 (nothing run)

Not built yet, and the readers that this unit removes are all still there: `on_their_rows`, `singular_vertices` and `CollapsedSides` in `crates/mesh/src/trimmed.rs`, `AnalyticRow::is_singular` in `chart_table.rs`, `trim_rectangle` and `joint_defect` in `crates/topo/src/props/quad_lane.rs`. `topo::joint::JointElement` is still `(pub Deck)`.
The label's type exists already as a private one: `enum SideWalk` in `crates/topo/src/pcurves/decision.rs`, so the unit widens what `decide_joint` stores.
EMBED's record is not in the crates under the names given above: no `JointWhole` in the `src` of `topo`, `mesh`, `geom-brep` or `sweep`, and no `Lift::joints`. The only near name, `LoopJointKind` in `loop_joints.rs`, has `Tangent` and `Corner` among its kinds and describes another thing. `Lift::joint_point` (`pcurves/lift.rs`) is there.
`singular_ends` is two functions, one in `pcurves/decision.rs` and one in `injective.rs`, so the follow-on that names it has two sites.
