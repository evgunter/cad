---
id: a-closed-spline-charts-image-across-its-seam-is-read-on-the-extension
kind: issue
title: On a spline chart closed in a channel, an image stated past the seam is certified against the boundary cell's polynomial extension, not the chart a period back, so the knot-rectangle hold skips that channel
status: closed
opened: 2026-11-25
priority: P1
cost: H
refs: [a-general-image-that-leaves-the-knot-rectangle-between-two-nodes-certifies-its-row-off-the-wall, a-lifted-copy-on-a-closed-spline-chart-has-no-placement-term]
branch: pcert/closed-seam-image
pr: 10026
closed: 2026-12-23
---


Filed by PCERT (the orchestrator), from PR 7738's hosted run.

## What

PR 7738 holds a fitted or general image to its spline chart's knot
rectangle (`ssi::certify::chart_domain_limb`). The tensor composite reads
an image past the rectangle on the boundary cell's polynomial extension
(`geom_core::spline::compose::tensor`, "Domain posture"), which is no
point of the chart. In a channel the net closes in
(`geom_brep::spline_net_closes`), the mint states a side that crosses the
seam in a window past the domain: the image runs a period over, to be
read as the chart a period back.

The hold measured this on `topo`'s
`spline_region::rows::a_face_across_a_closed_charts_seam_reads_its_region_and_its_hole`
and `…::the_ring_door_moves_a_spline_faces_rings_into_its_outer_loops_region`.
On the square tube, a line's image runs to `u = 1.1` on the knot domain
`[0, 1]`, so the hold refuses it (escape `0.1`). The row is correct
there only by coincidence: the seam sits mid-side, so the last cell's
linear extension is the first cell's side.

So the hold skips a closed channel (asked only of an escape), which
keeps that channel's posture from before 7738:

- On a curved closed chart a seam-crossing image reads an extension
  that leaves the surface. Its hull refuses a carrier that is on the
  surface: an over-refusal.
- It certifies a carrier that follows the extension off the surface,
  between two nodes of the image. This is the P0's soundness hole,
  across a seam.

## What is needed

The composite reads a piece of the image past a closed channel's seam
against the chart a period back: the piece shifted by the knot period,
or the net re-expressed over the next period. The hold then applies to
every channel. `a-lifted-copy-on-a-closed-spline-chart-has-no-placement-term`
is the neighbouring question of a whole-period lift's placement.

Not probed: a curved closed chart (a round tube's net) with a face
across its seam, at rest, to measure the over-refusal; and a carrier
following the extension, to pin the hole.

## Spec (2026-12-23)

**The rule.** C4 (`crates/geom-brep/README.md`): a chart coordinate is a
coordinate in the chart's cover and never wraps, and a spline net decided
closed in a channel has that channel's knot-domain length as its period.
So past the seam the chart is the net a period back, never the boundary
cell's polynomial extension. The certificate reads it so, and
`chart_domain_limb`'s exemption of a closed channel goes.

**Measure first**, as rows, on main's behaviour:

- the over-refusal: a curved closed chart (a round tube's net) with a
  face across its seam, at rest;
- the hole: a carrier that follows the extension off that surface between
  two nodes of its image, and certifies.

**Then build.** How the piece past the seam is read (the image's piece
shifted by the period, or the net re-expressed over the next one) is the
lane's choice. What has to hold:

- the bound stays an enclosure, the image's crossing of the seam
  included: a crossing parameter that is not exact is covered on both
  sides of the seam;
- closure is decided at the band, so the two boundary rows may differ by
  up to the band's zero; that gap is charged, not dropped;
- closure keeps its one home, `geom_brep::spline_net_closes`, asked only
  of an escape;
- both channels, a net closed in both, and more than one period past;
- every reader of the composite that `chart_domain_limb` holds today
  (the fitted door's check 4 and the edge certificate's limb 2), and a
  sweep of the pointwise readers of a stored row past the rectangle
  (tessellation, quadrature, `chart_region`, `clearance`): PR 7738 named
  these as its blind spot. Fix or file each.

**The lifted copy.** C4: a lifted copy is never a row of its own. Once
the chart is read periodically, a row stored whole periods off its placed
image would certify, where today only the extension refuses it. Settle
`a-lifted-copy-on-a-closed-spline-chart-has-no-placement-term` in the
same unit for every lane this change would let one through. If C4 does
not say which copy is the placed one for a row the mint states today,
stop and report the case instead of choosing.

**Coupled work.** SCALAR's PR 9245 (`Pcurve::Fitted`, open) renames the
fitted door (`certify_general` to `admit_fit`) and moves the lift. Say so
in the PR; whichever lands second merges the other.

**Letter H; review tier DUAL**: it widens what a soundness certificate
accepts.

## Closed

PR 10026. A spline chart closed in a channel is read in its cover: past the
seam, the composite (`geom_core::spline::compose::tensor`,
`SurfaceCertData::closed_in`) reads the net a period back, and a span on a
seam is bounded on both sides of it. `chart_domain_limb` no longer exempts a
closed channel. Measured on main before: a carrier on the wall across its
seam refused at check 3, and one 9.8e-2 m off it, along the extension,
certified at 4.0e-15 m. Both are rows, in
`geom-brep/src/pcurve_cache/closed_seam_rows.rs`.

**A body with such a face still does not finish**: its volume is refused by
name (`quad`'s `a-spline-face-across-its-charts-seam-has-no-volume`), and the
mesher's reading of it is filed on TESSLANE
(`the-meshers-spline-lane-reads-a-face-past-its-charts-seam-on-the-extension`).
