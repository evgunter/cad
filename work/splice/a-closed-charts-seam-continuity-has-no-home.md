---
id: a-closed-charts-seam-continuity-has-no-home
kind: issue
title: No statement of a closed chart's seam continuity exists beside crease_runs, so a tangent-continuous seam reads as a crease
status: open
opened: 2026-10-26
priority: P1
cost: E
refs: [the-side-of-a-spline-face-is-read-by-no-dihedral]
---



Filed by the SPLICE lane that built `geom_brep::dihedral_side` (PR
5764), on its re-review.

`KnotStructure::crease_runs` (`crates/geom-core/src/spline/knots.rs`,
~575) is the one statement of where a spline has no derivative inside
its domain. Nothing states whether a CLOSED chart (its two domain ends
meeting) is tangent continuous across the seam. So `dihedral_side`'s
`on_a_crease` (`crates/geom-brep/src/dihedral_side.rs`) escalates a foot
on any closed seam as `SideEscalation::Crease`, C¹ or not. That is
fail-safe, but it is an over-escalation, pinned as such by
`a_c1_seam_escalates_for_want_of_a_seam_continuity_reading`. The fixture
is a degree-2 chart closed in `v` whose end tangent runs along its start
tangent.

A revolved NURBS's seam edge is the realistic case: every point of a
rim on it would escalate. The fix is a seam-continuity reading beside
`crease_runs` (the end tangents' alignment, decided, per direction). The
door then reads a C¹ seam's one normal, and that row's assertion turns
into a side.

## The seam reading inherits it (SPLICE, 2026-10-27)

`geom_brep::classify_seam` reads a spline face's normal through the same
`chart_normal_at`, so a seam read on a closed chart's closure line (a wrap
edge's own reading, where both domain ends meet) escalates
`SeamEscalation::Crease`, which `topo`'s describer words as
`EdgeUndescribed { failure: Crease }`, C¹ closure or not. A rim arc's own
witness does not land there: its image (`Pcurve::IsoArc`) lies within one
period of the chart, so the middle of its interval is on the closure line
only where the edge is the closure row itself.

Moved from SPLICE to SPLICESEAM on 2026-10-28, by `git mv` in SPLICE's split along its seams (Track size; Ev, in chat, 2026-10-28).

Moved from SPLICESEAM to SPLICE on 2026-11-02, by `git mv`, when SPLICESEAM merged back into SPLICE: the track budget now counts only the P0, P1 and unbanded rows a sitting dispatches (Ev, in chat, 2026-11-02), so the four tracks of SPLICE's 2026-10-28 split came in under one budget.

## A rim arc's witness does land there (SECTARMS, 2026-12-24)

Found by the reviewer of PR 10397, and driven again on its head at ε 1e-9.
A straight spline wall closed in `u`, radius 1, cut into two faces by
generators at `u` = 0.05 and 0.95, less the half space above `y = 0.59`,
refuses `EdgeUndescribed { failure: Crease }`; the half space above
`y = -0.59` builds. The rim arc of the face that lies across the seam is
kept whole by the first cut and runs from 0.95 to 1.05, so its middle is on
the seam to the last bit, and that is where its witness reads the normal.
Generators at 0.05 and 0.93, or at 0.06 and 0.95, build at `y = 0.59` with
the volume in its bracket, and so does a cut at `y = 0.2`, which shortens the arc.

So the end of the section above holds for an image inside one period and not
for one carried past a seam. Raised from P3: any face split evenly about its
wall's seam meets it, and the seam is tangent continuous.
No verb makes a wall that closes on itself today (a loft writes four quarter
walls; what is left is `FaceSurface::New` and a STEP file), so this is P1
and not P0.

## The edge's class is read on both sides of the line (SECTARMS, 2026-12-25)

`geom_brep::classify_seam` no longer refuses an edge whose middle is on a line
its wall's normal may break across. It reads the wall just before the point
along the edge and just after it, and answers the class where both give one
(`crates/geom-brep/src/dihedral.rs`, "A seam with a spline face"). So it needs
no statement of the seam's continuity, and the rim above builds
(`sweep` `a_rim_whose_middle_is_on_the_seam_is_kept_whole`).

What is left:

- `dihedral_side`'s foot door still escalates a foot on any closed seam, C¹ or
  not: `a_c1_seam_escalates_for_want_of_a_seam_continuity_reading` stands as it
  was. It has a point and no edge to walk along, so it does need the reading.
- An edge that ENDS on the line, read at its end, has one side of it and is
  still refused `Crease` (`topo::pcurves::mint::seam_face_at` hands no walk).
- An edge along the line whose wall is bounded there reads its loop's side. No
  body holds that yet: a wall bounded at a creased seam is refused at rest
  first (`CreasedSurface`).
