---
id: an-opening-beside-a-re-entrant-edge-refuses
kind: issue
title: A face beside a re-entrant edge does not open, as an L-shaped part's inner side
status: open
opened: 2026-12-26
priority: P0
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
Beside a wall that rises, the hollow's runs outside, and the two cross. So
`crates/topo/src/shell/outline.rs` cuts both outlines where they cross, and
parts them there into one face a piece: a piece of the opened face keeps its
sense, and the end of a rising wall faces the other way. Two outlines with no
crossing make no cut. Which of the two is round the other is then read, and not
assumed: a pocket's floor has only rising walls, so its hollow is round it, and
so is a hole that an arm stands in.

*Measured on 2026-12-26.* Of the 142, 79 open, at tier 3 and meshed: all that
main refused at the rim. The other 63 stop earlier, while the walls are moved
in, with the refusals that 101 openings beside no re-entrant edge stop at too:
57 where a corner finds no place on an edge beside it, 4 where a corner of three
surfaces has no offset point, and 2 where two edges move one corner to
different places. The 1,622 that opened are unchanged, volume for volume.
An L whose inside corner is filleted stops there as well, at its three inner
faces: a flat side runs smoothly into the fillet, and that corner of three
surfaces has no offset point.

*What still refuses.* Two openings that share an edge
(`shell-open-at-two-adjacent-mouths-refuses-at-the-rim-glue`), an opened face
with more than one hole, and outlines that meet at a corner or along an edge
without crossing. A boss that stands on the opened face alone refuses as it
should, since nothing would hold what is left of it.
