---
id: the-profile-editor-reads-as-code
kind: issue
title: the profile editor shows each step as three rows of identifiers and unlabelled controls
status: open
opened: 2026-12-10
priority: P1
cost: M
design: true
---

## Finding

Ev: some things are "representable but very unergonomic to make". The
path loop editor (`crates/viewer/src/pane/profile.rs`) for a 4-step
square fills the rest of the pane:

```
0 [×][⬆][⬇][+] [at        ▾]
[x = 0] [y = 0] [m ▾]
range [x] [y]  name [x] [y]
1 [×][⬆][⬇][+] [line_to   ▾]
[point ▾] [x = 0.01] [y = 0] [m ▾]
range [x] [y]  name [x] [y]
...
```

- The verbs are the API's identifiers: `at`, `line_to`,
  `continue_to`, `arc_to`, `tangent_arc_to`, `arc_onto`, `far_end_to`,
  … (eleven-plus, in the menu with no description beside them).
- Every step has a `range x y name x y` row, which reads as noise
  until you know it means "give this coordinate a range / a variable
  name".
- The row controls are glyphs with tooltips only; the leading `0`,
  `1`, … are step numbers that nothing in the viewport echoes.
- A unit picker per row.

## Direction

Words people use ("start at", "line to", "arc to", "fillet corner"),
one row per step, the range/name doors behind the field (a right-click
or a small affordance on the field itself), step numbers drawn at the
vertices in the viewport, and one unit picker for the loop. Longer
term, drawing a path by clicking in the viewport. The parked vseam row
on repeated loops is adjacent.
