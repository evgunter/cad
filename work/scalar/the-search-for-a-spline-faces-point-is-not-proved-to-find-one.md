---
id: the-search-for-a-spline-faces-point-is-not-proved-to-find-one
kind: issue
title: The search for a point clear of a spline face's edges is not proved to find one wherever there is one
status: open
opened: 2026-12-24
priority: P2
cost: M
---

Filed by SCALAR's unit that reads a spline face's side at a point
(2026-12-24).

DESIGN `[topology.operators]` ("Which way a loop turns") owes a reading to
every loop that winds round a point ε or farther from each of its edges.
`topo::spline_trim::side` reads a spline face's side at such a point, and
`topo::clear_point` searches for it. **The search is not proved to find one
wherever there is one.** A face that it misses reads
`ChartSideUnread::NotFound`, as a face that is too thin does, and check 6
refuses it (`SplineSideUnread`, `SplineSideWhy::NotFound`), sound as it may
be. The refusal says that no point was found, and not that the face is thin,
and that there is no way through yet. `side_rows`'
`a_spot_that_the_search_misses_is_refused_as_not_found` pins one such face.

## The miss that is known

**A spot that only corners touch, on a loop of more than 1,024 edges.** Four
corridors 1.9ε wide and 0.2 m long meet in one spot, whose middle stands
1.34ε off the four corners about it. Nothing else of the face is clear. With
the walls cut into this many edges, stated from 12 different corners:

| edges | not found from |
|---|---|
| 504, 1,004, 1,504 | none |
| 2,004 | 2 of 12 |
| 3,004 | 1 of 12 |
| 5,004 | 7 of 12 |

Corners are looked from 256 at a level, over four levels, so past 1,024 some
are never looked from, and which ones moves with the corner that the loop is
stated from. Before this reader the side was read off a mean width, which is
about 1.9ε here at any number of edges. So by arithmetic main read it (not
run).

A spot of any shape whose touching places all fall between those looked from
is missed the same way: sixteenths of an edge, and of each smooth piece of
an edge that has several. Beyond them only the four widest discs are moved
along their edges. None of that kind has been met. An edge that bends more
than its sixteen chords show can also put the search's distance off. The
certificate is not misled by it, and refuses.

## What is found

- Seeded thin faces of seven families that hold a disc over ε: all of them,
  over six seeds at 1,120 cases each, at ε 1e-9 and 1e-6 (`side_rows`'
  `seeded_thin_faces_are_read`, which runs 56).
- The pockets where 4 to 40 corridors meet and the stars of 5, 9 and 40
  points that
  `the-search-for-a-loops-point-misses-pockets-and-moves-with-the-first-edge`
  names for the planar reader (`a_spot_that_only_corners_touch_is_found`).
- Three shapes that earlier forms of this search missed, each now a row: a
  room off a long strip whose sides are one edge each
  (`a_room_off_a_strip_is_found`), a gear of 150 inward teeth stated from a
  valley (`a_gear_reads_whichever_corner_it_is_stated_from`), and a pocket
  opposite an edge of 2,000 pieces
  (`a_pocket_is_found_beside_an_edge_of_many_pieces`).

## What would close it

For lines and arcs on a plane, the offset search that
`the-search-for-a-loops-point-misses-pockets-and-moves-with-the-first-edge`
describes misses nothing. On a curved sheet an edge has no such closed
form. A cover of the loops' chart box, each cell dropped once it is shown
within ε of an edge or not wound round, would be a proof either way, at a
cost that grows with the length of the edges over ε, which a thin face of a
metre's length cannot pay.

## A face that is too thin is not told so

Found by PR 10970's review. A face 1.5ε high, which holds no clear point, is
refused in the same words as one whose point the search misses: "no point
inside it is found clear of its edges … There is no way through yet". The
planar twin (`LoopTurnWhy::Thin`) says "make the loop wider where it is thin,
or tighten the tolerance", and for this face that is the way through. The
kinder sentence is true only once the search can tell "too thin" from
"missed", which is what this row asks of it. Its words are then Ev's to agree.

## A sphere's face rests on it as well (PR 11362, 2026-12-26)

A ball's face with two corners at each pole, or two at one and the other inside
it, reads the right way round at a point of its own under either sense bit. Only
a clear point found **off** it refuses the wrong one (`k = 2` on `face_side`,
`crates/topo/src/spline_trim.rs`). So there a point that the search misses
passes a wrong bit, where everywhere else it refuses a sound face. The review
measured it: such a face passes turned once all that it leaves of the sphere is
under about 2 to 2.5 ε wide. No Boolean or import brought so thin a body to
check 6.
