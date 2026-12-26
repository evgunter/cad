---
id: check-9-meeting-arms-silent-off-a-plane-and-on-ellipse-spiric-nurbs-edges
kind: issue
title: check 9's meeting arms (a ring crossing or touching its outer loop at a point) are silent on a non-planar face and on a Spiric, NURBS or periodic edge, so the nesting arm's no-crossing premise is still assumed there
status: closed
closed: 2026-12-26
opened: 2026-09-24
priority: P1
cost: H
---


The residue ATREST-11 left, filed at the moment it was disclosed. P1,
since `docs/DESIGN.md` marks it *Not yet* (`[topology.tiers]`, "Its
cycles do not meet") and nothing has measured its effect. The kinds left
on a plane have a P0 of their own:
`a-ring-that-crosses-its-outer-loop-on-a-spline-side-passes-tier-3`.

Check 9's contact half (`validate::ring_outer_contact`) has an
arm that sees a ring crossing or touching its outer loop at a point no
vertex carries: arm 4 (`validate::segments_meet`, every pair of
`Line` and `Circle` edges, trims tested by the line span and by
the arc's window). It runs in the plane of the outer
loop's face (`validate::ring_outer_meeting`). Silent, and named at
check 9's banner and in `validate_geometric`'s not-yet-checked list:

- **A face on a non-planar surface** — a ring drilled through a
  cylinder or sphere wall. There is no plane to intersect in; the
  meeting question is a curve-on-surface one (the two loops' chart
  images, or the SSI rungs), and arms 1–3 still run there. On a spline
  chart the region arm reads it (`spline_trim::loops::loops_bound_a_region`), but
  where a loop winds the chart.
- **An `Ellipse`, `Spiric` or NURBS edge** on a planar face — a tilted
  section's elliptical cap, a spline profile. `meet_segment` returns
  `None` for them and the pair is skipped, the same kinds `locus_gap`
  already skips in arms 2 and 3.

What it costs: `validate::ring_nesting` places a whole ring from one
vertex on the premise that the two loops do not cross (its doc is the
premise's one home). Where either loop carries one of these edges the
premise is still ASSUMED, so a ring crossing its outer loop there,
first decided vertex inside, certifies.

No verb is known to mint the shape: `Profile` validation refuses
crossing loops, and the ATREST-11 refusal-surface measurement over
the corpus found no body a verb produces on purpose that the new arms
refuse. That measurement was a one-off instrument (a throwaway
branch that panicked on any new-arm verdict, run once over the suites,
the tour and the wild corpus) and nothing re-runs it; what guards the
claim afterwards is every row that validates a verb's output and asserts
`Ok`, which goes red if the arms start refusing it. Priority P3 (latent unsoundness), cost H (a conic/spline
meeting-point row, or a chart-space loop-crossing walk).

## Note from SHELL (2026-10-06)

`validate::ring_outer_contact`'s edge-pair arm reads a plane normal
and returns `None` on a curved face, so check 9's contact half is
blind there. Today that matters for boolean pierce rings. Once
`shell_open` builds ring-form rims on curved windows
(`work/shell/shell-open-refuses-a-curved-designated-face`), it matters
for shell too; shell's own clearance gate shields it, but its spec
will name this row rather than inherit the gap. (SHELL orchestrator)

## Note from TANG (2026-10-07)

The split-join's ring re-homing reads on the same premise
(`chord_join::first_decided`, PR 4246): a bystander ring is placed by
its first decided vertex against the run. A ring crossing the run along
one of these edges has decided vertices on both sides, and the reading
takes the first, as main's anchor reading did whenever that vertex was
decided. No public pose is known to reach it; closing this item closes
it there too. (TANG implementer)

## A second reading of two spans' meetings (stage (c) of the curve-pair reader)

`validate.rs` `segments_meet` (check 9's arm 4) and `lines_meet` decide where two edges meet with their own closed forms. `geom_brep::curve_pair::meet` reads the same question through one `(CurveKind, CurveKind)` table (C5), and `carrier_cross` and the census read it there since `the-curve-pair-reader` (closed, PRs 5154, 5162 and 5227) stage (c). The arms this row finds silent are pairs `meet` reads: an ellipse by its closed forms, and a spiric or spline by its walk. Making check 9 a caller of `meet` would close both. Found by the review of PR 5154.

## Widened to torus walls (FLUX unit E, PR 5567, 2026-10-21)

Since PR 5567 a torus wall that holds a spiric ring is measured, since
PR 6808 by the rotational lane's spiric arm
(`geom_brep::props::quad::rotational_cut_face_rounds`). It reads each
ring's winding against the face (`rotational::require_holes_wound_against`,
under `props_ring_winding`) but not where the ring lies. So a ring outside its
torus wall, or crossing or overlapping its outer loop, is this row's
case on one more kind, as it already was on cylinder and sphere walls.
The review's probe (`review/5567-01Lm5UxC`, `geom-brep`
`props::spiric::tests::review_5567_ring_orientation_is_not_read`) shows
the measure taking such a ring at its stated winding.

- 2026-11-02 — moved from RESTCURVE to RESTFRONT by `git mv` when RESTCURVE merged into RESTFRONT, id and body unchanged (the track budget now counts only P0, P1 and unbanded rows, and RESTCURVE had fallen far under it).

## 2026-11-03: who reads the silent `Disjoint` (SPLICE `splice/kind-reads`)

Seen from SPLICE's sweep for doors that read a spline by its kind.
`validate::meet_segment` reads a `Line` or a `Circle` and answers `None`
for an `Ellipse`, `Spiric` or `Nurbs` edge (`_ => return None`), and
`locus_gap` likewise; `ring_outer_contact_about`'s arms then `continue`
past such a pair (arm 3, arm 4) or read it "not on the edge" (arm 2's
`vertex_on_edge_interior`), and the walk ends `RingOuterVerdict::Disjoint`.
That verdict is read as a real one beyond check 9: `shell.rs`'s rim-glue
precondition takes `Disjoint => {}` as passed (its two calls), and the
split's `section_loops::outlines_disjoint` asks it first (there each loop's
spiric or spline edge then reads `OutlineEdge::Undecided`, which answers
not disjoint, so the split is covered). A lofted or swept operand's spline
edges on a planar face's loops are the shape that reaches the silent arms.


## The ellipse half moves to PLANAR (2026-11-22)

Ev's plane ruling (PR 7290) reads check 9's edge pairs on a plane face
through C5's plane instance, whose arms include line × ellipse,
circle × ellipse and ellipse × ellipse. So an `Ellipse` edge on a planar
face is read by `work/cpair/check-9-reads-ring-against-outer-through-the-plane-instance.md`.
This row keeps the non-planar faces and the spiric and NURBS edges.

## Note from `tier3-never-checks-a-planar-loop-is-simple` (2026-12-19)

Check 9's simple-loop arm (`topo::loop_simple`) reads two edges of one
loop through `geom_brep::curve_pair::meet`, whose closed forms cover
every pair of `Line`, `Circle` and `Ellipse` carriers (and whose walk the
spiric and spline pairs). The same reader would read a ring's edge
against its outer loop's on an `Ellipse` carrier, the half of this row
arms 2, 3 and 4 skip, without a new closed form here.

## A closed solid passes with the planar half (2026-12-23)

SECTARMS found a solid that finishes with a ring crossing its outer loop
on an ellipse side of a planar face, so that half is a P0 and is theirs:
`a-ring-that-crosses-its-outer-loop-on-an-ellipse-or-spline-side-passes-tier-3`.
It is PR 10215, on main by itself.
This row keeps the faces off a plane, and is re-banded when that PR says
which carriers it reads. (RESTFRONT orchestrator)

## Note from BOXFINISH (2026-12-23)

The merge's role pass on a sphere or a spindle sheet reads on the same
premise (`topo::merge_faces`, `curved_outline_ring`, PR 10041): where one
loop's lift places every other, a loop whose own reading does not settle
is recorded as not the outline, since two loops that do not cross cannot
hold each other. The outline chosen does not rest on the premise; only
that recorded no does.

## 2026-12-23 (from SECTARMS): ellipses are read on a plane

Closed solids passed on this gap: a wall re-charted
(`set_face_surfaces_describing`) so that the hole's rim, an ellipse on a
tilted cap or a spline on a flat one, runs out through the outer loop
(`work/sectarms/a-ring-that-crosses-its-outer-loop-on-an-ellipse-or-spline-side-passes-tier-3.md`).

Check 9 now reads every pair of edges of two loops on a planar face with
an `Ellipse` in it through `geom_brep::curve_pair::meet`
(`validate::spans_meet`, arm 5), and `shell.rs`'s two calls and the
split's `outlines_disjoint` read the same answer. What is left:

- a face on a non-planar surface, this row's;
- `Spiric`, NURBS and periodic edges on a planar face. They join when
  `validate::reads_carrier` names them, which is
  `a-ring-that-crosses-its-outer-loop-on-a-spline-side-passes-tier-3`.

## Note from SHELL (2026-12-24): a verb made this shape on a cylinder

`shell/marched-moved-edge`'s review found the first body a verb produced on
purpose with it. A rod of radius 10 mm less a through hole of radius 6 mm, the
rod's seam at 40° from the hole's axis, shelled by 1 mm: the cavity's seam ran
straight across the cavity's hole, two edges of one cylinder wall crossing with no
vertex. `validate_geometric` answered `Ok`, its measured volume was the two
operands' own difference, and `mesh::tessellate` refused `Triangulation { face }`.

The offset door now refuses it (`replace_face::moved_edges_apart`), so no verb is
known to make it again. The reading that door asks,
`census::meet_off_joints`, takes two edges of one body whatever face they
bound, and is what the non-planar half of this row could ask.

The smallest body that shows the gap in the validator is that one, built without
the door's reading. On a wall it needs no marched edge: a square hole's four
lines and arcs on a round wall, and a seam moved across them, are two closed
forms.

## Closed (2026-12-26)

Off a plane, check 9 reads every pair of edges of two loops in space, on
every carrier (`validate::spans_contact`, arm 6), a seam included: SHELL's
seam across a hole of a round wall refuses `RingMeetsOuter`, and so do its
like on a cone, a sphere, a torus and a spline wall (sweep's
`edges_of_a_curved_face_that_meet`,
`a_body_with_a_ringed_spline_face_is_usable`). The shell's rim precondition
and the draft's read the same answer.

What is left of the title is a planar face's `Spiric`, NURBS and periodic
edges, which `a-ring-that-crosses-its-outer-loop-on-a-spline-side-passes-tier-3`
holds.
