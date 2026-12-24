---
id: some-arms-of-an-assemblys-census-still-read-every-copys-own-pairs
kind: issue
title: Some arms of an assembly's census still read every copy's own pairs, and the box scalars read all of them
status: open
opened: 2026-12-24
priority: P3
cost: M
---

The gate of a `⊔` reads a part's own pairs of cells once for all the
copies of it (`crates/topo/src/census.rs`, `OwnPairs`). Two things still
grow with the copies. Both were read from the code; neither shows up as
the cost of an assembly measured so far, where a copy of the lofted
spring now adds about 3 ms to the node and a bolt about 0.3 ms.

**The arms outside `sweep_pairs`.** `OwnPairs` covers the eight sweeps
over vertex, edge and face pairs. These arms still read an arrival's own
pairs at every copy:
- `planar_face_pairs`, `curved_same_side_pairs` and
  `sweep_cross_solid_backstop` read pairs across solids, so only an
  arrival of several solids (a sub-assembly) pays;
- `sweep_conformal_patches` and `sweep_same_solid_tangent_lines` read
  curved faces of one arrival;
- `confirm_records` reads each record an arrival carries, which the gate
  has just confirmed once (`confirm_only`).

The first two hand what they find to the sweeps (`Declared::confirm`), so
passing a copy's pairs by there needs its own argument.

**The box scalars.** `finish::Parts::shared` knows two copies for one part
at `f64` alone. At `Interval` and `Sym` each arrival's own pairs are still
read, once instead of at every pass. The body that reaches a copy there
may come from a drive's store or be built again in the leaf, by the thread
schedule, so its identity is no key: the decisions counted would follow
the schedule. A key by content, or by where the recipe took the body from,
would serve.

All of it goes with the in-solid sweeps, once the at-rest gate asks the
embedding question
(`work/embed/the-census-reads-within-one-solid-the-number-the-question-reads-beside-a-shared-cell.md`).
