---
id: an-assembly-graph-that-branches-at-every-level-is-unrolled-without-bound
kind: issue
title: step-import: every path of a file's assembly graph is unrolled with no bound, so a file of about a hundred records asks for 2^30 instances and exhausts memory
status: closed
opened: 2026-12-25
closed: 2026-12-26
pr: 11366
priority: P2
cost: E
---


Found by inspection in a code-quality scan; not run.

## What

`chains` (`crates/step-import/src/entities.rs`) lists every path from a
component's placement up to a representation nothing places, and
`resolve_instances` makes one `SolidInstance` per path and solid. A
representation placed twice into its holder doubles the paths, which is
right: each path is an instance. But the count is a product over the
levels, and nothing bounds it. The only refusal in the walk is the
cycle's, and this graph has no cycle.

So the file chooses how much memory the reader asks for, which
`Resolver::knot_vector`'s doc rules out for a knot vector ("would let the
file choose this reader's allocation size"). Running out of memory aborts
the process, so a host cannot catch it, and a file is user input.

## The input that shows it

One solid in representation `R0`; representations `R1` to `R30`, each
holding one placement; and two relationships with a transform from each
`R(k)` to `R(k+1)`. That is 60 relationships and 2^30 paths, each a
`Vec` of 30 indices, before any solid is built. Three relationships a
level reach the same count in 19 levels.

The walk also clones the whole path at every branch and scans it for the
cycle at every step, so a path costs the square of its depth.

## What would close it

Count the paths before listing them. The graph is acyclic once the cycle
check passes, so the paths from each representation to the top are a
checked sum over its outgoing edges, memoized, in time linear in the
relationships. Refuse typed past a bound, naming the relationship, with a
row on the graph above.

What the bound is needs a decision. Every instance is built and gated as
a body of its own, so a bound far below what memory holds costs no file
that could have finished importing.

- 2026-12-26 — Closed by PR 11366: the copies, and the placements composed to make them, are counted, each representation once, before a path is walked, and past `ASSEMBLY_COPIES` or `ASSEMBLY_STEPS` the file refuses as `StepImportError::AssemblySpent`. Each bound's size and its reason are beside it. The walk no longer copies its path at each branch.
