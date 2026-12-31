# Instructions per iteration, 2026-12-31

Method: `tools/scn/count.sh`, one thread, assertions off (`onecut` by its own
line in the README).

| row | Dec 29 (`f7219bd2f31`) | Dec 30 (`2c3afab539c`) | main, Dec 31 (`e0e44c742c0`) | against Dec 30 |
|---|---|---|---|---|
| validate | 6,296,278 | 6,439,900 | 6,457,910 | +0.3% |
| extrude | 4,504,318 | 4,546,489 | 4,531,135 | -0.3% |
| union (two bricks) | 11,578,773 | 11,682,350 | 11,657,578 | -0.2% |
| revolve (washer) | 11,204,468 | 11,368,170 | 11,366,529 | 0.0% |
| `onecut 24` | 236,888,831 | 298,463,113 | 263,797,194 | **-11.6%** |
| `onecut 99` | 900,476,954 | 1,145,906,447 | 1,009,218,145 | **-11.9%** |
| mesh-washer | 78,723,748 | 78,725,915 | 78,475,164 | -0.3% |
| mesh-torus | 61,076,577 | 61,013,579 | 60,896,633 | -0.2% |
| mesh-plate | 191,946,139 | 192,679,882 | 192,239,057 | -0.2% |

No regression. The hole cuts' gain is PR 12397, and they are still 11% above
Dec 29.
