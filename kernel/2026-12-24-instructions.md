# Instructions per iteration, 2026-12-24

Method: `tools/scn/count.sh`, one thread, assertions off. Compare the next
day's main with the `7db414db7e` column of the first table and, for meshing,
with the second.

## Main

| row | with both of Dec 23's units | main, Dec 24 18:50Z (`7db414db7e`) | |
|---|---|---|---|
| validate | 8,196,877 | 8,879,029 | +8.3% |
| extrude | 6,766,292 | 5,435,705 | -19.7% |
| union (two bricks) | 18,720,130 | 15,398,099 | -17.7% |
| revolve (washer) | 13,217,245 | 13,816,794 | +4.5% |
| `onecut 24` | 493,314,879 | 436,849,949 | -11.4% |
| `onecut 99` | 2,287,769,910 | 1,643,916,062 | -28.1% |

The rise in `validate` is PR 10548's: its author counted 8.889M there, and it
buys the fall in the cuts. The falls are other people's merges. No step passes
the 10% that calls for a search.

## Meshing: three new rows

`mesh-washer` (chord bound 1e-4), `mesh-torus` (1e-3) and `mesh-plate` (the
plate with 49 holes, 1e-2). Building the body is left out by the subtraction
that `count.sh` does between two iteration counts.

| row | triangles | main (`7db414db7e`) |
|---|---|---|
| mesh-washer | 2,152 | 96,904,195 |
| mesh-torus | 4,672 | 71,798,351 |
| mesh-plate | 6,480 | 244,042,062 |

### Why these: the nightly's meshing rows have slowed since mid November

The nightly stopwatch reads the washer at 1e-4 at 2.2 ms in November and 3.8
to 4.0 ms now, and the torus at 1e-3 at 1.8 and 2.4 ms. The triangle counts are
the same. Built on this box at three dates (4 cores, ms):

| | Nov 22 (`787aed5f3c`) | Dec 16 (`065417abc3`) | Dec 24 (`7db414db7e`) |
|---|---|---|---|
| washer, 1 thread | about 7.2 | about 6.9 | 6.6 to 7.5 |
| washer, 4 threads | 3.5 to 3.9 | 4.9 to 5.8 | 5.1 to 6.1 |
| torus, 1 thread | 4.1 | 5.3 | 4.6 to 5.1 |

On one thread the washer has not slowed. On four it has, because the work that
only the calling thread does went from 5.4M to 27.5M instructions a call: the
chord's lens (12.4M), the census before faces are joined (10.9M) and the
join's own check (3.0M), all newer than November.

42% of the washer row is the triangulation library's exact in-circle test,
which clears 18 KB on each call. That is third-party code and was left.

## The day's unit: `perf/mesh-serial-passes`

Read on main `15dcfae8ff`, before and after. Instructions a call, one thread:

| row | main | with it | |
|---|---|---|---|
| mesh-washer | 97.00M | 78.77M | -18.8% |
| mesh-torus | 71.90M | 61.12M | -15.0% |
| mesh-plate | 244.15M | 192.57M | -21.1% |

By part, on the older base `a7896e1c6a` (washer / torus / plate, millions):

| | washer | torus | plate |
|---|---|---|---|
| base | 97.0 | 72.0 | 244.3 |
| a grid point is sorted once | 96.2 | 62.1 | 242.4 |
| and the join counts sides in sorted runs | 84.9 | 61.1 | 205.8 |
| and the chord's lens reads runs of points | 78.8 | 61.0 | 192.7 |

Time in ms, the median of 11 interleaved runs, on this box:

| row | threads | main | with it | |
|---|---|---|---|---|
| washer | 1 | 6.266 | 4.901 | -21.8% |
| washer | 2 | 4.400 | 3.084 | -29.9% |
| washer | 4 | 4.145 | 2.869 | -30.8% |
| torus | 1 | 4.223 | 3.391 | -19.7% |
| torus | 2 | 2.398 | 1.941 | -19.1% |
| torus | 4 | 2.423 | 1.938 | -20.0% |
| plate | 1 | 16.621 | 12.900 | -22.4% |
| plate | 2 | 14.874 | 11.304 | -24.0% |
| plate | 4 | 14.869 | 11.376 | -23.5% |

Every mesh byte and every logged decision is the same as main's over 1,206
lines of digests, at one and four threads.

Tried and dropped: reading the lens of each face in parallel. At four threads
the washer gained 9% and the plate 5%, but a coarse washer went from 0.224 to
0.328 ms and a box from 0.147 to 0.221 ms.
