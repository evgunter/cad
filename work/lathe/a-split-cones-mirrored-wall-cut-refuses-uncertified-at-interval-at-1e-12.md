---
id: a-split-cones-mirrored-wall-cut-refuses-uncertified-at-interval-at-1e-12
kind: issue
title: a_split_cone_holds_through_its_wall_and_out_through_its_cap: the wall cut on the grid, Mirrored, refuses Uncertified (Departure) at Interval at ε 1e-12 where the row says it holds
status: closed
opened: 2026-12-02
closed: 2026-12-24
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

## 2026-12-09 — reads `Embedded` at 1e-12; the pin is lifted (PR 8806)

At 1e-12 the wall cut on the grid, mirrored, builds at `Interval` and
reads `Embedded`, as do all forty legs of the row (hosted probe
48481518877 on PR 8806's merge with main `d4915d8739`; the review of
PR 8806 read the same on its merge base). PR 8806 removes the
`pinned_red` wrapper: the row asserts every leg `Embedded` at every ε
row (48489045922). Not bisected; what made the leg hold is not named
here. Nothing this row owes is left once PR 8806 merges.

## Closed (2026-12-24, tracker clean-up): fixed

The row's own last note says nothing is owed once PR 8806 merges, and it has: `a_split_cone_holds_through_its_wall_and_out_through_its_cap` asserts every leg `Embedded` at every ε, with no pin.
