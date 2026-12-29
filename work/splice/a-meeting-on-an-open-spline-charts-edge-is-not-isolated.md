---
id: a-meeting-on-an-open-spline-charts-edge-is-not-isolated
kind: issue
title: The spline-face arm isolates no meeting on an open chart's domain edge, so a span crossing there refuses
status: open
opened: 2026-10-27
priority: P1
cost: M
refs: [an-analytic-edge-against-a-nurbs-face-has-no-crossing-lane, a-spline-faces-trim-reads-nothing-at-a-closed-seam-or-a-pole]
---

Filed by the SPLICE lane that built the analytic span × spline face
arm (`geom_brep::curve_face::spline_face`).

## What

The arm walks boxes of `(t, u, v)` inside the chart's knot domain, so
a meeting exactly on the domain's edge lies on a box's face and the
Krawczyk test (the image strictly inside the box) cannot isolate it. A
box at the floor that no meeting holds refuses
(`SplineCrossingUnsettled { why: Tangency }`), wherever it lies, ends of
the span included. PR 5826's first head dropped such a box where it lay
on the chart's edge within reach of an end; its review showed that
silently lost a tangency beside an open chart's edge, and a transverse
crossing on a closed chart's seam
(`review_r2_a_crossing_on_a_closed_charts_seam_near_an_end_is_not_dropped`).
The skip is gone, so both cases now refuse, and nothing is dropped.

What remains is the refusal on **an open chart's edge**: a span that meets
the edge inside itself, not at an end, refuses for want of a box that isolates
the meeting. An end on the edge is the end's box's to read (`holds_an_end`),
and a crossing on **a closed chart's seam** is read across it, in the chart's
cover (`Cover`, `closed_wall_rows.rs`).

**Two crossing lofts reach it.** Two lofts through triangles, near each other
at the corners, cross a corner edge of one inside itself on the side of the
other's wall, at `z = 0.8`, and the union refuses
`SplineCrossingUnsettled`. Lofts that cross at a corner edge are an everyday
shape, so the row is P1.

## The likely fix

Isolate the meeting on the chart continued past its domain (its end Bézier
cells' polynomials, as `NurbsBoxes::jet_carried` reads them), or accept a
floor box decided within the band of the boundary edge the boundary pass read
there.

Moved from SPLICE to SPLICEFACE on 2026-10-28, by `git mv` in SPLICE's split along its seams (Track size; Ev, in chat, 2026-10-28).

Moved from SPLICEFACE to SPLICE on 2026-11-02, by `git mv`, when SPLICEFACE merged back into SPLICE: the track budget now counts only the P0, P1 and unbanded rows a sitting dispatches (Ev, in chat, 2026-11-02), so the four tracks of SPLICE's 2026-10-28 split came in under one budget.
