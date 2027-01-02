---
id: a-straight-arcs-wall-is-turned-by-a-lean-of-nothing
kind: issue
title: A straight extrusion's arc walls are turned by a lean of nothing, which costs the symbolic tier theorems
status: closed
opened: 2026-12-26
closed: 2026-12-28
pr: 11884
priority: P2
cost: E
---


Every arc's wall of an extrusion is built by `Surface::swept_from_circle`
(`crates/geom/src/surfaces/elliptic.rs`), a straight extrusion's too. It reads
the form (`geom::CylinderForm::Round`), turns the frame by the lean and takes the
mean of the two semi-axes for the radius. At a lean of zero the values are the
arc's own bit for bit, and at a symbol they are larger expressions of it.

Measured on `sym_9_retry_interval` at the merge of `lathe/quotient-degree`
(6af5b81b12) into `lathe/boolean-elliptic-wall`, ε 1e-9:

- the pad's leaf at 64 terms proves 1578 theorems where 6af5b81b12 pins 1593.
  It certifies either way;
- the bracket's leaf freezes 12 forms at 4096 terms and not 4, and proves as
  many theorems.

That the turn is the cause is read off the code and not bisected.

**A shortcut on the lean's value is wrong.** `plain_constant() == Some(0.0)` was
tried: every zero is plain at `f64` and the pad's is not at a symbol, so the
box's record parts from the nominal's and the leaf refuses. The fact has to
come from the structure: the document knows an extrusion straight by
construction (`crates/editor-core/src/eval/slots.rs`), and `Extrusion` has no
way to say so.

## Closed

The course of an extrusion says whether it leans (`lean: Option<…>`,
`crates/sweep/src/extrude.rs`), and a straight one's arcs are built with no turn.
With PR 10976 merged onto main at 143a3f8b82d, ε 1e-9, the pad's leaf proves 1610
theorems and the bracket's freezes 4 forms, as main's own do.
