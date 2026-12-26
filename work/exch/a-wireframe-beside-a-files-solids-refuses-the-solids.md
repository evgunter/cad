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

**A second file, in another form** (PR 10508, 2026-12-24):
`bschwind/opencascade-rs` @ `3b6d77be7bf5`,
`crates/viewer/models/nist_ftc_06.step` (US-Gov public domain; sha256
`b87afb7f25ad`). Beside its one `MANIFOLD_SOLID_BREP` it holds a
`GEOMETRIC_CURVE_SET` (`#2148`) of 97 `TRIMMED_CURVE`s, and refuses at the
first, `#2051`. A reader for `TRIMMED_CURVE` would not be enough:
`resolve_shape` also refuses a solid and a curve set in one file.

Whether curves beside a solid may be passed over with a report is the open
question of `a-shape-aspects-own-representation-refuses-the-solids`, which
recommends one unit for both rows. In `nist_ftc_06` the wireframe (`#2048`)
is tied to the part's own representation by a
`SHAPE_REPRESENTATION_RELATIONSHIP` (`#2154`), and dimensions and datum
targets cite its curves.
