---
id: a-long-profile-scrolls-its-loop-and-extrude-buttons-out-of-view
kind: issue
title: after a seven-step path the Properties pane is scrolled to its foot, so Add circle loop, Extrude and Delete are out of view with nothing to say they are above
status: open
opened: 2026-12-24
priority: P3
cost: M
design: true
---


Found by the daily UX drive of 2026-12-24 (a hex standoff: 10 mm across flats, 30 mm long, a 3.2 mm bore, a 0.5 mm chamfer on the top edges), driven at 1400 × 900 on main `a7ec4731b` with `crates/viewer/examples/drive.rs`. Every script starts `window 1400 900`, `click "Add"`, `click "New profile"`, `click "m"`, `click "mm"`.

## Finding

The Properties pane sits under the graph strip (y 329–840 at 1400 × 900).
Once the hexagon's seven steps are written and the last is closed with
**Start (close)**, the pane is scrolled to its foot to keep the new row in
view (`row.scroll_to_me`, `crates/viewer/src/pane/profile.rs:1868`):
the visible rows are steps 2–6 and **Clear**. The profile's name,
**Delete**, **Extrude**, **Revolve…** and the **Add circle loop** row are
above, with nothing that says so; `click "Add circle loop"` fails with
"not on screen" until `scroll 1100 450 400`. The next thing a person
does with a closed outline (add the bore, extrude it) is out of view.

Design: whether the profile's actions stay pinned above its scrolling
rows, are repeated under the last loop, or the pane scrolls back once the
loop closes.

Filed by the daily UX drive.
