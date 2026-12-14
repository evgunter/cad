---
id: a-new-circle-loop-lands-on-the-last-one
kind: issue
title: Add circle loop puts every new circle at the box centre with r = 12.5 mm, so the second overlaps the first and fails the profile
status: closed
opened: 2026-12-11
priority: P1
cost: M
closed: 2026-12-14
pr: 9033
branch: ux/editing
---

## Finding

Driven: plate, then four times `Add circle loop` and set radius, x, y.

- Each new circle lands at the bounding-box centre (0,0), r = 12.5 mm in
  metres, ignoring the `hole_r` variable and mm values just used: exactly
  on the previous circle if it has not been moved yet.
- With two there: "does not validate: profile is not simple: overlap
  between loop 3 segment 0 and loop 4 segment 0"; the plate disappears.

Breaks "never not valid where it is put". Four holes took ~30 commands;
there is no sketch-level pattern or mirror (Pattern and Mirror act on
bodies). Site: `crates/viewer/src/drafts.rs:2105` (`template_steps`),
whose doc already concedes the box centre is not always inside every
loop. Wanted: place a new loop where it is valid (inside the outline,
clear of the other loops), sized from what the author has typed.
