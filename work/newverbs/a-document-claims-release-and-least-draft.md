---
id: a-document-claims-release-and-least-draft
kind: unit
title: A document claims that a body releases along a pull, and that faces have a least draft
status: parked
opened: 2026-12-26
priority: P1
cost: H
parent: a-mould-draft-cannot-be-applied
blocked_on: [a-body-is-certified-to-release-along-a-pull-direction]
---


DR6 of `docs/DRAFT-DESIGN.md` (Ev, PR 11373): two new claims beside the
clearance (`crates/editor-core/src/measure.rs`, `Claim`), in the document,
in Python and in the viewer's assertion tool. Nobody who has not claimed
them is told anything.

- The pull is the read that `Node::Draft.pull` takes, and the asked angle
  a slot, so one variable can serve the draft and both claims.
- The verdicts are the kernel's at the bound, and no node holds a value.
- A failed release shows its line and its two faces, a failed draft its
  face and the point of least lean. One not decided never reads as passed.
- No allowance for a height of upright wall: Ev would model friction
  before that (`docs/LONGTERM-IDEAS.md`, I1).
