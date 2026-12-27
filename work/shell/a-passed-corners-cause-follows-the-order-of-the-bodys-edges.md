---
id: a-passed-corners-cause-follows-the-order-of-the-bodys-edges
kind: issue
title: Which face an offset names where several edges' corners pass follows the order of the body's edges
status: open
opened: 2026-12-26
priority: P3
cost: E
---

`replace_face::corners_in_order` (`crates/topo/src/replace_face.rs`) refuses at
the first edge whose corners pass, and `pass_cause` answers for that edge alone.
Where several pass, which is first follows the order of the body's edges, and
that follows how the body was built. So two ways of writing one body refuse in
two sentences, each of them true.

**The pose**: `verbs_shell`'s lipped block, `lipped_block(0.1, 0.3, 0.2)`, shelled
at 0.1. Four edges of the lip pass:

| edge | `cause` |
|---|---|
| the two along the lip's top, at its two ends | `Unnamed`: the top and the end both run out |
| the two along its foot, at its two ends | `UsedUp`, the end, 0.0707 m across |

Over the 32 ways of writing it (which operand first, and which corner each
sketch starts at), main at 3dffda8e3f says `Unnamed` in 28 and names the end in
4. With PR 11156, which joins a union's segments in another order, it is 20 and
12. The body is the same, and so is what each edge says.

A user is told that a named face is left no width, or only that corners pass, by
nothing they can see. The named one says more.

**Done when** the edges that pass are all asked and the refusal is the one that
names a face where any does, so that its sentence is the body's own.
