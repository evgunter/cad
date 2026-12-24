---
id: a-part-is-read-by-its-feet-twice
kind: issue
title: A part beside a face is read by its feet twice, first by its own distance to the trim alone, which a turned pipe pays thousands of pieces for
status: closed
priority: P1
cost: M
branch: embed/a-part-is-read-by-its-feet-once
opened: 2026-12-24
closed: 2026-12-24
---

**Review tier: single, full, letter M** (EMBED orchestrator, 2026-12-24,
before any draw): a reading that decides whether two faces touch loses one of
its two passes, and a clear that it gave must not be lost.

**What happens.** `by_feet` (`crates/topo/src/clearance/part_distance.rs`) cuts
a part beside a face into pieces and reads it twice: first with the part's own
distance to the trim as the only thing that clears a piece, up to 2,048 pieces,
and then with the stops as well, up to 256. The first was there because a stop
cost a near run for every piece. Since PR 10325 a stop that is not beside the
piece costs a comparison, so the reason is gone.

**Measured** with the rests asked (`embed/a-piece-reads-the-stops-near-it-scratch`
at 2fa246868e, f64, eps 1e-9, opt level 1), on three pipe elbows of
`tube_along_arc` and its hollow sibling, turned 0.7 rad:

| body | both readings | the first left out |
|---|---|---|
| A, `0.01`, wall `0.002` of `0.003` | 1.22 s | 1.05 s |
| B, `0.001`, wall `0.00029` of `0.0003` | 6.71 s | 0.84 s |
| C, `0.001`, solid, `0.00001` | 6.12 s | 0.35 s |

Each slow rest is a circle on the other face's torus. The first reading takes
2,047 pieces of it, 0.37 ms each and one under its budget; the second takes 31
to 49.

## Built (2026-12-24, `embed/a-part-is-read-by-its-feet-once`)

One reading. A stop of a piece's set is cleared by the part's own distance to
the trim, or else by the ball about the piece's middle, or else by a near run
(`clears_every_stop`), so a piece takes the cheapest that does. `StopsBy` and
`Reach::runs` are gone.

**Nothing either reading cleared is lost.** Off a plane, and beside a plane for
a curve, both read one set, and the one reading has every way to clear it that
either had. A straight stretch beside a plane was read by its own set in the
first and by its projection in the second. It is now read by its projection
alone: each foot is within the stretch's greatest carrier distance of its
point, so the projection stands off every stop by the part's distance less
that, which is what the first asked of its own set, up to rounding.

**The pieces parts take**, each part read three ways in one build:

| | parts | first / second / one | most pieces of the one |
|---|---|---|---|
| the tour's 84 bodies, rests asked | 1,902 | 1,496 none / clear / clear; 248 clear by all; 158 by none | 67 |
| `topo`'s lib rows, rests asked | 333,071 | 327,749 refused by all; 4,022 clear by all; 1,268 none / clear / clear; 18 none / refused / refused; 14 by none | 83 |
| the three elbows | 72 | all clear by the one | 49 |

No answer moves, and the only parts the first decided past 256 pieces are the
elbows' 16 at 2,047, which the one reads in 31. So the budget is the second's
256.

**After**, both forms in one build (with PR 10325's change in each; rests
asked, but in the last line):

| | two readings | one |
|---|---|---|
| elbows A, B, C, turned | 1.22, 6.71, 6.12 s | 0.87, 0.69, 0.28 s |
| their slowest rest | 0.77 s | 0.05 s |
| the drum pair's union, one order | 24.4 s | 23.3 s |
| `cutaway_above`, `cutaway_below` | 1.10, 1.29 s | 1.04, 1.23 s |
| the tour, 69 of its bodies | 172.7 s | 171.1 s |
| a prism of 200 sides, turned: 200 lines in a cap's trim | 2.9 s | 2.1 s |
| a scalloped plate, 120 arcs in the trim, turned, two runs | 32.8, 39.0 s | 34.1, 33.8 s |
| `topo`'s twenty slowest rows, no rest asked | | 0.98 to 1.02 of before |

Row: `feet_rows::an_edge_leaving_a_trim_along_the_carrier_is_read_in_growing_pieces`
counts what is asked of the face's door for an edge like the elbows': at most
150 asks, where the two readings made 550.
