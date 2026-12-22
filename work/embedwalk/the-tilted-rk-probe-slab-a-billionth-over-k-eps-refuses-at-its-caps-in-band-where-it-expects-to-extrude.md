---
id: the-tilted-rk-probe-slab-a-billionth-over-k-eps-refuses-at-its-caps-in-band-where-it-expects-to-extrude
kind: issue
title: The tilted RK probe's slab, a billionth over Kε thick, refuses BandGap at its caps on the gate where the probe expects the extrude to pass
status: closed
opened: 2026-12-15
priority: P1
cost: E
closed: 2026-12-22
pr: 9770
branch: embedwalk/rk-probe-margin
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

## Resolution (2026-12-22)

The tilted slab is built further over the edge, by `TILTED_ROUNDING` =
1.2e-14 m on its height (`review_blend_k_rk_probes.rs`). The bracket's
lower end above falls 3.0e-15 m short of the height built, and the
margin is four times that. It is a length and not a fraction of ε,
because the rounding is the frame's coordinates'. The untilted poses
and every assertion are unchanged.

Swept on `embedgate/gate` `9053a00a6d` (runs 51150680035 at ε = 1e-9,
51150709724 at 1e-6), the two poses tilted across the short chord, K =
1.1 and 1.3, extrude and validate at every margin tried from 4e-15 m
up, and refuse at 1e-15 m and below. On that gate the refusal had moved
from the caps' `BandGap` to `Budget`, on `1v1`/`3v1` or on the caps.

`a_tilted_sketch_plane_moves_nothing` stays red on the gate at its third
pose, the tilt along the short chord. That is not the caps and no height
clears it: the `xy` plane refuses the same pose the same way. It is
`the-rk-probes-tilt-along-the-short-chord-stands-its-long-walls-within-eps-so-the-gate-refuses-the-extrude`.
