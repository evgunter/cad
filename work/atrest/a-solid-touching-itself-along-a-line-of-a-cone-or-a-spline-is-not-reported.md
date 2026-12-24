---
id: a-solid-touching-itself-along-a-line-of-a-cone-or-a-spline-is-not-reported
kind: issue
title: A solid that touches itself along a line of a cone or a spline face passes the census unreported
status: open
opened: 2026-12-24
priority: P2
cost: M
---

Found by the sweep of PR 10460. It stands on main for every cone and spline.

Within one solid the census looks for two faces that touch along a line, and
for a line edge that lies in a curved face, at two doors:

- `census::sweep_same_solid_tangent_lines`, by
  `geom_brep::tangent_locus_kinds`, whose answer for a cone or a spline
  against a plane, a cylinder, a cone or a spline is `LocusKinds::Unread`:
  they may touch along a line, and no arm reads it.
- `census::sweep_edge_in_curved_face`, by `census::line_on_quadric_carrier`,
  whose answer for a spline or a fitted face is `LineOnCarrier::Unread`.
  `work/censusread/census-reads-a-line-edge-in-a-curved-face-only-between-two-planes.md`
  (point 4) holds this half.

Both answers were a `false` or a `None` that read as "nothing here". They are
typed now, and each caller passes them by with a citation of this row, so a
body pinched along a cone's generator, or along a line of a spline, still
finishes.

**Refusing on the kinds alone is too much.** Tried on the fast set: refusing
every cone pair turned ten tests red, all valid bodies (frustums beside their
own planes, and bodies whose faces meet at an apex). Splines were not
measured.

**The cone's fact.** A cone touches a plane, a cylinder or a cone along a line
only if its apex is on the other carrier, since every line of a cone runs
through its apex. So an apex decidedly off the other carrier is a decided "no
touch", which clears the frustums. Where the apex is on it, a plane touches
where its normal stands at the half-angle's complement from the axis, the line
is the generator toward the plane, and whether both faces hold a stretch of it
is `line_runs::line_runs_in_face`.

## Done when

A block with a conical cavity tangent to its side is refused as pinched, the
fast set stays green, and a spline either has a reading or a refusal that the
bodies of the corpus do not meet.
