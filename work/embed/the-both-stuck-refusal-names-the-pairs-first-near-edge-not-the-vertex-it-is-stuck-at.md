---
id: the-both-stuck-refusal-names-the-pairs-first-near-edge-not-the-vertex-it-is-stuck-at
kind: issue
title: The both-stuck refusal names the pair's first near edge where the common stuck vertex is the cell it is about
status: open
opened: 2026-12-01
priority: P3
cost: E
---


## Finding

From EMBED's lane `embed/stuck-typing` (2026-12-01).

`departure` in `crates/topo/src/injective.rs` refuses a pair both of
whose parts are stuck at a common point (`stuck_together`) with
`EngineRefusal::Uncertified { shared, arm: Departure }`, where `shared`
is `near.cell(..)`: the pair's FIRST near edge by `named_cell`'s rule,
else its first near vertex. Since `Unpresented::Structural` carries
where a part is stuck (`Stuck`), the refusal knows the cell it is
about: the vertex both parts are stuck at, or the near edge both are
stuck along. It still names the first near edge.

Measured on the suite's split cone (`CAP_CUT` in
`crates/sweep/tests/self_intersection_proves_injectivity.rs`): the wall
is stuck at three vertices and the cut cap at one of them (`4v3`); the
refusal names an edge of the pair, and a reader of it has to re-derive
which end of that edge no reading reads.

## What it costs

Nothing in a verdict. A refusal that names an edge where one vertex of
it is unread sends whoever builds the missing reading to the edge.

## What is needed

`stuck_together` to answer the common cell (the vertex, or the edge),
and the refusal to name it. Rows that assert `shared` move with it:
`two_spikes_at_one_vertex_are_refused_without_a_split` already expects
a vertex; the body rows that read `SharedCell::Edge(e)` on a both-stuck
refusal are to be re-read one by one, since the edge they name may be
the right cell for another reason.

Kept out of `embed/stuck-typing` by the orchestrator's answer to its
design note (choice c): that unit changes when the pair is refused, not
what the refusal says.
