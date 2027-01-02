---
id: a-regular-polygon-is-seven-typed-path-steps
kind: issue
title: a profile has no regular polygon: a hexagon is a path of seven steps whose corners are typed by hand (5.7735 mm, 2.88675 mm)
status: open
opened: 2026-12-24
priority: P2
cost: M
design: true
---


Found by the daily UX drive of 2026-12-24 (a hex standoff: 10 mm across flats, 30 mm long, a 3.2 mm bore, a 0.5 mm chamfer on the top edges), driven at 1400 × 900 on main `a7ec4731b` with `crates/viewer/examples/drive.rs`. Every script starts `window 1400 900`, `click "Add"`, `click "New profile"`, `click "m"`, `click "mm"`.

## Finding

A hexagon (a nut, a standoff, a hex key's section) is a path loop:
`start at` and six `line to` steps, the last closed with the point
menu's **Start (close)**, and each corner typed by hand. Across flats
10 mm puts the corners at `(±5.7735, 0)` and `(±2.88675, ±5)` mm, which
a person has to work out first, and which can only be written exactly
as `5 mm / cos(30 deg)`, since the vocabulary has no square root (row
`the-expression-vocabulary-has-no-square-root-and-its-refusal-names-none`).
The size is then twelve typed numbers, not one variable: changing the
standoff to 8 mm across flats is twelve edits.

The verb menu offers `circle`, `split circle` (a circle cut into equal
arcs), `ellipse` and `rectangle` as whole loops, and no polygon. The
**Add** row of the profile has **Add circle loop**, **Add ellipse loop**,
**Add rectangle loop**, **Add path loop**
(`crates/viewer/src/pane/profile.rs`).

Design: whether a regular polygon is a whole-loop verb of its own (sides,
and a size read as across flats or across corners), a form of
`split circle` with straight sides, or a path generator that writes its
steps; and which size a person gives. Filed `design: true` for that.

Filed by the daily UX drive.
