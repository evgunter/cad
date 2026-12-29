---
id: the-boolean-reads-each-operand-in-its-own-coordinates
kind: issue
title: The boolean reads each operand in its own coordinates: a fold no longer rewrites carriers, and only cross-operand readings go through the relative motion
status: open
opened: 2026-11-16
priority: P1
cost: H
refs: [7006, a-later-finish-could-carry-facts-whose-data-is-bit-identical-to-a-finished-inputs]
---


Decision 2 of fork 274 (PR 7006, merged), built against `docs/DESIGN.md`
[placement.frame] as now worded: "An operand in another frame is read
into it through their relative placement, which moves where the operand
stands and none of its data: a reading within one operand is made in its
own coordinates, and only a reading between two goes through their
relative motion."

## What changes

- **The fold stops rewriting carriers.** Today a fold reads every other
  operand into one member's frame by moving its body:
  - `Framed::read_in` (`crates/editor-core/src/eval/framed.rs:394`)
    takes the relative map and moves the operand's body through `Held::moved`;
  - that calls `topo`'s `FinishedBody::moved_by` / `LeafBody::moved_by`
    (`crates/topo/src/finish.rs:144`, `:233`), which rewrite every carrier.
  
  The boolean reads each operand in its own coordinates instead. Only
  the readings between two operands go through their relative motion:
  sections, classification across operands, the `⊔` census.
- **Readings within one operand stay in its own coordinates.** A
  reading of a single operand (its own facts, tiers, measures) moves
  none of its data. A finished input's facts therefore stay bit-identical
  through the operation.

## Closes with it

`a-later-finish-could-carry-facts-whose-data-is-bit-identical-to-a-finished-inputs`.
An operand that is no longer rewritten keeps the data its facts were
derived on, so the later finish can carry them.

## Done when

No fold moves a body through `moved_by` to read it, cross-operand
readings take the relative motion at the reading, and a Boolean's
untouched operand keeps its facts.

## Moved to PARTFRAMES (2026-11-21)

Moved from `work/onehome/` by `git mv`, id and body unchanged (Ev, PR 7282: stage 2 split off). Its stage-1 part is done: every kernel door over two bodies takes placed operands (PRs 7088, 7099, 7206). What remains is the "Done when" above, which needs stage 2: the placed door still moves the operand up front, inside itself, so a fold still reaches `moved_by`. Built with or after `a-body-records-its-parts-in-their-frames`. Band unchanged.

## Read 2026-12-26 (nothing run)

Where does the up-front move sit now? The first bullet's site is gone:
`eval/framed.rs` has no `Framed::read_in`. The editor hands the kernel a finished
body and a motion (`Framed::placed_in`, `topo::Placed::new`), and `MemberRead::taken`
(`eval/wire.rs`) finishes each member in its own frame.
In the pair door the move is one call: `topo::Placed::taken`
(`crates/topo/src/boolean/ops.rs`), called for `a` and `b` in `boolean_placed`.
It borrows the held body where there is no motion and calls `moved` where there
is one. `boolean/nary.rs` cites the same function for its members.
So "no fold moves a body through `moved_by`" is about `Placed::taken`, and every
reader after it in `boolean_op_given` takes plain bodies in one frame.
