---
id: the-cell-a-row-keys-is-declared-under-boolean
kind: issue
title: boolean::Cell, the cell every coincidence row and contact record keys, is declared in the boolean engine while the root's rows name it
status: open
opened: 2026-12-07
priority: P3
cost: M
---


Found by `heldrecords/spell-parting`, paying a rise of
`scripts/gates/engine-leaves.counts`'s `names-boolean` pin on
`coincidence.rs` (14 → 15).

## What

`crates/topo/src/boolean/mod.rs` declares `Cell` (and `Operand`), the
keys every coincidence row and contact record holds, inside the boolean
engine. The root's coincidence module reads them through it
(`crates/topo/src/coincidence.rs`: `use crate::boolean::{Cell, Operand}`,
`RowCell::Input`, `RowCell::face`/`edge`, `Coincidence::face_pair`), and
so do the census, the finish and every reader of records. Since
`heldrecords/spell-parting` a body's row about its own cells is
`OwnRow = Coincidence<Cell>` (the at-rest census's, a sweep's smooth
join), whose alias and its constructor `OwnRow::of_faces` name `Cell`
once more each: `Cell` is the root's vocabulary, keyed in a body's arena,
not a reading the engine hosts.

## Done when

`Cell` (with `Operand`, which `RowCell` names) is declared at the crate
root or below (`[topo.homes]`, `crates/topo/README.md`), the boolean
engine reads it from there, and the `names-boolean` lines this row
pays fall with it.
