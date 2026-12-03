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

## On main `81470fda78` (8049's sphere corner merged)

- `tour-merged-{before,after}.txt`: before = `TMP_PR8050` (main's refusal of a corner of a stops
  row), after = this head. Every `WALK` line identical, 82 of 85 hold, no stops corner read.
- `sphere/`: 8049's reviewer list (`sphere-tests.txt`, 462 `sweep::all` tests), door on, 300 s
  cap, 3 at a time, at `5c45672d85`. Crosses 8 asks at both. No verdict moved in any ask both
  sides reached (`sphere_face_flips` draws its seed per run). 36 tests read a stops corner; the
  hull-outside refusal fired in 10 (fixed at `5aa5173894`, the cell widened to `O`'s end).
- `sphere2/`: the 36 and every test that differed (`rerun2.txt`, 44), at `5aa5173894`, before and
  after run as pairs, 400 s cap: no verdict moved, the hull and guard never fire. Under the door
  some cost more (the door's own walk certifies more cells before the same refusal); without the
  door (`notimes.sh`) the four that crossed the cap cost the same before and after: 30/30 s,
  76/76 s, 134/130 s, 71/72 s.
- `sphere3/`: the same 44 at `199c6e2d95` (main `6d15c45ca1`, 8052 and #8075 merged): no verdict
  moved, no Crosses among them, the hull and guard never fire, 36 read a stops corner. Three
  cross the 400 s cap under the door alone (the lofted wall, the two seam-region doors).
