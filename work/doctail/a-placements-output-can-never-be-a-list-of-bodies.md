---
id: a-placements-output-can-never-be-a-list-of-bodies
kind: issue
title: A placement's port still has a kind read off its source, though no placement can read a family whole
status: open
opened: 2026-12-24
priority: P4
cost: E
---

`PortKind::Placed` (`crates/editor-core/src/node.rs`) says that a `Place`
defines a `Bodies` where its source is one, and `Doc::signature_of`
(`crates/editor-core/src/doc.rs`) resolves it. No door lets that happen:

- A placement's source seat admits one `Body` (`OperandSlot::kind`,
  `Source`), and a family read whole there is refused by kind, found
  `Bodies` (`Doc::read_fault`, and `Doc::family_read_faults` on every
  edit). `named_source.rs` and `source_readers.rs` pin it.
- A variable's own kind is `Bodies` only as such an output, so no first
  one can be made. A family is a `Body` its binder yields.

So the arm is dead, and so is every reader's case for a variable whose
kind is `Bodies` (`SlotKind::Placeable`'s, `Doc::holds_body`'s, the
viewer's kind matches). Its doc comments teach a plural placement, which
DESIGN `[repetition]` rules out.

**Done when** a placement's port is a `Body` and `PortKind` goes.

Found while building
`work/doors/a-combine-of-a-world-copied-familys-member-leaves-the-copy-drawing-it.md`,
whose *A plural placement, found beside it* asked for the refusal: it is
there already.
