---
id: every-loop-of-one-shape-is-numbered-zero-in-the-picture
kind: issue
title: in the viewport every circle and rectangle of a profile is labelled 0, where the pane says loop 0 to loop 4
status: closed
opened: 2026-12-23
priority: P3
cost: E
branch: ux/path-steps
closed: 2026-12-23
pr: 10080
---


## Finding

Driven at 1280×800 on main `0561d22df` (exploratory drive 3), from a fresh start each time, and replayed with the same result on `4e28e7d0e`.

A profile with a rectangle and four circles draws five labels in the
picture, and all five read `0`. They are step numbers, and each of these
loops has one step. The pane beside them says `loop 0` to `loop 4`, so
the number reads as the loop's and as wrong. Finding which row is which
hole means hovering its numbers, which light the circle.

```text
window 1280 800
click "Add"
click "New profile"
settle
click "Add rectangle loop"
click "Add circle loop"
settle
picture zeros.png
```

## What would close it

A label that says the loop where a profile has more than one, or no label
on a loop of one step.

## Closed (2026-12-23)

PR 10080. Where a profile has several loops, each has its name in the picture, placed where it covers no other label.
