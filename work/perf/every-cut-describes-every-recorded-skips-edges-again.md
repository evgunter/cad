---
id: every-cut-describes-every-recorded-skips-edges-again
kind: issue
title: every cut describes the edges of every curved run it leaves unmerged again, and reads the whole cap for each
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

| | 24 | 99 | 199 | last exponent |
|---|---:|---:|---:|---:|
| `describe_minted_edges` | 74M | 369M | 952M | 1.36 |
| of it, reading faces for the wedge's reach (`WedgeReach::face`) | 9M | 110M | 418M | 1.91 |

The second line grows with the square: `describe_edges` and
`Body::certify_edge_spec` each build a reader for one edge
(`wedge_reach`), and a rim's reader walks the whole cap.

## Two answers

1. Describe an edge again only where something it was described from
   changed: a skipped run that both operands' bodies already carried
   unmerged keeps its descriptions. `describe_edges` already leaves a
   smooth edge whose description is not stale. This removes both terms,
   and is the carry that the chain-of-cuts row asks for.
2. Read each face's vertices once for the whole list. A restated edge
   changes no vertex, so the reading stays true across the list; the
   body is borrowed mutably between the reads, so the reading has to be
   held apart from it. This removes the square alone.
