---
id: a-stub-coped-to-a-main-pipe-of-its-own-radius-refuses-every-boolean-with-it
kind: issue
title: A branch pipe coped to a main pipe of its own radius refuses every Boolean with it, at the point where their two ellipses cross
status: open
opened: 2026-12-30
priority: P0
cost: H
---


The main pipe is a rod of radius 1 along `y`; the branch is a rod of radius 1
along `z`, less the main pipe: a coped stub. The walls' section is two ellipses
that cross at `x = ±1`, so each of those points is a node, and the stub has its
sharp corner there. `A ∪ B` in both orders, `main ∖ stub` and `main ∩ stub` all
refuse, at ε 1e-9, 1e-6 and 1.37e-12:

- **a stub on one side**: `NodeUnbuilt` with `CurvedNeighbour`;
- **a branch through and through**: `NodeUnbuilt` with `TwoVertices`.

It is one answer with PR 12196 at `492d36b8011` and main at `5a55901dc9d`. Main
with PR 12363 at `15682d91c75`, and without 12196, gives it too at 1e-9 and
1e-6. The same two pipes united before the cope build, at the volume of the two
parts' sum.

A branch of another radius has no node. Its union refused at `GermFrame` and
builds with PR 12196: `crates/sweep/tests/a_coped_branch_pipe_joins_its_main_pipe.rs`.

## Where it stops

`vtxfac::read_site` (`crates/topo/src/boolean/vtxfac.rs`) reads the star of an
operand's vertex at a node, and takes a face there that is one of the operand's
walls at that node, or a plane. Printed at the refusal, the face it will not take
is the cope: a face of the stub on the main pipe's own cylinder. So this is no
third surface at the node: it is the other wall's surface, had by both solids.

`node::claims` refuses the branch through and through before any star is read:
above and below, the stub's two pieces each have a vertex at the one point, and
a node holds one site of each operand.

`CurvedNeighbour` and `TwoVertices` are two of the four refusals that
`work/tang/four-node-refusals-no-row-reaches.md` says no row reaches. These
poses reach them.

**Done when** both poses build in both orders at the sum of the two volumes, at
the three ε, and the two others answer the main pipe and nothing.
