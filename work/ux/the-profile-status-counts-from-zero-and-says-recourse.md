---
id: the-profile-status-counts-from-zero-and-says-recourse
kind: issue
title: the profile editor's lines count loops and steps from zero ('unfinished at the end of loop 0', 'stops after step 0'), say 'Recourse:', and write '1 loop(s)'
status: open
opened: 2026-12-24
priority: P2
cost: E
---


Found by the daily UX drive of 2026-12-24 (a hex standoff: 10 mm across flats, 30 mm long, a 3.2 mm bore, a 0.5 mm chamfer on the top edges), driven at 1400 × 900 on main `a7ec4731b` with `crates/viewer/examples/drive.rs`. Every script starts `window 1400 900`, `click "Add"`, `click "New profile"`, `click "m"`, `click "mm"`.

## Finding

Making the hexagon's path loop (`click "Add path loop"`, `start at`,
then **Add step** six times) the Properties pane says:

- `status unfinished at the end of loop 0`, and 'profile loop 0 has no
  steps yet. Recourse: start with "start at", …'
- 'profile loop 0 is not closed yet: it stops after step 0, "start at".
  Recourse: end the last step at "Start (close)"'
- `1 loop(s), drawn in the viewport`, then `2 loop(s), …`
  (`crates/viewer/src/pane/profile.rs:1141`)

Loops and steps are counted from zero in words (the rows' handles and the
numbers drawn on the picture also start at 0), "Recourse:" is a label
from the kernel's error type (`editor-core::sentence::Recourse`), and
"loop(s)" is the plural left to the reader. The profile's own lines
should say "loop 1", "after its first step", and "1 loop" / "2 loops",
or name the loop by its name ("loop 2: 0" on the picture).
`crates/viewer/src/app/drive.rs:1980` and `editor-core`'s
`outline_held.rs` test pin the present words.

Filed by the daily UX drive.
