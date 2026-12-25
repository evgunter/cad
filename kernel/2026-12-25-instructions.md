# Instructions per iteration, 2026-12-25

Method: `tools/scn/count.sh`, one thread, assertions off. Compare the next
day's main with the `f94a1e4a1cf` column.

| row | main, Dec 24 (`7db414db7e`) | main, Dec 25 (`f94a1e4a1cf`) | |
|---|---|---|---|
| validate | 8,879,029 | 8,440,904 | -4.9% |
| extrude | 5,435,705 | 5,772,957 | +6.2% |
| union (two bricks) | 15,398,099 | 14,977,954 | -2.7% |
| revolve (washer) | 13,816,794 | 13,571,577 | -1.8% |
| `onecut 24` | 436,849,949 | 374,737,351 | -14.2% |
| `onecut 99` | 1,643,916,062 | 1,428,795,617 | -13.1% |

The cuts fell with PR 10657 (a point's side is read off the faces near it). No
row passes the 10% that calls for a search.

Meshing, against Dec 24's main with that day's unit in it:

| row | triangles | Dec 24, with the unit | Dec 25 | |
|---|---|---|---|---|
| mesh-washer | 2,152 | 78.77M | 79,009,716 | +0.3% |
| mesh-torus | 4,672 | 61.12M | 61,178,737 | +0.1% |
| mesh-plate | 6,480 | 192.57M | 192,545,185 | 0.0% |

## The nightly stopwatch

Dec 25 (`977a256`) against two earlier nights on the same CPU model (EPYC
7763), µs, the last column ms:

| night | validate | extrude | union | mass properties | washer meshed at 1e-6 |
|---|---|---|---|---|---|
| Dec 13 | 1137.8 | 856.6 | 2811.2 | 45.1 | 93.4 |
| Dec 21 | 1738.2 | 1325.4 | 3663.4 | 48.3 | 108.1 |
| Dec 25 | 1035.9 | 860.2 | 2278.7 | 41.0 | 86.6 |

So the regression of Dec 20 is gone on the nightly too, and checking a solid and
joining two bricks are faster than before it.

`tools/scn` gained the `slide` field that `Extrusion::Distance` has on main
since Dec 25. A tree older than that needs the version of `src/main.rs` at
`7b5e9f4693`.
