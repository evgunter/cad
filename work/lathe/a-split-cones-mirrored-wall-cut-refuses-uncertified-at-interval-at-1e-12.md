---
id: a-split-cones-mirrored-wall-cut-refuses-uncertified-at-interval-at-1e-12
kind: issue
title: a_split_cone_holds_through_its_wall_and_out_through_its_cap: the wall cut on the grid, Mirrored, refuses Uncertified (Departure) at Interval at ε 1e-12 where the row says it holds
status: open
opened: 2026-12-02
priority: P2
cost: E
---

Moved here from GREEN's main-red row
(`main-red-three-embedding-suite-rows-at-1e-6-and-1e-12-on-2f92f7ad`,
closed by PR 8085). EMBED's merge lane found it on 11-30.

## Measured

At `CAD_TOLERANCE_EPS=1e-12`, `sweep`'s
`self_intersection_proves_injectivity::a_split_cone_holds_through_its_wall_and_out_through_its_cap`
(slow set) fails. Probe run 47049820759, main `d21a7a0eb7`:

> the wall cut on the grid Mirrored at Interval: embedded: Refused(Uncertified { a: FaceKey(1v3), b: FaceKey(6v1), shared: Edge(EdgeKey(7v3)), arm: Departure })

The row says that cut holds at `Interval`. The default ε and 1e-6 pass.

## Cause: suspect, not bisected

Green at 1e-12 in the 11-26 nightly (45761344079, `cb4ff30253`). The
11-27 to 11-29 nightlies have no reading of the shard that runs it.
EMBED's row names LATHE's rewrite of this test when a full revolve's
wall became one band (`f2ca310fd0` to `8fcac91dd9`, in PR 7414,
`8b164f8e9c`, merged after that nightly). PR 7414 is the suspect. It
was not bisected, to save CI.

## Held

Since PR 8085 the row is `test_utils::pinned_red::row` at 1e-12 on that
refusal.

## Owed

Say whether the one-band wall's mirrored cut should certify at
`Interval` at 1e-12. Then fix it, or re-state the row per ε, and lift
the pin. P2: red only at 1e-12.
