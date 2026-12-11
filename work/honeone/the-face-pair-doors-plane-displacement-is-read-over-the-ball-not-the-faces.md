---
id: the-face-pair-doors-plane-displacement-is-read-over-the-ball-not-the-faces
kind: issue
title: The face-pair door reads two planes' displacement over the ball enclosing the faces, so a pair within ε at every point of both faces reads in band, where the class reading at the vertices holds it
status: closed
opened: 2026-12-10
priority: P2
cost: M
pr: 8935
branch: topo/merge-face-pair-door
closed: 2026-12-11
---


Found by TOPO's lane `topo/merge-face-pair-door`
(`work/topo/the-merge-reads-two-planes-beside-the-face-pair-door-and-acts-on-a-bare-relation.md`),
which routes the coplanar merge's planar pairs through the face-pair door
and measured what moved.

## What

`geom_brep::carrier_eq::pair_door_reading` adds, after the plane ladder
decides one plane, `coincident_over_extent`: the displacement's upper
bound over the pair's consumed extent, `‖n₁ × n₂‖·R + |e|` (`reading`'s
plane arm, row `carrier_plane_reach`), where `R` is the radius of the
ball enclosing both faces (`topo::boolean::carrier_pair::pair_extent`)
and `e` the offset at its centre. The ball reaches past the faces, so
the bound can sit in band for a pair whose two carriers are within ε of
each other at every point of both faces.

Two planes' displacement is affine in the point, so its largest
magnitude over two planar faces is reached on their boundaries. The
class reading reads exactly that (`topo::one_record::worst_cell`, "Two
planes": each vertex and each boundary edge's ends), so one fact, how
far two plane carriers part over the faces, is read two ways that
disagree in the band's lower decade.

## Where it costs a verdict

`crates/topo/tests/split_through_an_apex.rs`,
`random_bases_with_corners_in_the_band_split_sound`, random base 2
(three base corners `0.9 ε` above the cut plane, two of them adjacent):
the side triangle through the apex and those two corners lies within
`0.9 ε` of the cut plane at every point, as does the section face beside
it; the door's bound over their ball reads `1.056 ε`–`1.064 ε` at every
eps row (1e-9, 1e-6, 1e-12), in three of the row's poses ("turned",
"turned about z", "flipped and turned"), either way up: six splits. On
main the merge reads these pairs by the plane ladder alone, which
decides one plane, and the split builds; through the door, the split's
finishing merge refuses (`MergeCoplanarError::Escalated {
NeighbourCoincidence }`). The other poses read the same geometry Zero,
so the verdict also moves with the pose.

## Fix shape

Read the plane arm's displacement over the faces' boundaries, as
`worst_cell` does (an affine function's extreme over a polygon is at a
vertex; a curved boundary edge at its cover's range), rather than over
the enclosing ball; or have the door read the plane pair through the
same home `worst_cell` reads. The ball stays the arm for the angular
data the ladder levers.

## Fixed

PR 8935, with the TOPO row above. One reader of affine functions over a
planar face's boundary, `topo::one_record::affine_over_boundary`, reads
both the class's "Two planes" arm and the door's: the door hands the
plane ladder's coincidence the gap between the two planes
(`geom_brep::carrier_eq::PlaneGap`) through
`pair_door_reading_over`, and `boolean::carrier_pair`'s
`seated_gap_over` reads it on each face read over, from its seat. The
ball's bound stays where no boundary reads (an edge with no cover) and
for every curved kind. The split row above is green at the three eps
rows.

## Closed 2026-12-11

PR 8935 merged at 2ff36e5fe9 (single Opus FULL review, fix pass done). The merge groups unglued planar pairs only through the face-pair door (`Continuation<T>`), and the door reads two planes over the faces' boundaries through `FacesReach` and one `PlaneGap`, shared with `worst_cell`. The apex split pairs now build; nothing moved One→Undecided. Follow-up: `work/charttail/chart-region-reads-two-planes-over-two-faces-beside-the-face-pair-doors-reader.md` (P3).
