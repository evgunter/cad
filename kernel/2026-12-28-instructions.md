# Instructions per iteration, 2026-12-28

Method: `tools/scn/count.sh`, one thread, assertions off (`onecut` by its own
line in the README). `tools/scn/src/main.rs` follows two renames in the kernel's
interface since Dec 26; what it runs is the same.

| row | Dec 26, with the unit since merged as PR 11477 | main, Dec 28 (`a2d5a83cf52`) | |
|---|---|---|---|
| validate | 8,337,420 | 8,657,214 | +3.8% |
| extrude | 5,644,577 | 5,897,937 | +4.5% |
| union (two bricks) | 13,398,154 | 14,101,960 | +5.3% |
| revolve (washer) | 13,507,089 | 13,900,564 | +2.9% |
| `onecut 24` | 344,271,701 | 358,579,230 | +4.2% |
| `onecut 99` | 1,308,489,008 | 1,364,217,535 | +4.3% |
| mesh-washer | 78,754,376 | 78,789,477 | 0.0% |
| mesh-torus | 60,965,942 | 61,125,548 | +0.3% |
| mesh-plate | 192,423,042 (without the unit) | 192,202,311 | -0.1% |

No row passes the 10% that calls for a search. Every row but the meshing ones
moved the same way by 3 to 5% in two days, though, and nobody has looked for
one cause. If the next reading adds as much again, compare it with Dec 26 and
not with this one.

## The nightly's own benchmark

µs, and ms for the tessellation at 1e-6:

| night | main | CPU | validate | extrude | union | mass props | tess 1e-6 |
|---|---|---|---|---|---|---|---|
| 12-23 | | EPYC 9V74 | 984.9 | 891.3 | 2,651.5 | 31.3 | 88.9 |
| 12-26 | `8ac85a2` | EPYC 9V74 | 876.9 | 722.2 | 1,810.7 | 33.0 | 72.4 |
| 12-27 | `654cfd5` | Xeon 6975P-C | 796.8 | 599.3 | 1,814.8 | 28.3 | 68.5 |
| 12-28 | `2d867c8` | EPYC 9V74 | 893.2 | 742.9 | 1,867.8 | 31.7 | 72.6 |

On the EPYC 9V74, Dec 28 is 2 to 3% above Dec 26 and well under Dec 23.
