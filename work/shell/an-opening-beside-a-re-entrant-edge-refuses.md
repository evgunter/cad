---
id: an-opening-beside-a-re-entrant-edge-refuses
kind: issue
title: A face beside a re-entrant edge does not open, as an L-shaped part's inner side
status: open
opened: 2026-12-26
priority: P0
---

Opening a face refuses where one of its edges is re-entrant. The simplest body
is an L: the outline (0,0) (40,0) (40,15) (15,15) (15,40) (0,40), 20 mm high,
opened at either of its two inner sides, at 1 or 2 mm. Its other six faces
open. Of 1,902 openings of random prisms, 142 have a re-entrant edge, and none
of them opens (2026-12-25).

*Where.* `corner` in `crates/topo/src/shell/rim.rs` refuses with
`Barred::WallRises`: "a wall beside it stands up from its edge". It is asked
before anything is cut, and holds whatever the angle and the thickness. Of the
142 it stops 116, and the others stop first at another corner. A shell that
does not ask it (main at 62b8bc499ba) refuses all 142 later on: mostly a corner
finds no place on an edge beside it, a loop of the rim lies outside the loop
that bounds it, or a curved face comes out inside-out.

*The shape is defined.* In the L with the side y = 15 opened at 2 mm, the wall
at x = 15 rises from the opened side's edge. It keeps its thickness, x from 13
to 15, and ends in the plane y = 15, facing down into the hollow. So the hollow
reaches x = 13 there, 2 mm past the opened face's edge at x = 15.

*What it takes.* The opened face's outline and the hollow's outline in its
plane then cross, at the two points where the rising wall's edge x = 15 meets
the hollow's floor and ceiling (z = 2 and z = 18). The rim surgery takes the
second to be a ring inside the first. It would have to cut both outlines where
they cross, and make one rim face of each piece between two cuts. A piece
outside the opened face faces the other way, into the hollow. The end of a wall
beside the rising one then stops on the edge that the rising wall starts from,
part of the way along it, as `Corner::Stand` stops an end part of the way along
a smooth neighbour's rim. That corner is the nearest thing to build it from.

The recourse that the refusal names, to open the rising wall as well, works.
