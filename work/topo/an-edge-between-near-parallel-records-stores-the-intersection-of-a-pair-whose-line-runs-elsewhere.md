---
id: an-edge-between-near-parallel-records-stores-the-intersection-of-a-pair-whose-line-runs-elsewhere
kind: issue
title: An edge between two near-parallel plane records stores Intersection of their pair, whose own line runs a unit away, certified within band
status: open
opened: 2026-12-11
priority: P1
cost: M
---

Found by ONEROUND on 2026-12-05 (PR 8330's walled body) and measured on `origin/main` at `c87e3da600` on 2026-12-11. It is the same, byte for byte, on `877b48a052`, before main's `[topo.one-record]` landed. `[simple.conditioned]`: a description names what the edge is, and this one names a pair whose line is a unit away.

## The body

- **A:** three solids united:
  - a slab x in [-50, 1], y in [0, 1], z from -1 to a top leaning 0.3 eps per unit (z = 3e-10 * x at eps 1e-9);
  - a wall [1, 2] x [0, 1] x [-1, 1];
  - a level slab x in [2, 53] with its top at z = 0.
- **B:** the block [1, 2] x [0, 1] x [0, 1], the wall's top half.
- **A minus B** builds: 7 faces, volume 103, tier 3 green.

## What is measured

- **Edge 3v5:** between the leaning top (record 7v1, the plane z = 3e-10 * x) and the pit's floor, merged with the level top onto record 14v1 (z = 0, x in [1, 53]). Its vertices are (1, 0, 3.0e-10) and (1, 1, 3.0e-10).
- **Its stored description:** `Intersection { pair: {7v1, 14v1}, selector: Witness(1, 0.5, 3e-10) }`. Its carrier is the line through the two vertices; its certificate's `max_residual` is 3.0000000248e-10, inside eps.
- **The pair's own line runs at x = 0, a full unit from the edge.** A reader that re-derives the edge from its description (a re-chart, a restatement, an export writing the pair) lands at x = 0.
- **The finish's maximal-faces reading of the two faces:** `pair_continues` is `Ok(false)`, definitely apart, so nothing at the finish reads the edge.

Pinned by `two_long_tops_beside_a_wall::the_cut_floors_edge_stores_the_pair_of_two_near_parallel_records` (topo), which names this row and goes red when the description changes.

## Which door minted it

**Not yet traced; that is this row's first step.**
- In A, the edge at x = 1 ran between the leaning top and the wall's face x = 1, a pair whose line is the edge.
- A minus B leaves a sliver of B's face x = 1, 3e-10 tall, between the top's corner and the floor, which the result does not hold.
- So the edge was re-described as the top against the floor where that sliver went; the floor's record then became the level top's in the output merge.
- The door that re-describes an edge across a vanished in-band sliver as the intersection of its new neighbours is the candidate.

## Fix

Owed: a description for an edge between two near-parallel records that names where the edge is (its rest locus, or a chart or on-pair description), not the pair's intersection; or the door refuses where the pair's line does not pass through the edge's vertices within band.

## 2026-12-24: the certificate asks no angle of two planes

A line in two planes is certified by lying in both within ε, at any angle
(`crates/geom-brep/README.md`, C2). So two planes within ε of each other over
the whole edge pass with any line that lies in both, and not only at an angle
in the band as here. What this row asks for, a description that names the
curve that the edge is, is unchanged and not met by the certificate.
