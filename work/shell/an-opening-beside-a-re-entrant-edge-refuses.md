---
id: an-opening-beside-a-re-entrant-edge-refuses
kind: issue
title: A face beside a re-entrant edge does not open, as an L-shaped part's inner side
status: closed
opened: 2026-12-26
priority: P0
closed: 2026-12-29
pr: 11528
---

Opening a face refused where one of its edges is re-entrant. The simplest body
is an L: the outline (0,0) (40,0) (40,15) (15,15) (15,40) (0,40), 20 mm high,
opened at either of its two inner sides, at 1 or 2 mm. Its other six faces
open. Of 1,902 openings of random prisms, 142 have a re-entrant edge, and none
of them opened (2026-12-25).

*The shape is defined.* In the L with the side y = 15 opened at 2 mm, the wall
at x = 15 rises from the opened side's edge. It keeps its thickness, x from 13
to 15, and ends in the plane y = 15, facing down into the hollow. So the hollow
reaches x = 13 there, 2 mm past the opened face's edge at x = 15.

*What it took.* The rim lies between the opened face's outline and the
hollow's, and the rim surgery took the second to be a ring inside the first.
Beside a wall that rises, the hollow's runs outside, and the two cross. A hole
of the opened face can be crossed too, and a bore's wall can end under a wall
that rises, so no outline has a partner. So `crates/topo/src/shell/outline.rs`
takes the rim as what one region covers and the other does not: every outline
of the opened face is cut against every outline of the hollow, holes included,
each outline that is not cut is placed in the other region, and the loops are
sorted into faces, each hole into the smallest outline round it. A part of the
opened face keeps its sense, and the end of a rising wall faces the other way.

*Measured on 2026-12-28.* Of the 142, 80 open, at tier 3 and meshed: all that
main refused at the rim. The other 62 stop earlier, while the walls are moved
in, with refusals that openings beside no re-entrant edge stop at too: most
where a corner finds no place on an edge beside it, a few where a corner of three
surfaces has no offset point, and two where two edges move one corner to
different places. The 1,622 that opened are unchanged, volume for volume.
An L whose inside corner is filleted stops there as well, at its three inner
faces: a flat side runs smoothly into the fillet, and that corner of three
surfaces has no offset point.

*What still refuses.* Two openings that share an edge
(`shell-open-at-two-adjacent-mouths-refuses-at-the-rim-glue`), a curved face
where a hole's outline runs into an outer boundary
(`an-opening-on-a-curved-face-refuses-where-its-rims-outlines-cross`), a wall that
goes all the way round beside a flange
(`a-flanged-tube-does-not-open-at-its-narrow-wall`), outlines
that meet at a corner or along an edge without crossing (something is one wall's
thickness away), and a face that the walls beside it use up. A boss that stands on the
opened face alone refuses as it should, since nothing would hold what is left of
it; one nearer to the face's edge than the wall is thick opens. Two sides of a T
or a cross that a file states on one surface open together or not at all, and
two that no edge joins do not open together. Splitting the surface opens them,
as a T that is drawn rather than read back has them apart.
