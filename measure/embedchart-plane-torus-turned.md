# EMBEDCHART plane-torus-turned: measure (MEASUREMENT ONLY, never merges)

Tree: `embedchart/square-run-poses-measure` (census door `TMP_GATE`, ask
labels, posed census `tmp_srp_posed_census`) + main `b6f1de857` +
`embedchart/plane-torus-turned`. Switch: `TMP_ONE_GRAPH` = main's single
graph (before); default = both graphs (after). Dev opt-level 1 for the
sweep binary; tour walk release.

| | before | after |
|---|---|---|
| census door, fat bar (265) | 191 / 74 | 191 / 74, every ask and every receipt count identical |
| census door, tie bar (10) | 7 / 3 | 7 / 3, identical |
| posed census (90) | 42 / 48 | 42 / 48, every ask identical; discharged 158 861 → 158 853 |
| tour walk | 82 / 85 | 82 / 85, every WALK line identical |

Walk embed time (sum of TIME lines): before 51.4 s and 59.4 s, after 60.7 s
and 59.5 s (two runs in opposite orders): no cost moved beyond noise.
Per-ask files in `measure/plane-torus-turned/`. Trace probes: `TMP_GT`,
`TMP_GT_TRACE`, `TMP_GT_BOTH` on `embedchart/plane-torus-turned-measure`.
