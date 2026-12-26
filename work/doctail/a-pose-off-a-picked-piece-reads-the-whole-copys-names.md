---
id: a-pose-off-a-picked-piece-reads-the-whole-copys-names
kind: issue
title: A pose read off a picked piece takes its face by the whole copy's name, where a feature on the same pick takes the piece's own
status: open
opened: 2026-12-24
priority: P2
cost: M
---

Found by the draft's property test (PR 10322), over a pick of one piece of
a copied `⊔`. With `P` the pick, `cap` the piece's own name for its base,
and `From(cap)` the `⊔`'s name for it:

- a selection of `P` read by a feature (`Node::draft`'s walls) resolves
  the piece's own names, and refuses `From(..)` as vanished;
- a plane on a selection of `P` (`PoseDef::Plane`) resolves `From(cap)`,
  and refuses `cap` as vanished.

So one body read is spelled in two ways, by who reads it, and an author
who takes a name off the piece cannot put a plane on it. A feature's seat
is read through `reads_projected` (`crates/editor-core/src/eval/wire.rs`),
which narrows the value to the piece. `eval_posed` reaches `select_one`
with the reads as they are, so the table is the whole copy's.

The coincidence walk takes either spelling
(`crates/editor-core/src/coincide.rs`, `walk`).

**Done when** both take one spelling.
