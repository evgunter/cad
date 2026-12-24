---
id: every-cut-describes-every-recorded-skips-edges-again
kind: issue
title: every cut describes the edges of every curved run it leaves unmerged again
status: open
opened: 2026-12-24
priority: P1
cost: M
refs: [a-chain-of-cuts-re-checks-the-whole-body-at-every-cut]
---


Counted in instructions (callgrind, one thread, assertions off) on
`perf/cut-quadratics`, in the plate scenario of
`a-chain-of-cuts-re-checks-the-whole-body-at-every-cut`: one more hole
through a plate that already has 24, 99 or 199.

## The finding

A hole's wall is two half cylinders, which the merge leaves unmerged and
records as skipped, since gluing them would close the cylinder's period.
`describe_worklist` (`crates/topo/src/boolean/ops.rs`) puts every edge of
every skipped run on the list of edges to describe, and
`describe_edges` describes each again. So a cut describes the edges of
every hole already there, which it did not move: 804 `restate_edge`
calls for one cut at 199 holes.

| `describe_minted_edges` | 24 | 99 | 199 | last exponent |
|---|---:|---:|---:|---:|
| each edge walking its two faces' boundaries | 74M | 367M | 946M | 1.35 |
| each boundary walked once a pass | 66M | 260M | 537M | 1.04 |

The walks were 416M of the 946M and grew with the square. A pass now
holds what it has walked (`wedge_reach::Describing`), so what is left is
in proportion to the holes already there. It is still 14% of the cut, for
edges that the cut did not touch.

## What to do

Describe an edge again only where something it was described from
changed: a skipped run that both operands' bodies already carried
unmerged keeps its descriptions. `describe_edges` already leaves a
smooth edge whose description is not stale. This is the carry that the
chain-of-cuts row asks for.
