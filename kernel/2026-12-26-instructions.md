# Instructions per iteration, 2026-12-26

Method: `tools/scn/count.sh`, one thread, assertions off. Compare the next
day's main with the last column if the unit has merged, and with `0fba6315d2c`
if it has not. Main moved to rustc 1.97.1 on Dec 25, so a small step between the
first two columns can be the compiler's.

| row | main, Dec 25 (`f94a1e4a1cf`) | main, Dec 26 (`0fba6315d2c`) | | with the unit | |
|---|---|---|---|---|---|
| validate | 8,440,904 | 8,584,510 | +1.7% | 8,337,420 | -2.9% |
| extrude | 5,772,957 | 5,641,782 | -2.3% | 5,644,577 | 0.0% |
| union (two bricks) | 14,977,954 | 13,397,472 | -10.6% | 13,398,154 | 0.0% |
| revolve (washer) | 13,571,577 | 13,875,984 | +2.2% | 13,507,089 | -2.7% |
| `onecut 24` | 374,737,351 | 360,542,495 | -3.8% | 344,271,701 | -4.5% |
| `onecut 99` | 1,428,795,617 | 1,371,556,919 | -4.0% | 1,308,489,008 | -4.6% |
| mesh-washer | 79,009,716 | 78,949,168 | -0.1% | 78,754,376 | -0.2% |
| mesh-torus | 61,178,737 | 61,267,367 | +0.1% | 60,965,942 | -0.5% |
| mesh-plate | 192,545,185 | 192,423,042 | -0.1% | not taken | |

No row passes the 10% that calls for a search.

## Where the instructions are (main, Dec 26)

- `geom_brep::contact::contact_held`, which reads how two faces meet along an
  edge, is 41% of `validate`, 50% of `revolve` and 40% of `onecut 99`. About a
  third of that is the allocator, for the short coefficient rows of `Bern`.
  PERF has the row
  (`an-edge-asks-three-times-how-its-faces-meet-and-holds-no-answer`, P0), so
  this session leaves it alone.
- `topo::validate::plus_v_by_sign` is 26% of `validate` and 18% of `onecut 99`.
- `<f64 as Real>::sin_cos` was 6.7% of `validate`, 6.3% of `revolve` and 10.9%
  of `onecut 99`: two reductions of one angle. That is the day's unit.
- **An artifact to know:** `robust::incircleadapt` shows as 32% of
  `mesh-washer`. It clears large arrays with `rep stosb`, which callgrind counts
  once a byte and a processor does not. Read such a `memset` with a stopwatch.

## Meshing round shapes since November

The note of Dec 24 no longer holds. The nightly on one CPU model (EPYC 7763),
Nov 18 against Dec 25, µs:

| row | Nov 18 | Dec 25 |
|---|---|---|
| torus at 1e-3 | 3,322.9 | 2,842.3 |
| torus at 1e-4 | 37,965 | 27,485.9 |
| washer at 1e-4 | 4,190.6 | 4,361.5 |
| washer at 1e-6 | 235,336 | 86,619 |
| extrude | 676 | 860 |
| validate | 972 | 1,036 |

`extrude` is what is left above November.
