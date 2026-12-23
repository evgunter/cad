---
id: a-booleans-box-searches-record-the-pairs-they-read-clear
kind: issue
title: The boolean's, the separation's and the glue door's box searches keep a record of every pair they read clear, so a wide leaf can part on them
status: open
opened: 2026-12-23
priority: P2
cost: M
---

Left out of the unit that closes
`a-leaf-that-decides-everything-is-refused-parted-on-a-candidate-list-its-halves-agree-on`,
which keeps no record of a pair the at-rest census, the flush pass or
check 9 reads clear (`geom_core::k_stats::read_candidate`).

**The same shape elsewhere (read, not measured).** Each of these reads the
pairs its boxes hand on, and a wider leaf's boxes hand on more:

- `crates/topo/src/boolean/reduce.rs`, `REDUCE_EDGE_FACES`: the boolean's
  edges against the other operand's faces;
- `crates/topo/src/boolean/glue.rs`, `GLUE_PAIRS` and `SECTION_PAIRS`: the
  face pairs read for glue and for their sections;
- `crates/topo/src/boolean/mod.rs`, `NODE_PAIRS`, and
  `crates/topo/src/boolean/point_touch.rs`, `PAIRS`;
- `crates/topo/src/separation.rs`, `PLACED_FACES` and `SOLID_FACES`;
- `crates/sweep/src/blend/reach.rs`, `STRIP_FACES`.

**Why they are not one edit with the census's.** The census decides what
stands in a finished body, so a clear pair says nothing more. These steer
what is built. A pair that adds nothing to the answer may still have
filled a table that a later step reads, and a reading kept for later must
not lose its record (`read_candidate`'s doc says what a caller owes).

**The census's own case of that** is `backstop_instance_containment`
(`crates/topo/src/census.rs`): a pair of solids whose vertices are probed
keeps its record even when it reads clear, since a container's side at
infinity is read once, on the record of the first pair that asks.

**First step.** Count the leaves of the box-lane suites that part with more
decisions than the witness and none missing, by the pass that took them.
