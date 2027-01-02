---
id: a-path-sweep-refuses-a-chain-out-of-one-plane
kind: issue
title: A path sweep refuses a chain of lines and arcs that leaves one plane, though each of its walls is exact
status: open
opened: 2026-12-27
priority: P2
cost: M
---


`path_sweep` (`crates/sweep/src/path_sweep.rs`) refuses a chain of lines
and arcs that leaves one plane, as `NotPlanar`. A bent tube or a run of pipe
is such a chain as often as not. Every wall of it is exact all the same: a
line leg extrudes, and an arc leg revolves about its own axis, which is what
carrying a section along an arc without turning about it does. Read, not
tried: the construction works slab by slab from the ring that the last slab
left, and takes each turn's axis as it comes, so what assumes one plane is
the check and the document's `Path` (DESIGN `[variables.kinds]`, "a planar
open chain").

## Done when

A tube with two bends in planes at right angles builds from `path_sweep`, at
the volume of its section times the path's length, with its walls tangent at
each joint. The document's `Path` is a step of its own.
