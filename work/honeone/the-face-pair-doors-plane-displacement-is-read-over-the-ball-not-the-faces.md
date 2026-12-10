---
id: the-face-pair-doors-plane-displacement-is-read-over-the-ball-not-the-faces
kind: issue
title: The face-pair door reads two planes' displacement over the ball enclosing the faces, so a pair within ε at every point of both faces reads in band, where the class reading at the vertices holds it
status: open
opened: 2026-12-10
priority: P2
cost: M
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
data the ladder levers. The TOPO row above waits on this, or on a
ruling that the refusal is right.
