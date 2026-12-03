# embedchart/fold-back fix pass: census and mutants

MEASUREMENT ONLY, never merged. This branch: the fix pass head `31fa0bd45f` + the census
door (`TMP_GATE`, from `9fd785f5ed`) + `TMP_BEFORE` (the PR's reviewed head's clip at the
vertex's column alone, and no `stops` guard on the fall-through) + `TMP_RPE` (each stops
corner the fold-back's arm reads). Dev profile, `CARGO_PROFILE_DEV_OPT_LEVEL=1`, f64, each
test alone, binary run directly.

- `embedchart-fold-back-fix/{before,after}-*.txt`: the two cavity witnesses and the three
  body rows. Every `TMPGATE` verdict identical before and after; `TMPGUARD` (the guard
  refusing) and `TMPHULL` (the hull outside the cleared columns) never print.
- `embedchart-fold-back-fix/mutants/`: the mutant script, its runner, and the summary over
  the `injective::` rows (333 at the head).
