---
id: a-union-leaves-an-edge-unsplit-under-a-vertex-the-other-operand-touches-it-at
kind: issue
title: a union leaves a cap's edge unsplit where the other operand's vertex touches it, so the cap's loop runs through its own vertex inside that edge
status: open
opened: 2026-12-19
priority: P2
cost: M
refs: [tier3-never-checks-a-planar-loop-is-simple]
---


Found by RESTFRONT's `tier3-never-checks-a-planar-loop-is-simple`
(branch `restfront/planar-loop-simple`), whose new check 9 arm
(`topo::loop_simple`) refuses the result.

## What happens

`topo::boolean::union` of the brick `[0, 2] × [0, 1] × [0, 2]` and
`holdings_rows`' `tile_and_keel(false)` (a prism, z 0 to 2, whose keel
tip line `x = 1.5, y = 1` lies in the brick's top face `y = 1`) builds a
result whose two cap faces (z = 0 and z = 2, the brick's caps merged
with the prism's) each carry one loop that runs through the keel tip's
vertex `(1.5, 1, z)` in the middle of the brick's clipped top-cap edge
from `(2, 1, z)` to `(0.6, 1, z)` (length 1.4; the vertex at its
parameter 0.5). The keel's side edge `(1.3, 1.5, z) → (1.5, 1, z)` ends
on that edge's interior. The union cut the brick's edge where the
bridge joins it, at `(0.6, 1, z)`, and not where the keel tip touches
it.

So the cap's boundary meets itself away from a corner: by
`docs/DESIGN.md` `[topology.tiers]` ("one region per face": a face's
cycles are simple) the touch is a pinch, the edge split at the tip with
the loop passing that point at two corners (one vertex per cone,
`crate::loop_points`), which the corner arm then reads. With the new
arm the gate refuses the union (`ResultInvalid`, `LoopMeetsItself` on
both caps, naming the brick's edge and the keel's side edge); before
it, tier 3 passed it.

## Evidence

`topo::boolean::holdings_rows::a_face_parted_after_a_substitution_holds_the_tile_only_where_it_lies`
(disabled red on that branch, naming this row): `union` returns
`Err(ResultInvalid { findings: NotFinished { findings: [LoopMeetsItself
{ .. }, LoopMeetsItself { .. }] } })`.

## Acceptance

The union splits an edge of its result where a vertex of the other
operand stands on it in a shared face plane, so the touch is a pinch;
the holdings row is re-enabled and passes.
