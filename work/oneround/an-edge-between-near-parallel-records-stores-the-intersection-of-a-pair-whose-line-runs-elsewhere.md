---
id: an-edge-between-near-parallel-records-stores-the-intersection-of-a-pair-whose-line-runs-elsewhere
kind: issue
title: An edge between two near-parallel plane records stores Intersection of their pair, whose own line runs a unit away, certified within band
status: open
opened: 2026-12-05
priority: P1
cost: M
---

Found on 2026-12-05 by the lane building `one-record-per-set-of-faces-is-built`, measuring the walled body for PR 8351. It is on main: the base `877b48a052` (PR 7926's branch at its merge of main) builds it, and no code of PR 8330 touches it. `[simple.conditioned]`: a description must name what the edge is, and this one names a pair whose line is a unit away.

## The body

A is three solids united: a slab x in [-50, 1], y in [0, 1], z from -1 to a top leaning 0.3 eps per unit (top z = 3e-10 * x, eps 1e-9); a wall [1, 2] x [0, 1] x [-1, 1]; a level slab x in [2, 53] with its top at z = 0. B is the block [1, 2] x [0, 1] x [0, 1], the wall's top half. A minus B on the base builds: 7 faces, volume 103, tier 3 green.

## What was measured

Probe: an in-crate test on the base worktree (`boolean::q_probe::q_base`, scratch, not committed), which reads the result's edges round A1, the leaning top.

- **The edge:** edge 3v5 between A1 (record 7v1, the plane z = 3e-10 * x) and the pit's floor. The floor is merged with the level top onto record 14v1, the plane z = 0, x in [1, 53]. The edge's vertices are (1, 0, 3.0e-10) and (1, 1, 3.0e-10).
- **Its stored description:** `Intersection { pair: {7v1, 14v1}, selector: Witness(1, 0.5, 3e-10) }`. Its carrier is the line through the two vertices, at z = 3.0e-10, direction +y. Its certificate's `max_residual` is 3.0000000248e-10: the line lies on A1's plane and 3e-10 off 14v1, inside eps.
- **The pair's own line:** the two planes meet at **x = 0**, a full unit from the edge. The description names a pair whose line runs elsewhere. A reader that re-derives the edge from its description (a re-chart, a restatement, an export that writes the pair) lands at x = 0.
- **The finish gate's maximal-faces reading of (A1, floor):** `pair_continues` answers `Ok(false)`, definitely apart. `unmerged_pairs` is empty. Nothing at the finish reads the edge.

## Which door minted it

Not yet traced; that is this row's first step. What the measurement fixes:
- In A the edge at x = 1 ran between A1 and the wall's face x = 1 (record 4v1), a pair whose line is the edge.
- A minus B removes the wall above z = 0. Between A1's corner (z = 3e-10) and the floor (z = 0) it leaves a sliver of B's face x = 1, 3e-10 tall, which the result does not hold.
- So the edge was re-described as A1 against the floor when that sliver was killed or merged away. Then the result's one-record act renamed the floor's record (B's bottom, reverted) onto the level top's, 14v1, because the base glued (A11, B2).
- The renamed and the un-renamed pairs both meet at x = 0. The door that re-describes an edge across a killed in-band sliver as the intersection of its new neighbours is the candidate; trace it on main.

## Fix

Owed: a description for an edge between two near-parallel records that names where the edge is. A chart or on-pair description, or the rest locus (`crate::rest_locus`) the restatement doors use, not the pair's intersection. Or the door refuses where the pair's line does not pass through the edge's vertices within band.
