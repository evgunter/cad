---
id: a-delete-refuses-where-a-slot-could-read-a-member
kind: issue
title: Deleting a feature on one member is refused where a split or a mirror reads it, because no edit writes a member into that seat
status: open
opened: 2026-12-24
priority: P2
cost: M
---

Found by the unit on `a-combine-of-a-world-copied-familys-member-leaves-the-copy-drawing-it` (PR 10573).

A fillet of `xs[1]`, one member of a family, is read by a split, a mirror or a cut's target. Deleting the fillet should hand that reader `xs[1]` (`crates/editor-core/REFERENCES.md`, DM6). It is refused instead, with `SpliceFault::MemberAtSeat` (`crates/editor-core/src/continuation.rs`, `hand`), and nothing is deleted. The message names the reader and says to delete or re-point it first.

The seat itself can read a member: `Node::Split`'s `target`, `Node::Mirror`'s `body` and `Node::Subtract`'s `from` are each a `BodyRead`, which holds indices, and the insert door writes one there. Only the edit is missing. `DocEdit::SetParam` with `SlotValue::Read` takes an `Operand`, which has no indices, so it writes a whole read. An edit that writes a body read at a seat, indices and all, would let the delete go through. The product slot (`MemberAtProduct`) is another matter: it reads a whole body by design.

Before the unit such a delete took the split away with the fillet. The refusal was kept because a loud refusal is better than losing the reader.
