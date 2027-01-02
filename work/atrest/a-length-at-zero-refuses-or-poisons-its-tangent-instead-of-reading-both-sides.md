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

- 2026-12-26 (CURVE, `a-duals-plain-constant-reads-every-slot-and-its-readers-select-by-tangent`):
  half of the first bullet is closed. `reach_from_axis` selects on the value,
  so at a dual a point that moves across the axis reads the plain build's
  offset. Its tangent is not real in the slots that move the point, and is
  the radius's own in every other. No dual refuses here. What is left is the
  reading from both sides, and `AtTheAxis` at `Sym`, which still refuses at a
  zero that is no literal. The row that this one asks for replaces the NaN
  pinned by `crates/topo/src/link/round_rows.rs`
  (`the_dual_lane_at_the_axis_reads_the_radius_and_no_rate_of_a_point_moved_across`).
