---
id: main-red-an-at-rest-row-calls-a-numeric-target-door-in-src
kind: issue
title: Main red (slow set): the at-rest check's row calls an offset certifier with a tolerance of its own, inside src
status: open
opened: 2026-12-24
priority: P2
cost: E
---

`crates/topo/tests/shell_tolerance_chain.rs`,
`no_production_file_reaches_the_numeric_target_routines`, fails at the
default ε at `8bf97e794e` (`shell/held-face` with main's `51e4a234fb` in it;
the branch changes neither file). It reads every file under a `src/` and
names `crates/topo/src/validate.rs`, where the in-crate test module
`offset_fit_door_rows` calls `certify_offset_over_at(` at line 22865. No
production code calls it.

The call came with `99821d4ffe` (PR 10241). The row is in the slow set, so
an ordinary gate does not run it.

The row's needle does not know a test module from production code. Either
the test takes another door or moves under `tests/`, or the census reads
past test modules.

Done when the row passes on main.

**It names a second file since** (2026-12-27, main at `bc19e36a7bc` with four PRs of other files merged in):
`crates/geom-brep/src/curve_face/line_patch/region_rows.rs`. That is a test module too.
