---
id: contact-records-are-declared-under-boolean-while-the-finished-body-at-the-root-holds-them
kind: issue
title: ContactRecords and its vocabulary are declared under boolean/ while the finished body at the crate root holds them: [topo.homes] puts them at the root
status: closed
opened: 2026-11-18
closed: 2026-12-27
pr: 9482
priority: P2
cost: M
---


Found by `embed/records` (2026-11-18), which made the finished body
hold its contact records.

## What

`ContactRecords`, `Contact`, `Cited`'s citations as records use them,
`CarryRefusal` and the carry (`carried_through`, `landings`) are
declared in `crates/topo/src/boolean/records.rs`. The finished type
(`AtRestBody`, `crates/topo/src/validate.rs`), its trait and the gate's
inputs (`Built`, `Assembled`, `Replay`, `crates/topo/src/finish.rs`)
are at the crate root and name them, as every door that carries
records does. `[topo.homes]` (`crates/topo/README.md`) puts a type the
root's own types hold at the root, not under an operation's directory.

## The pins this row carries

`scripts/gates/engine-leaves.counts`: `names-boolean` on `finish.rs`
(14), `validate.rs` (19 → 30, nine of them a test fixture) and `census/finding_solids.rs` (1) rose
with the change and cite this row; `over_base.rs` (3: its import and a dual
pair's `records` as a finished body and as a leaf) cites it from the
replay switch (PR 9610).

## Owed

Move the records vocabulary to the crate root. It is not a file move:
`records.rs` reads the engine's own items (`OperandRecords` and the
per-kind contact structs, `Cell`, `reduce::index`, the census's record
confirm), so the cut between what a record is and how the Boolean
carries one in has to be drawn first. The pins fall to what the root
legitimately names once it is.

## 2026-12-07 — the coincidence rows key `Cell` too

Folded in from `heldrecords/spell-parting` (PR 8687), whose type split
pays a rise of this row's kind on `coincidence.rs`
(`scripts/gates/engine-leaves.counts`, `names-boolean` 14 → 15, cited
here). `crates/topo/src/coincidence.rs` reads `Cell` and `Operand`
through `crate::boolean` for `RowCell::Input`, `RowCell::face`/`edge`
and `Coincidence::face_pair`, and now for `OwnRow = Coincidence<Cell>`
(the census's and a sweep's rows about a body's own cells) and its
constructor `OwnRow::of_faces`. Moving `Cell` to the root, as Owed
already names, takes these too; `Operand`, which `RowCell` names, goes
with it.

## 2026-12-27 — the records are at the root

From CIW's privacy plan. `Contact`, `ContactKind`, `ContactRecords`,
`CarryRefusal` and the carry (`landings`) are in `contact_records.rs`; `Cell` is
in `cell.rs`. The cut fell at one function: `ContactRecords::carried`, which
makes an operand's records of a body's, stays beside `OperandRecords` in the
Boolean. `Operand` is in `operand.rs`. `OperandRecords` stays
the Boolean's: no root module names it. Nothing is left of this row.
