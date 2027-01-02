---
id: a-meeting-on-an-open-spline-charts-edge-is-not-isolated
kind: issue
title: The spline-face arm isolates no meeting on an open chart's domain edge, so a span crossing there refuses
status: open
opened: 2026-10-27
priority: P3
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

**No body is known to reach it.** A face's edge that lies on the chart's edge is
split where it crosses the other body's edges, before a span is read against the
face (`boolean/reduce.rs`, `spline_interior`: "the boundary pass read the edge's
interior clear of the boundary"), so by then a crossing there is an end. Where
the face is trimmed inside the chart, the chart's edge is off the face and the
walk leaves it out. The two lofts that this row once named refuse for another
cause: `a-sliver-at-the-floor-beside-an-end-on-a-walls-side-reaches-no-end`.

## The likely fix

Isolate the meeting on the chart continued past its domain (its end Bézier
cells' polynomials, as `NurbsBoxes::jet_carried` reads them), or accept a
floor box decided within the band of the boundary edge the boundary pass read
there.

Moved from SPLICE to SPLICEFACE on 2026-10-28, by `git mv` in SPLICE's split along its seams (Track size; Ev, in chat, 2026-10-28).

Moved from SPLICEFACE to SPLICE on 2026-11-02, by `git mv`, when SPLICEFACE merged back into SPLICE: the track budget now counts only the P0, P1 and unbanded rows a sitting dispatches (Ev, in chat, 2026-11-02), so the four tracks of SPLICE's 2026-10-28 split came in under one budget.
