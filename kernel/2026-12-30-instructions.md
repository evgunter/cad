# Instructions per iteration, 2026-12-30

Method: `tools/scn/count.sh`, one thread, assertions off (`onecut` by its own
line in the README).

| row | Dec 28 (`a2d5a83cf52`) | Dec 29 (`f7219bd2f31`) | main, Dec 30 (`2c3afab539c`) | against Dec 29 | with `speed/a-cover-is-shared-not-copied` |
|---|---|---|---|---|---|
| validate | 8,657,214 | 6,296,278 | 6,439,900 | +2.3% | 6,451,443 |
| extrude | 5,897,937 | 4,504,318 | 4,546,489 | +0.9% | 4,549,058 |
| union (two bricks) | 14,101,960 | 11,578,773 | 11,682,350 | +0.9% | 11,677,255 |
| revolve (washer) | 13,900,564 | 11,204,468 | 11,368,170 | +1.5% | 11,371,350 |
| `onecut 24` | 358,579,230 | 236,888,831 | 298,463,113 | **+26%** | 263,747,451 |
| `onecut 99` | 1,364,217,535 | 900,476,954 | 1,145,906,447 | **+27%** | 1,010,892,860 |
| mesh-washer | 78,789,477 | 78,723,748 | 78,725,915 | 0.0% | |
| mesh-torus | 61,125,548 | 61,076,577 | 61,013,579 | -0.1% | |
| mesh-plate | 192,202,311 | 191,946,139 | 192,679,882 | +0.4% | |

`onecut` is a regression, and its cause is PR 12113, which gives each pair of a
cut the pair's own covers. The fix takes 11.6% and 11.8% off it, about half of
what was lost: `days/2026-12-30.md`.

## The nightly's criterion rows

ms or µs as the nightly prints them, five rows in its own order. The CPU changes
from night to night, so **these can't be compared with each other**; they are
kept to show it.

| night | commit | CPU | rows |
|---|---|---|---|
| Dec 28 | `2d867c8` | EPYC 9V74 | 893.2 / 742.9 / 1867.8 / 31.7 / 72.6 |
| Dec 29 | `ea04d42` | EPYC 9V45 | 694.4 / 488.9 / 1362.1 / 25.4 / 55.6 |
| Dec 30 | `e530b13` | Xeon 6973P-C | 713.8 / 529.0 / 1562.5 / 32.2 / 66.3 |
