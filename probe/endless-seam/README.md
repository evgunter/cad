Review of PR 11931 at 9be71349dd7. Never merged.

- `walk/rv_rows.rs`: `rv_hunt` (drawn pairs against a truth of their own), `rv_bounds` (the window, the closest pair and the way of a found meeting across full knots), `rv_boxes` (boxes against members, `RV_KNIFE=1` at the bound), `rv_grid`, `rv_two` (two corners in the reach), `rv_one` (`RV_ID`, one draw in full). `RV_MODE`: 1 tiny loops, 2 two loops, 3 a loop whose ends lie apart, 4 a loop run backwards. `RV_SMOOTH=1`: no corner.
- `faults.diff`: faults 1 to 12 behind `RV_FAULT`. 8 (reach not widened), 9 (`apart` left out) and 12 (the jump left out of the bend) turn no row red.
- `install.sh`, `build.sh`, `cmp.sh`, `lost.py`: head and main on the same draws. The paths are the lane's own.
