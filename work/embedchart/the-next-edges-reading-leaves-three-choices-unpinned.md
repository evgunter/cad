---
id: the-next-edges-reading-leaves-three-choices-unpinned
kind: issue
title: What the reading along a corner's next edge chooses without a row: 16 places, a graze, and the fine cell
status: open
opened: 2026-12-28
priority: P3
---

## Finding

From the reviews of PR 10438. `along_the_next_edge` and `next_edges_columns`
(`crates/topo/src/injective.rs`) make three choices that no row holds. None can
certify a pair that crosses: each only decides whether a corner is read, split or
refused.

1. **The far column is sought at 16 places** (`PLACES_ALONG`), the nearest to the
   vertex first. A shared edge that crosses between two of them and is past the
   column at none is not read. One that is past even the vertex's own column at none
   of them is refused at once, though a small enough cell might read it. No body is
   known with such an edge.
2. **A graze taken for a crossing goes unseen.** With the upper end of the
   evaluated point's enclosure asked in place of the lower (`across_at`), every row
   passes. The two differ by that point's rounding, and on 90 corners whose edge ends
   on the far column both refuse every one. A reviewer's oracles gave the same
   readings under it and dropped no point.
3. **The fine cell is not one of the walk's.** It is 16 ε along each axis with the
   vertex in its middle; the walk stops a cell whose diameter is 16 ε, where the
   halving put it. So a corner with something else some 8 to 16 ε from its vertex
   may be refused though a cell of the walk would read it. The reviewer tried next
   edges 3 to 100 bands long and did not reproduce it.

**Two figures that no register holds**: a shared row's summed distance is at most
0.214 ε, over 552 rows on spline edges, and 128 of 200 rows lost the fact at ε 1e-12
with the sampled schedule and the placement read in. Both were measured on heads
before PR 11224 changed how sections are fitted, so neither is today's.
