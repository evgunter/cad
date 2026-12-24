---
id: the-meshers-spline-lane-reads-a-face-past-its-charts-seam-on-the-extension
kind: issue
title: The mesher evaluates and bounds a spline face at lifted chart coordinates past its closed chart's seam, where the net is its boundary cell's extension
status: closed
closed: 2026-12-23
opened: 2026-12-23
priority: P2
cost: M
---

Filed by PCERT's closed-seam unit
(`a-closed-spline-charts-image-across-its-seam-is-read-on-the-extension`).

## What

The trimmed lane walks a face's boundary in its lift, so on a spline chart
closed in a channel a face across the seam has chart coordinates past the
knot domain. The lane reads the net there with `Surface::eval`, which past
the domain answers the boundary cell's polynomial extension and not the wall:
interior vertices (`mesh/src/trimmed.rs`, the `interior.push(surface.eval(..))`
pass), the edge splits of `mesh/src/join.rs` and the foot corrections of
`mesh/src/correction.rs`; and `nurbs_cert`'s cell grid holds no cell there.

Measured with the volume lane's refusal below absent: a barrel of volume
3.8084, meshed at a chordal tolerance of 1e-2, gives 3.8068 cut at `u` 0 and
0.5, and **3.956** cut at 0.2 and 0.7. No error is raised.

**Exposure.** None today: a body with such a face does not finish
(`quad::trim_past_seam` refuses its volume), and the mesher takes finished
bodies. It opens the day
`work/quad/a-spline-face-across-its-charts-seam-has-no-volume.md` lands, so
this goes first or with it.

## Fix

`geom_brep::eval_in_cover` reads a point in the cover. The certificate's cell
grid needs its cells repeated a period on, as
`geom_core::spline::compose::tensor`'s `CoverRead` repeats its own. The same
holds of a fit the lift reads beside its deck element
(`geom_brep::LiftedImage::Beside`): its points are the stored net's moved by
the element, so they too are past the domain.

## Closed

The lane meshes such a face on the chart's net repeated past the seam
(`geom_brep::chart_over`, laid by `mesh/src/nurbs_cert.rs`'s
`FaceBounds::lay`), its bounds the chart's own cells in each lap, and its
boundary has a chord point where it crosses the seam's line. The barrel cut
at 0.2 and 0.7 gives 3.8068 at 1e-2, as cut at 0 and 0.5
(`mesh/tests/a_face_across_its_walls_seam_meshes.rs`).
