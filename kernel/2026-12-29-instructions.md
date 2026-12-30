# Instructions per iteration, 2026-12-29

Method: `tools/scn/count.sh`, one thread, assertions off (`onecut` by its own
line in the README).

| row | Dec 26 | Dec 28 (`a2d5a83cf52`) | main, Dec 29 (`f7219bd2f31`) | against Dec 28 |
|---|---|---|---|---|
| validate | 8,337,420 | 8,657,214 | 6,296,278 | -27% |
| extrude | 5,644,577 | 5,897,937 | 4,504,318 | -24% |
| union (two bricks) | 13,398,154 | 14,101,960 | 11,578,773 | -18% |
| revolve (washer) | 13,507,089 | 13,900,564 | 11,204,468 | -19% |
| `onecut 24` | 344,271,701 | 358,579,230 | 236,888,831 | -34% |
| `onecut 99` | 1,308,489,008 | 1,364,217,535 | 900,476,954 | -34% |
| mesh-washer | 78,754,376 | 78,789,477 | 78,723,748 | -0.1% |
| mesh-torus | 60,965,942 | 61,125,548 | 61,076,577 | -0.1% |
| mesh-plate | 192,423,042 | 192,202,311 | 191,946,139 | -0.1% |

No regression in these rows. The drop is the PERF program's, by its own log:
PRs 11331 (a finish reads each face's region once), 12135 (short Bernstein rows
held in place) and 12200 (an edge holds how its faces meet).

None of these rows has a spline wall, and that is where today's regression was:
`days/2026-12-29.md`. The nightly's own benchmark had no row for this night when
this was read.
