---
id: an-unclamped-spline-surface-refuses-at-import
kind: issue
title: step-import: a spline surface with an unclamped or periodic knot vector refuses
status: open
opened: 2026-12-23
priority: P3
cost: M
---

Found by a sweep of 101 third-party STEP files (2026-12-23, PR 9928's importer, ε 1e-9, optimised build): 47 imported and 54 refused.

- `FreeCAD/FreeCAD-library` @ `abe9eaf52431`, `Generic objects/key-ring-18_9mm.step` (FreeCAD; CC-BY-3.0; sha256 `723171f957e9`)

Face surface `#41`: "expected a clamped knot vector". Knot insertion at the
domain's ends restates such a surface as a clamped one of the same shape,
to rounding.
