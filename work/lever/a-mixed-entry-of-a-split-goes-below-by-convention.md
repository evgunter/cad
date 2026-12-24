---
id: a-mixed-entry-of-a-split-goes-below-by-convention
kind: issue
title: split rule (b): an edge on the plane between neighbours on two sides goes Below with nothing read
status: open
opened: 2026-12-24
priority: P4
cost: E
---

Found by the second review of PR 10639, 2026-12-24.

`apply_rule_b` (`crates/topo/src/splitting/rules.rs`) sends an entry on the
plane whose neighbours about the vertex lie on two sides to `Below`, with
nothing read. The module doc calls it a free convention, since either side
yields manifold results, and `rule_b_mixed_context_goes_below` pins it.
`[topo.split-face]` (`crates/topo/README.md`) lists the acts of a split at a
vertex and does not name this one.

**Nothing reads the answer as a decision.** Each use of the classes after
rule (b) asks which entries are Above, to place the null edges
(`splitting/insert.rs` `cuts` and `moved`, `splitting/mod.rs`). No margin
and no record says that the edge was found below the plane.

**What is left** is the clause: it should say that such an entry is on the
section and takes a side only to place the null edge.
