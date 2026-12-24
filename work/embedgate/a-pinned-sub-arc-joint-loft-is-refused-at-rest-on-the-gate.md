---
id: a-pinned-sub-arc-joint-loft-is-refused-at-rest-on-the-gate
kind: issue
title: A loft whose joint is pinned on a sub-arc is refused at rest on the gate: CollapsedChart there, Departure once main's spline-wall certificate is in
status: closed
opened: 2026-12-20
priority: P1
cost: M
closed: 2026-12-23
refs: [a-pinned-sub-arc-joints-vertex-is-named-off-its-start-rims-first-end, a-joint-pinned-in-one-slab-only-runs-past-seventeen-minutes-on-the-gate-after-mains-merge]
---


## Finding

`sweep::all pinned_corners_build::a_pinned_sub_arc_joint_builds_as_a_pinned_corner`
(`crates/sweep/tests/pinned_corners_build.rs`, the half disc, its assert
at `:63`) is red on the gate, local runs at dev, the default ε:
- on `10d5a6fd18` (PR 9561's merge) and on the gate tip `c4175e1de3`:
  "a face's chart collapses a chart side to its vertex near a touching
  pair" (`CollapsedChart`);
- on EMBEDGATE's merge of main (PR 9689), which takes EMBED's
  spline-wall certificate (PR 9654): "no local certificate discharged two
  touching faces (Departure arm)". The certificate reads past the
  collapsed side, and a Departure pair refuses after it.

It is gate-carried and was already red at 9561: it was run on
`10d5a6fd18`, before PR 9562 (the circle cut), and refused there as on
the tip, so 9562 did not cause it. It is missing from 9561's
kernel list only because it is in the slow set (`.config/nextest.toml`),
so the slow-set job runs it and the kernel job does not.

The other pinned-corner rows went green on the merge, and
`a_joint_pinned_in_one_slab_only…` hangs: see that row. This one's
Departure pair was not read.

## Fix

Read the merge's Departure pair at the half disc's pinned joint, then
place it on the departure row that owns its shape.

**With `embedgate/area-floor-bound`** its first finding is the collapsed side's self pair, `RulingsWithinBand` ("its rulings leave it within the band of one heading"), ahead of the Departure. That pair's own reading is `a-collapsed-side-whose-rulings-part-at-second-order-has-no-certificate`; the Departure on the two-face pair is this row's. `RulingsWithinBand` is removed on `embedgate/second-order-collapse`, so on that branch the self pair no longer refuses first; what it does there is in the census of `a-collapsed-side-whose-rulings-part-at-second-order-has-no-certificate`.

## Closed (2026-12-23)

The Departure pair is the two caps `1v1 × 2v1`, which share the pinned vertex alone and are tangent there. The order-two reading at a vertex two faces share alone (`tangent_at`, `held_to_facts` in `crates/topo/src/injective.rs`; `the-pinned-joints-two-face-pair-at-its-moving-slab-spends-the-pair-budget`) certifies it, and the test builds in 2.3 s at the default ε, 1e-6 and 1e-12.
