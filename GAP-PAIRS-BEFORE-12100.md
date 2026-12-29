# The pair draws before PR 12100, on PR 10475 (a0a6c8955c4) with this branch's probe

`RAIM=1 R_N=2500 R_SEED=<seed> CAD_TOLERANCE_EPS=<eps> <topo lib test> gap_pairs --nocapture`, from `crates/topo`.
The draws are the seed's alone, so the same command asks the same pairs. After PR 12100 every run must end `bad 0`,
with crossings still drawn. `turned` is a pair with a turned chart's reading on one side.

| eps | seed | crossing | certified | with turned | case numbers (the first 12 printed) |
|---|---|---|---|---|---|
| 1.37e-12 | 21 | 193 | 15 | 4 | 149, 167, 426t, 580t, 581, 615, 660, 1105, 1198, 1276, 1652t, 1876 |
| 1.37e-12 | 22 | 215 | 11 | 2 | 136t, 239, 271, 580, 930, 1005, 1136, 1331, 1643t, 1758, 2471 |
| 1.37e-12 | 23 | 202 | 15 | 5 | 21t, 90, 202t, 246, 506, 691, 737t, 773t, 792t, 1083, 1248, 1429 |
| 1e-6 | 21 | 150 | 11 | 1 | 149, 364, 426t, 581, 615, 660, 692, 914, 1105, 1376, 2124 |
| 1e-6 | 22 | 162 | 17 | 5 | 113, 322t, 390, 580, 930, 953t, 993, 1005, 1331, 1335, 1382, 1643t |
| 1e-6 | 23 | 151 | 20 | 5 | 189, 217, 530, 639, 691, 773t, 804t, 865, 933t, 1083, 1100t, 1248 |
| 1e-9 | 21 | 179 | 16 | 4 | 149, 364, 426t, 580t, 581, 615, 660, 692, 914, 1105, 1198, 1276 |
| 1e-9 | 22 | 193 | 21 | 7 | 136t, 271, 322t, 390, 580, 930, 993, 1005, 1095, 1136, 1222, 1331 |
| 1e-9 | 23 | 176 | 15 | 3 | 90, 189, 217, 246, 691, 773t, 804t, 1083, 1248, 1429, 1538, 1543 |

A number ending in `t` has a turned reading.
