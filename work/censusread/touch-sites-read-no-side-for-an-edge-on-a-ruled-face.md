---
id: touch-sites-read-no-side-for-an-edge-on-a-ruled-face
kind: issue
title: Arm 2's touch sites read no side for a line edge one of whose faces is a cylinder or cone it is a ruling of
status: closed
opened: 2026-11-03
closed: 2026-12-25
pr: 11035
priority: P1
cost: M
---


Found by PR 6415's sweep (`restread/edge-on-ruling-in-face`).

## What

PR 6415 reads an edge lying in a planar face of its **own** solid, where a face of the edge is a cylinder or cone the edge is a ruling of, by that face's chord across the edge (`census::Link::chord_on_edge`, `link::FaceSector::chord`, `link::chords_clear`). The census's touch sites between two solids (`census.rs` `TouchSite::links`) still build such an edge's link with `Link::touch_on_edge`. That refuses `TouchUnread::Unreadable` for the ruled face, in three arms:

- **`EdgeInFace`** has the same shape, a line edge against one planar face. The chord argument applies as it stands.
- **`EdgeEdge`** and **`EdgeCross`** hold the other link as an edge, two sheets. The lens would have to lie on one side of each.

**Measured** (default ε, on the PR's branch): a tip of a separate solid, its wall an arc leaving the floor across it or tangent to it, resting on a slab (`union` builds 2 solids). The census returns `Ok(())`: the touch is answered before the link reader reads it, so no refusal from these arms has been observed. A crossing across two solids is no Boolean result, and no body has been built that reaches the link reader here.

## Fix

First find a body that reaches these arms (a refusal measured). Then read `EdgeInFace` through `chord_on_edge`, and give the edge-edge arms the lens held against both sheets, or a typed refusal naming it.

Moved from RESTREAD to CONTACTHOLD on 2026-11-20, by `git mv`, when RESTREAD merged into CONTACTHOLD: RESTREAD held no P0 or P1 row, so no sitting would dispatch it on its own (`work/README.md`, Track size), and its charter is one CONTACTHOLD carries.

Moved from `work/contacthold/` to `work/censusread/` on 2026-11-25, when CONTACTHOLD closed (`docs/doc-ledger/contacthold-leaves-the-tracker.md`); id unchanged. The cleanup re-read the row against main at `6003877ad` and found it live.

## Seam (2026-12-22)

HONEONE's `honeone/arm-two-reads-the-wedges` moved arm 2's planar line
sites onto the wedge reading (`census.rs` `TouchSite::along_a_line`):
`EdgeEdge` by `line_wedges`, `EdgeInFace` by `edge_in_face_sides`, the
reading pass 4 takes of an edge in a face of its own solid. A site with
a face that is not planar still goes to the touch analysis
(`TouchSite::touch_verdict_at`) and refuses there, as this row says,
because `crates/topo/README.md`'s exclusion step says any other touch a
curved face takes part in refuses. The `EdgeInFace` fix is now one
line: let `along_a_line` send a ruled edge in a planar face to
`edge_in_face_sides`, which reads it by its chord already
(`touch_reading`, `Link::chord_on_edge`), with that README clause
amended. For `EdgeEdge`, `line_wedges` reads a ruled face by its tangent
at the edge's length, the window PR 9625's review found for an edge in a
face (`work/censusread/tier-3-prime-reads-two-coincident-pi-seams-on-a-material-crescent-ruling-as-disjoint.md`
holds pass 5's own case of it), so it stays refused.

## A body that reaches the `EdgeInFace` arm (2026-12-24)

Measured by ATREST's `atrest/seams-crossing-on-an-overlap`, default ε. A
block (half-width 1, `z` from 0 to 1) and a rod of radius 0.2 revolved a
full turn about `y` (`y` from -0.5 to 0.5), placed with its axis at
`z = 1.1` and turned about it so that its seam lies in the block's top
(30 degrees below the horizontal). The two overlap by a segment 0.1 deep.
The at-rest census reports the seam in the top (`EdgeFaceOverlap`), its
two ends on it (`VertexOnFace`), and then `CensusUndecidable` on the two
solids: "they touch at a curved face or edge, and the check cannot yet
tell which side each is on". Turned 1 radian further, the same two solids
are decided to interfere and a `Gap` quiets the finding. With the axis at
`z = 1` or `0.9` the aligned rod reads the same way, and so does a rod
longer than the block.

Raised P3 to P1 for that: where a chart is cut decides whether an overlap
is found at all, on an everyday pose, and the finding that the author
gets instead can be neither quieted nor refused. It is the reason that
`work/atrest/a-press-fit-of-two-revolves-with-aligned-seams-is-never-quietable.md`
was P1, one step earlier.

## Closed (2026-12-25)

**`EdgeInFace` is read.** `TouchSite::touch_verdict_at` reads a ruled edge
in a planar face by `touch_reading`, at the middle of each cell. The one
line that the seam note above proposed would have been wrong:
`edge_in_face_sides` reads the ruled wall by its tangent. The chord itself
needed a bound for each verdict (`link::ChordReach`,
`crates/topo/src/link/README.md`): at the wall's own lever, a wide bore
over a narrow post read as a crossing where the two overlap within the band.

- `crates/sweep/tests/a_ruled_edge_in_another_solids_face.rs`: a cylinder
  and a cone, seam in the top, sunk at every turn from just past the band
  to the whole rod, and off it, dipping within the band, at rest, and
  against a narrow post, at `f64` and `Interval`.
- `editor-core`'s `intent_s5_c_quietable::a_rod_whose_seam_alone_meets_the_top_is_quietable`:
  a `Gap` quiets that overlap, the seam in the top or off it.
- `link::chord_rows::a_chord_for_a_crossing_stops_where_the_planes_face_does`
  and `census::edge_in_face_agreement::a_drums_seam_resting_on_a_slab_reads_a_rest`.

**What is left has rows of its own:**

- the pose measured above, a rod *shorter* than its block, needed a ruling
  too, and is read in the same PR:
  `an-unread-seam-end-hides-the-overlap-its-seam-decides`;
- `EdgeEdge`, `EdgeCross` and the seam's ends:
  `two-ruled-sheets-meeting-along-or-across-an-edge-read-no-side`.
