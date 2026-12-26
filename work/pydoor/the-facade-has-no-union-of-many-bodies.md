---
id: the-facade-has-no-union-of-many-bodies
kind: issue
title: pncad offers no kernel union of more than two bodies, so scenes fold
status: open
opened: 2026-12-26
priority: P3
cost: E
---


Found by the DEMOS audits of 2026-12-26 (read-only: from the code and the tests' names, nothing was run). `topo::nary_boolean` exists, a document has `Node::Union`, and `pncad` names neither for a kernel caller. `demos/tour/src`'s `bool_bodies.rs` (four legs), `projectbox.rs` (six vents, four bosses, four bores) and `twopeg.rs` fold pair by pair.
