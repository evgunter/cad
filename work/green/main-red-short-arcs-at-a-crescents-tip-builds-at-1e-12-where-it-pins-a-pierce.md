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
