---
id: main-red-short-arcs-at-a-crescents-tip-builds-at-1e-12-where-it-pins-a-pierce
kind: issue
title: main is red at eps 1e-12: short_arcs_at_a_crescents_tip's 'both, s = 1e-4' union builds a sound body where the row pins CurvedPierceUnsupported, with no mesh edge along the run
status: open
opened: 2026-12-02
priority: P2
cost: M
---

Found by SPLICE's `splice/stretch-reading` (PR 8039). It reproduces with
that PR's geom-brep and topo sources reverted to its merge base with main,
so it is main's. The row is in the slow set, so the PR gate does not run
it.

## What

`sweep`'s
`a_closed_conic_in_the_partners_face::short_arcs_at_a_crescents_tip` at
`CAD_TOLERANCE_EPS=1e-12`:

    assertion `left == right` failed: both, s = 1e-4: A ∪ B: Ok("a body")
      left: None   (the row pins Tip::Pierce at 1e-12)

On the PR's branch, both orders of that union build `OK SOUND t2=true
t3p=true cert=true operand=true`, at the closed-form volume
`v = 2.267035376`, one shell. But no mesh edge along the tip's run is
used four times (`united_at_the_run`'s pinch check reads 0), where the
row's built cells at ε 1e-9 have one. The row "no vertex at the tip,
s = 1e-4" also builds at 1e-12 where it pins a pierce.

## Owed

Whether the 1e-12 body's run is held as two coincident edges (a sound
alternative) or is missing. Then either re-pin those cells as built,
with the run's shape the row reads, or fix the run.

## 2026-12-07 — at s = 1e-4 there is no run at 1e-12 (SPLICE, `splice/sense-free-coplanar-overlap`)

Measured on that branch, where the row fails as on main (same assertion; main's 1e-12 probe at `798b30e38` agrees). The cuts either side of the tip, the boss's at azimuth `±1e-4` and the hole's at `±3e-4`, are one point to first order but `0.15·s² − 0.45·s² ≈ 3e-9` apart in `x` at second order, far past the 1e-12 band. So at 1e-12 the short arcs do not lie on each other: the rims only touch at the tip, and the union has no run to pinch. The built `A ∪ B` is `OK SOUND` at `v = 2.267035376` with every mesh edge used twice, windings balanced, which is the shape a point touch gives. At 1e-6 and 1e-9 the same cuts lie within the band and the run is real. This reads as the 1e-12 cell owing a re-pin to built-with-no-run, rather than a missing run. Not re-pinned there: the row is GREEN's.


## 2026-12-13 — evidence from PR 9083 (BOXFINISH line-pair)

On that PR's head (probe run 49075024030, ε 1e-12) this row is red at a
different case than on main: main's first miss is `both, s = 1e-4`
(`A ∪ B: Ok("a body")`, probe run 49076582836 on `origin/main`), the
PR's is `both, s = 1e-6` (`A ∪ B` escalates at
`Coincidence(CornerCrossing, Moot)`, margin `1.2e-12` against the band
`(1e-12, 1e-11)`), with `s = 1e-4` reading as pinned there. The PR reads
a line's recorded director and length in the sweep's line carriers and
walls; whoever re-pins this row reads both cases after it lands.

## 2026-12-24: main's first miss is the other case now

On main at `20a8b9a515`, ε 1e-12, the row fails first at `both, s = 1e-6`: `A ∪ B`
escalates at `Coincidence(CornerCrossing, Moot)`, `FanRead::Parallel`, margin
`1.2e-12`, where it pins `Sectors`. PR 9083, whose reading that was, has landed. The
cells at `s = 1e-4` were not reached.
