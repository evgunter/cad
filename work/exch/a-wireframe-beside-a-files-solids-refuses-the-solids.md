---
id: a-wireframe-beside-a-files-solids-refuses-the-solids
kind: issue
title: step-import: an EDGE_BASED_WIREFRAME_MODEL beside a file's solids refuses the whole file
status: open
opened: 2026-12-23
priority: P3
cost: E
---

Found by a sweep of 101 third-party STEP files (2026-12-23, PR 9928's importer, ε 1e-9, optimised build): 47 imported and 54 refused.

- `partcad/partcad` @ `803b9f7166f8`, `tests/partcad/unit/data/step_repair/cadmpeg.step` (cadmpeg; Apache-2.0; sha256 `bdcdb22483b5`)

`#963`. The solids could be read and the wireframe reported as left out.
Open CASCADE's reader crashes on this file, so it gives no second opinion.
