---
id: tier-3-refuses-a-filleted-plates-mirror-image-with-its-rows-completed
kind: issue
title: tier 3's battery refuses the uneven filleted plate's mirror image with its rows completed (EdgeCertification, the image's FidelityU envelope term), across x = 0 and a generic plane, where the embedding question asked bare reads it Embedded
status: closed
opened: 2026-12-01
priority: P1
cost: M
branch: pcert/mirrored-shared-rows
pr: 10073
closed: 2026-12-23
---


## Finding

Found by EMBED's lane `embed/verdict-read` (PR 7666) on its head
`44eb3561db`, which holds the landing tip `66370b338c` and main
`2f92f7ad7b`.

The body is the suite's uneven plate
(`crates/sweep/tests/self_intersection_proves_injectivity.rs`,
`one_uneven_plate_is_embedded_in_every_rigid_pose_and_its_axis_mirror`):
a rounded plate of four different corner radii, every edge filleted at
`0.1`, at `f64`. Mirrored with `topo::mirror_body` and its rows
completed (`topo::test_support::completed`), `topo::geometric` (tier 2,
the session box and tier 3's local battery) refuses the image, first
finding

`EdgeCertification { edge: EdgeKey(9v1), error: Row { surface: SurfaceKey(1v3), refusal: Image(Some(EnvelopeTerm(FidelityU))) } }`

with the same finding on further edges after it (10v1 to 13v1 and on,
across several surfaces). It reads so across `x = 0` (through
`(0, 0, 0)`, normal `(1, 0, 0)`) and across the generic plane through
`(0.2, −0.1, 0.3)` with normal `(0.3, −0.5, 0.81)`; the row asserts
both by that first finding.

## Against the closed row

`a-cylinder-rim-on-a-turned-frame-stores-a-rounding-in-its-axial-channel-at-f64`
(closed 2026-11-25) says the uneven plate mirrored across a generic
plane "reads `Embedded` now". That is true of the embedding question
asked bare: on the landing tip the suite's door asks without tier 3,
and its row pinned `Embedded` for both mirrors. It is not true of tier
3's battery, which refuses the same completed image, so on a tree where
the question reads tier 3's verdict (PR 7666) the image has no verdict
to be asked on.

## Checked beside it

The other mirror images the landing tip holds as `Embedded` are passed
by tier 3 on the same head, read from the rows, which ask through
`topo::geometric` or the at-rest finish and fail loudly where tier 3
refuses: the ring and the half rod on a block, on the grid and off it
(`the_ring_and_the_block_hold_mirrored_across_a_generic_plane`), and
the flush union (`a_flush_union_mirrored_across_a_generic_plane_holds`,
through `sweep::test_support::finished`). The plate is the one image
refused.

## Not known

Which envelope term's reading fails, and whether the fillet strips'
re-derived rows or the plate's own are the ones refused (the first
finding's surface is `1v3`): not traced.

## 2026-12-03: a second body (EMBEDSMOOTH lane split-arm, PR 8054)

The holed plate of
`a_hole_a_millimetre_from_a_fillet_strip_is_embedded_in_every_pose`
(`holed_plate((0.849, 0.25), 0.05)`, every edge filleted at `0.05`),
mirrored across the plane through `(0.1, −0.2, 0.4)` with normal
`(1, 2, 3)` and its rows completed (`mirrored_generically`), is refused
by `topo::geometric` at both `f64` and `Interval`, sixteen
`EdgeCertification` findings, every one `Image(Some(EnvelopeTerm(FidelityU)))`,
first `EdgeKey(6v3)` on `SurfaceKey(21v1)`; edges `6v3` to `18v1`,
`27v3`, `43v5`, `44v5` across eleven surfaces. The row pins that first
finding, as the uneven plate's does. Before that branch merged main at
`2f470b346d`, its row's door asked the image without tier 3, and the
image refused the embedding question on the plane against a mouth torus.

## 2026-12-23

Taken with `the-mirror-of-a-split-cone-escalates-its-pcurve-envelope-at-1e-12`,
whose spec section covers both.

## 2026-12-23: cause and fix (`pcert/mirrored-shared-rows`)

**The term and its value.** `FidelityU` reads 0.6283185307179586 on the
plates' fillet cylinders, which is `0.1·2π`, and 1.6336 on the tori: a
whole period of the azimuth, metered at the chart's arm. It is not a
miss in space and not a width.

**Where it starts.** In the edge's description, not in its half-edges'
rows. A fillet's edge is stated as a shared row, which holds its image on
each wall. The mirror negates an analytic chart's azimuth, and restated
the shared row's image so; negated, it stands a whole period off the
image the mint places in the principal window, which is no row (C4). The
mirror drops the half-edges' rows for that very reason and the
description's image was left behind. All sixteen findings of each plate,
at both planes, are this.

`mirror_body` now takes the caller's tolerance and places such an image
again from the mapped carrier on the mapped chart
(`geom_brep::Pcurve::placed_again`, the derivation check 4 reads a row's
placement against). Both plates' mirrors read `Embedded`, at `f64` and
`Interval`, and their rows ask it. The split cone's refusal
(`the-mirror-of-a-split-cone-escalates-its-pcurve-envelope-at-1e-12`) is
unrelated: an enclosure's width at 1e-12.

**The same omission in the reversal.** `Body::revert` negates a plane's
`v` and restated the chart images on it, but not a shared row's. A D and a
triangle swept along a line, a turn and a line have such joints between a
plane and an analytic wall, and their reverse, their mirror and a
subtraction of them were refused at `MapResidual`, on main as well. The
isometry map, the reversal and the mirror's placing now read one
exhaustive walk over the images a description states
(`geom_brep::EdgeDescription::try_map_stated_images`).

**At 1e-12** the uneven plate's row passes. The holed plate's is red, on
main too, before it reaches the mirror: the finish of its moved image
refuses on `contact_touch`
(`work/embedsmooth/a-contact-edges-touch-encloses-microns-at-interval-at-eps-1e-12.md`).

## Closed

PR 10073, as above. The holed plate's row stays red at ε 1e-12 on its moved
image, which is EMBEDSMOOTH's row, and not on its mirror.
