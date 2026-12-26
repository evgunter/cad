---
id: no-gate-row-tells-a-curved-runs-meeting-from-its-ends
kind: issue
title: No gate row reaches a curved run whose meeting and ends read different wedges, so the gate's reading at each point cannot go red
status: open
opened: 2026-12-04
priority: P3
cost: M
---


Found by `embedcorner/confirm-reads-sides` (PR 8222), in its mutant
table.

## What

The gate's edge–edge confirm (`census::confirm_edge_edge`, from
`census::confirm_only`) reads a curved overlap's two wedges through
`census::curved_overlap_sides` at three points (`census::side_points`):
the meeting the one-curve reading found, and each end of the run
(`census::curved::run_ends`). No row that reaches the gate can tell those
points apart:

- dropping the meeting (M6), the ends (M7), or either single end (M8,
  M9) reds no gate row; only pass 5′'s census row
  `census::curved_edge_edge::a_curved_runs_sides_are_read_at_its_ends`,
  which pins the point list, reds under M7–M9;
- dropping all three (M6+M7) reds the gate row
  `a_cylinder_and_an_annulus_pinched_along_one_circle`.

**Why.** Every curved run the suites reach today lies on a circle whose
faces are surfaces of revolution about it (cylinder, plane, annulus),
so the two wedges are one pair of sectors all along the run, and any one
of the three points decides the pair. No door is known to build a face
that turns about a circle (a torus meridian and a sphere's small circle
keep a constant sheet angle too; a Villarceau circle or a spline face
would turn).

**The band route, tried.** The cylinder and the annulus as sectors (the
cylinder over 90°, the annulus over 60°), one end of the annulus's arc
`0.3 ε` off the cylinder's (at the start and at the end, either side),
and the full cylinder against a sector starting `0.3 ε` off its seam:
every variant, recorded, finished `Tier3Prime`. Each in-band end read
as on the other span, so no point read unread where another decided.

## Owed

A row whose curved run reads different wedges at its meeting and at an
end, so that each of M6–M9 reds it at the gate. Candidates:

- **An ellipse run** (PR 8222's review, NOTE 3, not built): two
  cylinders of one radius `b`, their axes tilted `±θ`, share one plane
  section, an ellipse. Their sheets are tangent at its minor vertices
  and swap between them, so `A` (below the plane, inside cylinder 1) and
  `B` (below the plane, outside cylinder 2) read overlapping about one
  major vertex and disjoint about the other. A run whose ends and
  meeting lie in the disjoint half passes the three-point read while
  overlapping between them; whether a door reaches it is not known.
- a face that turns about a circle along the run (a torus through one
  of its Villarceau circles, or a spline face);
- a run one of whose points reads unread where another decides.

- 2026-12-24 — P3, from P3, no cost: the band stands. The row needs a body whose run turns, and the obvious ones were tried.

- 2026-12-24 — a spline face beside the run is out of this row's reach since
  PR 10752. There the three points no longer answer alone: a pair they read
  disjoint is proved disjoint all along the run
  (`census::run_sheets::keep_apart`), or refused, so an end that reads
  otherwise than the meeting cannot pass. The row that shows it,
  `census::curved_edge_edge::a_spline_face_that_turns_past_the_other_between_the_points_refuses`,
  hands the reader its run and does not reach the gate. What stays open is
  the analytic faces: the ellipse of two tilted cylinders, and a torus
  through a Villarceau circle, are read at the three points alone.
