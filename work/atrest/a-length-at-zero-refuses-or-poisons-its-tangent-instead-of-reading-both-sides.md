---
id: a-length-at-zero-refuses-or-poisons-its-tangent-instead-of-reading-both-sides
kind: issue
title: A length at exactly zero refuses (AtTheAxis) or poisons its tangent instead of reading both sides
status: open
opened: 2026-12-10
priority: P2
cost: M
---


A follow-on of `an-f64-dual-tangent-carries-left-and-right-slopes` (DESIGN `[scalars]`, ratified on #8890). A length at exactly zero has a corner, and today's code meets it in two ways. Neither is the two-sided reading the ratified clause asks for.

- **`Round::reach_from_axis`** (`crates/topo/src/link.rs:4465`) returns `Err(AtTheAxis)` when a point moved by the scalar lies exactly on a round carrier's axis or centre (`link.rs:4356`). `Germ::offset` (`:4451`) passes that refusal up, so a `gap` at a tangent-carrying scalar refuses where the `f64` reading has a value. ERROR-DESIGN E9 says no tangent state refuses: a tangent may degrade, but the measure still reads.
- **A ray's distance at zero** goes through `norm`, that is `sqrt` at 0, and so carries a NaN tangent (the stackup doc's "`sqrt` at exactly zero poisons its tangent"). At a contact tie that NaN degrades the tie's side (`Link::lowest_on`).

## Done when

A length at exactly zero is its own operation, reading (−‖left‖, ‖right‖) once tangents carry two lanes. `reach_from_axis` reads instead of refusing, and `AtTheAxis` goes. A row moves a point across a pin's axis through `Gap` and asserts both sides.

- 2026-12-23 (BOXFINISH, PR 9853's review; read from the code, not driven):
  the refusal parts the lanes at a point that does not move, too.
  `reach_from_axis` tells a still point by `plain_constant`, which at `f64`
  is any value reading `0.0` and at `Sym` only the literal zero's node
  (`crates/geom-core/src/sym.rs`). So a point computed onto the axis reads a
  length of zero at `f64` and refuses `AtTheAxis` at `Sym`, at any width of
  box, zero included. Reading instead of refusing closes it.
