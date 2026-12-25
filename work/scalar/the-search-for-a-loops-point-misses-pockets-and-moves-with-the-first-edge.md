---
id: the-search-for-a-loops-point-misses-pockets-and-moves-with-the-first-edge
kind: issue
title: The search for a point inside a loop misses pockets, and what it finds moves with the first edge
status: open
opened: 2026-12-24
priority: P2
cost: M
---

DESIGN `[topology.operators]` owes a reading to every loop that winds round a point ε or farther from each of its edges. `Region::search` (`crates/topo/src/loop_winding/turn.rs`) finds such a point by a short search, and refuses where it finds none. It misses some, and none of its refusals is a wrong turn.

**P2 and not the default P1.** Main refused every one of these loops too, since their mean width was in band. A sketch refuses their like before the reader sees them: `profile` stops the strips, the corridors and the stars below 12ε. No public body is known that reaches one.

## What it misses

Found by the two reviews of PR 10435, and measured again with their rows once its search had its present form. In units of ε:

| loop | its deepest point stands off | answer |
|---|---|---|
| 4, 6, 12 or 40 corridors 1.9 wide that meet in a pocket | 1.34, 1.90, 3.67, 12.1 | refused |
| a star of 5 narrow points, 1 m long | 1.90 | refused |
| a star of 9 narrow points, 60 to 4,000 long | 3.0 | refused |
| a star of 40 narrow points, 1 m long | 12.0 | refused |
| random thin loops of seven families, 604 of them | up to 1.89 | 231 refused, 104 of those with a point past 1 |

The pocket of the first row can be of any size, given enough corridors. `turn_rows.rs`' `a_pocket_where_corridors_meet_is_not_found_yet` pins the one of four corridors.

**The answer moves with the edge that a loop starts from**, and with the way it is run, between read and refused and never between the two turns. Of 100 of the stars, 20 changed from another corner and 19 when run backwards, since the climb takes its axes from the first edge. Past 256 edges the ones looked from are stepped, so a strip of 1,005 edges with a pocket 20 across was read from six of eight starting edges and refused from two. Two faces that share a loop run it opposite ways, so one can read and the other refuse.

The rows that are red on this are on the reviews' branches: `loop_winding/turn_rows/review_p.rs` at `81cd0818ed1` and `loop_winding/review_q_rows.rs` at `0102bef2634`.

## A search that misses nothing, for lines and arcs

Where some point stands ε or more off every edge, move it straight towards its nearest edge point until it stands exactly ε off that. No other edge comes nearer than ε on the way, and the loop is not crossed, so the winding is the same. So it is enough to look along each edge's own offset by ε, on either side, and along the arc of radius ε about each corner that points inwards. Another edge shuts out the part that lies within ε of it, which has a closed form. A stretch that no edge shuts out is a point; where none is left there is none. There is no tuned constant, and the start of the loop does not matter.

Checked by reading, and not built. The argument holds. What it leaves out:

- **The winding has to be read as well.** The offset on the outer side of a loop survives nearly everywhere. For a loop that does not cross itself, all that survives on the left of its edges lies in one piece of the plane, and so on the right, so one point of each settles it. A loop that crosses itself parts there, and to find it out takes a winding at each stretch, which is a further factor of the edges.
- **A stadium shuts out one interval of a line, and more elsewhere.** Along the arc about a corner a convex set can leave two or more stretches, and the set within ε of an *arc* is not convex, so it can take two intervals from a line.
- **"None left" is a proof only up to the margin.** Offset by ε and a little, so that the certified reading passes, a loop whose deepest point stands between the two is refused. Over a box the ends of the intervals are enclosures, and nothing left proves nothing.
- **The square of the edges is dearer than today past 256 of them**, where the look is bounded: 4,000 edges are 32 million intervals, before the sort on each line. A box tree over the edges, asked for those within 2ε of a stretch, should bring that down.
- **An edge that is neither a line nor a circle's arc** (an ellipse, a spiric, a spline) has no such form, neither to look along nor to shut out with. A loop that has one keeps today's search, or takes chords of it with their sag added to ε and loses that much.

## A body that meets it (2026-12-24, found by the review of PR 10693)

Check 6 now refuses a flat face whose loop has no turn that the reader finds, so a body meets this limit too. The triangle (0, 0), (2.5 m, 0), (0.857 m, 2.055 ε) has a point 1.027 ε from every edge, and is refused as `Together`. As a face of a thin tetrahedron it is refused at rest by nothing else: main keeps that body. Of the thin bodies that the review built, over 6,000 tetrahedra and 149 pyramids, only faces in the last 3% above 2ε of width met it.

## A search that finds these (2026-12-24)

`topo::clear_point`, written for spline faces, finds a point in each kind of
loop that the table names, at the one size of each that was tried: 4, 6, 12
and 40 corridors 1.9ε wide, and stars of 5, 9 and 40 points
(`spline_trim::side::side_rows::a_spot_that_only_corners_touch_is_found`,
on a flat spline sheet). It grows a disc that touches an edge or a corner at
one place, and bisects its radius. It asks nothing but how far the nearest
edge is and how often the loops wind (`Field`), so `Region::search` could be
replaced by it. It takes no axes from the first edge, though past 256 edges
it too looks from some of them only. It is not proved to miss none
(`the-search-for-a-spline-faces-point-is-not-proved-to-find-one`), and past
1,024 corners what it finds can still move with the corner that the loop is
stated from. That has to go before it can serve the planar reader, whose two
faces of one loop have to agree. The planar reader is not changed here.
