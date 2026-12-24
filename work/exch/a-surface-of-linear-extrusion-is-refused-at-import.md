---
id: a-surface-of-linear-extrusion-is-refused-at-import
kind: issue
title: step-import: a SURFACE_OF_LINEAR_EXTRUSION of a line or a spline is refused
status: open
opened: 2026-12-23
priority: P2
cost: M
refs: [a-surface-of-revolution-is-refused-at-import]
---

Found by a sweep of 101 third-party STEP files (2026-12-23, PR 9928's importer, ε 1e-9, optimised build): 47 imported and 54 refused.

- `FrameworkComputer/Framework-Desktop` @ `75ee2c4395f3`, `Tiles/FRAMEWORK_DESKTOP_BLANK_TILE.stp` (CREO PARAMETRIC BY PTC INC, 2022484; CC-BY-4.0; sha256 `1bafe66041fa`)

Creo writes an extruded wall this way (`#4616`). Along a circle or an ellipse the
surface is a cylinder, round or elliptic, and imports
(`Surface::swept_from_conic`). What is left is a line, whose surface is a
plane, and a spline, whose surface is an exact ruled spline. Its sibling is
`a-surface-of-revolution-is-refused-at-import`.

The file is committed as
`crates/step-import/tests/fixtures/wild/framework/FRAMEWORK_DESKTOP_BLANK_TILE.stp`,
pinned to this refusal.

**A second file** (PR 10508, 2026-12-24): `FreeCAD/FreeCAD` @
`984d1a33846a`, `data/examples/Schenkel.stp` (CATIA V5; CC-BY-SA-4.0; sha256
`69df4cb83831`) refuses at `#3438`. It holds four `SURFACE_OF_REVOLUTION`s
too, so it needs `a-surface-of-revolution-is-refused-at-import` as well.
