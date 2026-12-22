---
id: the-tilted-rk-probe-slab-a-billionth-over-k-eps-refuses-at-its-caps-in-band-where-it-expects-to-extrude
kind: issue
title: The tilted RK probe's slab, a billionth over Kε thick, refuses BandGap at its caps on the gate where the probe expects the extrude to pass
status: open
opened: 2026-12-15
priority: P1
cost: E
refs: [a-slabs-two-caps-k-eps-apart-sharing-nothing-spend-the-pair-budget-in-the-distance-walk]
---


## Finding

From `embedwalk/slab-caps` (the share-nothing bracket), measured on
`embedgate/gate` `9cc11090d2` with the bracket carried onto it
(`embedwalk/slab-caps-probe-gate2`, MEASUREMENT ONLY, run 49662947567,
default ε).

`sweep` `review_blend_k_rk_probes::a_tilted_sketch_plane_moves_nothing`
(`crates/sweep/tests/review_blend_k_rk_probes.rs:182`) extrudes
`rect(plane, 2, f·K·ε)` by `w = u·(1 − 10⁻⁹)·ε + n·K·ε/(1 − 10⁻⁹)`
(`review_blend_k_rk_probes.rs:94`) on a tilted sketch plane: a slab a
billionth over `K·ε` thick. At K = 1.1 its two caps, `1v1`/`2v1`, share
nothing. Before the bracket the gate's ask refused `Budget(Pairs)` on
them. With it, the ask refuses typed:
`BandGap { predicate: "self_intersection_gap", a: 1v1, b: 2v1, separation: (1.0999969823899387e-9, 1.4866076480226032e-9) }`.

The bracket's lower end stays at `1.0999969823899387e-9`, `2.7·10⁻⁶`
of `K·ε` under the edge, at every level of the walk. The tilted frame's
rounding is wider than the billionth the probe builds over the edge, so
no certified enclosure of the caps' gap clears `K·ε`. This is the
reading `[topology.tiers]` decides for a bracket holding the band's
edge that no longer narrows. The probe's expectation (`RKPROBE
extrude=Ok`) predates the gate reading the caps. It holds on main only
because main does not ask the embedding.

## Asked

Whether the probe builds its slab further over the edge (its own
"a billionth on the admitted side" margin, `review_blend_k_rk_probes.rs:22`,
which a tilted frame does not hold at the embedding's precision), or
expects the band's refusal for this pose. The test is a gate-landing
blocker until one of these is chosen.
