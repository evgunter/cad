---
id: a-ringed-face-on-a-wall-closed-in-v-refuses-its-area
kind: issue
title: A ringed face across the seam of a polynomial wall closed in v refuses its area, and the same wall closed in u measures
status: closed
closed: 2026-12-24
priority: P1
opened: 2026-12-24
---

## Seen (SECTARMS, PR 10291's review, 2026-12-24)

A face across the seam of a closed polynomial wall, with a ring over the
seam or past it, refuses `Escalated { check: Extent, QuadRead::FaceExtent }`
where the net is closed in `v`. The same region on the same wall with its
channels exchanged, closed in `u`, measures. So does a rational wall in both
directions (the reviewer's run, not re-run here).

`wall(1.0, 0.0, 1.0)` of `crates/geom-brep/src/props/quad/cover.rs`'s tests,
outline `[0.6, 1.3] × [0.1, 0.9]`, ring over `[0.3, 0.7]` in the other
channel, `trim_in_cover` and then `trimmed_patch_face_rounds`, ε 1e-9. The
flux agrees between the two to 1e-13 wherever both answer.

| ring | area, closed in `u` | area, closed in `v` |
|---|---|---|
| none | [3.45, 5.55] | [1.26, 7.74] |
| [0.7, 0.8] | [2.97, 5.34] | [0.03, 8.27] |
| [0.95, 1.05] | [2.97, 5.34] | refused, extent [0, 0.31] m |
| [1.1, 1.2] | [3.03, 5.40] | refused, extent [0, 0.32] m |

No round changes these areas. The number is not wrong anywhere: the width
is. Green's columns run along `v` from the domain's start to the trim
(`column_spans`). On a wall closed in `v` and repeated past its seam that is
the closed channel's whole length, with a bend at each knot, and the area's
width grows with it; a ring adds its own columns to the width while it
takes area away. `reads_transposed` picks the direction whose column meets
fewer spans for a rational net alone, and reads a polynomial one as given.

No verb makes such a face today
(`work/sectarms/every-driven-boolean-on-a-closed-spline-wall-refuses.md`).

## Owed

The direction chosen for a polynomial net as for a rational one, or an area
rule whose width does not follow the column's length. The first changes
which way every polynomial trimmed face is read, so its pins and costs are
the measure.

- A windowed `barrel_solid_split_on_the_seam` closed in `v`, beside the row
  `a_face_across_its_walls_seam_with_a_ring_has_its_volume`.

## Closed

The area's columns start at the region's own lowest `v`
(`geom-brep/src/props/quad/trimmed.rs`, `chord_polygon_area`): a closed
loop's sum is the same from any start, and the chart below the region was
width and nothing else. The direction a net is read in stays as it was. Over
104 distinct faces of topo's and sweep's spline rows, read at round 0, the
moved start widened none; the other direction widened 21, up to 2.4 times,
and took the (2, 1) rational calls twice as long.

Held by `a_ringed_faces_area_reads_alike_on_either_closed_channel`
(`props/quad/cover.rs`) and, on a body,
`a_face_across_its_walls_seam_with_a_ring_has_its_volume`.
