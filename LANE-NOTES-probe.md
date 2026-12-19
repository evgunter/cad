# corner-readings lane notes (scratch; round 14 start, 2026-12-19)
- Unit branch oneround/corner-readings (clean); WIP oneround/corner-readings-wip @ cbe0de43b.
- Prototype: proto-wt, base 86914329a, probe state pushed as oneround/corner-readings-probe-r14.
  Env gates: CORNER_MODE=encl SLACK2=1 CR_SEAMSTART CR_SEAM2 CR_INNER CR_NEAR; CR_LEG filters the cone test;
  CR_WALKTRACE traces walk(); CR_MUT_LUNE=<face> is the whole-turn lune mutant in sheets; CR_LUNE_PRINT makes the ball pin print-only.
- r13 findings: CR_NEAR causes the cone-top stall (an ulp strip at a line beside the window end, cut forever, runs to the budget). SEAM2 is harmless.
- Revolved-ball pin red on main (whole-turn lune windows; 2 Vacuous). Round 14: rewrite the pin (designers A/B on the fork branch).
- Probe branches to delete at the end: corner-readings-probe-*, -proto-*.
- Main repo stash@{0} = round 9 instrumentation (never commit).
