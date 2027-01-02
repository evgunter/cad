---
id: picking-the-first-verb-leaves-no-field-with-the-keyboard
kind: issue
title: picking 'start at' for a new loop leaves no field with the keyboard, where Add step puts the cursor in the new step's first number
status: open
opened: 2026-12-24
priority: P3
cost: E
---


Found by the daily UX drive of 2026-12-24 (a hex standoff: 10 mm across flats, 30 mm long, a 3.2 mm bore, a 0.5 mm chamfer on the top edges), driven at 1400 × 900 on main `a7ec4731b` with `crates/viewer/examples/drive.rs`. Every script starts `window 1400 900`, `click "Add"`, `click "New profile"`, `click "m"`, `click "mm"`.

## Finding

`click "Add path loop"`, `click "pick a verb"`, `click "start at"`,
`focus` reads `None`. The row shows `x = 0 mm` `y = 0 mm`, and the
person has to click x before typing. **Add step** does give the new step's
first number the keyboard (`crates/viewer/src/pane/profile.rs:1867-1874`,
README: "with the cursor in its first number"), so the first corner of a
polygon takes a click that the others do not.

Filed by the daily UX drive.
