---
id: no-row-has-a-crossing-close-inside-both-faces-of-a-routed-pair
kind: issue
title: No row has a routed pair's crossing close inside both faces, away from every edge of both: a routed pair certified unasked when neither cell holds a boundary leaves every row green
status: open
opened: 2026-12-06
priority: P3
cost: M
---



## Finding (embed/wedge-clears review, 2026-12-06)

In `Bound::pair` (`crates/topo/src/clearance.rs`), a routed pair is
discharged by the strip or by the certificate on its own cells. The
reviewer's mutant y1 certifies a routed pair unasked when neither cell
holds any boundary of its face (`Local` with no edge and no vertex).
Under it every row stays green and no crossing reads `Embedded`: every
crossing row refuses at a cell that holds a boundary edge.

For two planes, a crossing cannot close inside both faces: the line
where they cross runs out to a boundary of one of them. For curved
faces it can. One face can bulge through the other away from every edge
of both, so the crossing is a closed curve inside both.

**The row wanted.** A curved body with a routed pair (two faces sharing
an edge), one face bulging through the other away from every edge of
both. It should read never `Embedded`, and be red under y1. It is a
slow row if it is slow.

**Tried.** Nothing within the fix pass's timebox. The hand-built
polyhedra in `tongue_rows` are planes only. A curved body needs a door
that builds it, or Euler ops with described curved faces, as the sweep
crate's fixtures do.
