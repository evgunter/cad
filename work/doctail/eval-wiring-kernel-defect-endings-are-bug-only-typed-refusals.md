---
id: eval-wiring-kernel-defect-endings-are-bug-only-typed-refusals
kind: issue
title: editor-core: NodeErrorKind::MissingSlot is still raised typed at four eval/wire.rs slot readers, for a state only a kernel bug reaches
status: open
opened: 2026-10-20
parent: a-typed-kernel-defect-ending-may-launder-a-bug-d2-forbids
priority: P3
cost: E
---

A child of the census in `work/encl/a-typed-kernel-defect-ending-may-launder-a-bug-d2-forbids.md`, which says why a typed `KERNEL_DEFECT_ENDING` is wrong in either D2 class.

## What is left (2026-12-24)

Of the seven sites this row was filed over, one variant remains:
`NodeErrorKind::MissingSlot` (`crates/editor-core/src/eval/mod.rs`). A slot
absent from a node's evaluated values means `slots::eval_slots` and
`Node::slots` disagree with the reader, which no input reaches (D9
`[failure.taxonomy]` row 4). Every other reader goes through `eval/wire.rs`'s
`#[track_caller]` `declared`, which panics with that reason. Four still raise
the typed arm, all in `eval/wire.rs`:

- `need_scalar` and `need_angle`, read by the loft's station moves;
- `instance_of`;
- `member_of`.

The other sites are gone: `ProfileAnchor`, `VerbArity` and `PiecesFault` went
earlier, and no code in `crates/editor-core/src` names `NullScaffold`.

## Repair

Read the four through `declared` and delete `MissingSlot` with its `Display`
arm, `NodeErrorClass::MissingSlot` and its witness (`eval/class.rs`,
`eval/class/witnesses.rs`), pncad-py's `missing_slot` tag (`tags.rs`,
`tests.rs`, `py/path.rs`), the viewer's arms (`nodes.rs`, `recourse.rs`), and
the `display_contract` and `refusal_concision_chains` rows.

A draft of this was started and handed back unpushed on 2026-11-02.

## Merged from `missing-slot-stays-typed-on-the-held-placement-datum-and-pattern-readers` (2026-12-24, tracker clean-up)

The four readers above are that row's. One rider: the two `while` walks that
unwind a flip (`crates/editor-core/src/mate.rs` and `mate/value.rs`,
`odd_flips`) cite nothing for why they are finite. Cite
`Doc::expansion_fault`, which refuses every definition cycle.
