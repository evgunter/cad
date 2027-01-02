---
id: a-profile-programs-walks-and-role-tables-each-list-the-same-arguments
kind: issue
title: The walks over a profile program's arguments, and its role tables, each list them again
status: open
opened: 2027-01-02
priority: P3
---

## Finding

One table says which arguments a step has and at which roles
(`crates/editor-core/src/program.rs`, the `*_roles!` macros). Beside it
stand `try_map_slots` of `LoopEntry`, `LoopProgram`, `ProgramStep`,
`ProgramArcData`, `ProgramTarget`, `ProgramDirectedTarget` and
`ProgramDirection`, which rebuild the same values field by field and repeat
which argument is the arrival's, and the bit comparisons (`loop_bit_eq` and
its parts), which pair them once more. A test compares the walks' orders,
so a disagreement is caught, but a new argument is written in each.

`rows`, `rows_mut`, `args` and `args_mut` are already one table read four
ways. Deriving the rest was not tried: a map changes the slot's type, so it
cannot be written over the exclusive walk as it stands.
