---
id: a-solid-with-a-high-degree-boundary-refuses-after-38-seconds
kind: issue
title: step-import: a solid with a degree-6 boundary curve refuses for its volume, after 38 s
status: open
opened: 2026-12-23
priority: P3
cost: M
---

Found by a sweep of 101 third-party STEP files (2026-12-23, PR 9928's importer, ε 1e-9, optimised build): 47 imported and 54 refused.

- `fusion-energy/cad_to_dagmc` @ `f4707ca4f087`, `tests/curved_extrude.stp` (Open CASCADE 7.7; MIT; sha256 `4648427ac899`)

"The kernel cannot yet measure a face of this kind." The solid has four
faces. The refusal is typed, and it takes 38 s to reach.
