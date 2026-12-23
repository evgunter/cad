---
id: the-rk-probes-tilt-along-the-short-chord-stands-its-long-walls-within-eps-so-the-gate-refuses-the-extrude
kind: issue
title: The RK probes' tilt along the short chord stands the slab's long walls 0.82 ε apart at K = 1.1, so the gate refuses the extrude the probes expect
status: closed
opened: 2026-12-22
priority: P1
cost: E
closed: 2026-12-22
pr: 9770
branch: embedwalk/rk-probe-margin
refs: [the-tilted-rk-probe-slab-a-billionth-over-k-eps-refuses-at-its-caps-in-band-where-it-expects-to-extrude]
---


## Finding

From `embedwalk/rk-probe-margin`, measured on `embedgate/gate`
`9053a00a6d` at ε = 1e-9 and 1e-6. Two tests of
`crates/sweep/tests/review_blend_k_rk_probes.rs` are red there on the
pose whose tilt runs along the short chord (`RK_TILT=y`):

- `the_tilt_along_the_short_chord_leaves_every_rim_transverse`, on `xy`,
  at its first K, 1.1 (runs 51150689661 and 51150716337, the gate
  unchanged);
- `a_tilted_sketch_plane_moves_nothing`, at its third pose, the same one
  on the tilted plane.

Both refuse the extrude alike:
`BoundaryMeetsItself { faces: [3v1, 5v1], … at most 0.00000000081556… m apart }`
at ε = 1e-9, and `0.00000081556… m` at 1e-6.

The two faces are the slab's long walls. The rectangle is `f·K·ε` across
and both walls lean by `sin θ = K/√(K² + 1)`, so they stand
`f·K·ε·sin θ` apart: at f = 1.002 that is 0.8156 ε at K = 1.1 (the
refusal's distance), 0.924 ε at 1.2 and 1.033 ε at 1.3. The first two
are within ε, one place by the tolerance's own rule, and the third is
in the band. On this reading the refusal is right and the expectation
(`RKPROBE extrude=Ok`) holds on main only because main does not ask the
embedding.

The slab's height does not reach it. Swept from 0 to 1.3e-13 m over the
edge, on both planes, the pose never extrudes (runs 51150680035 and
51150709724, MEASUREMENT ONLY). On the tilted plane some margins refuse
`Budget(RunCuts)` on `1v1`/`3v1` instead at ε = 1e-9, and K = 1.3
refuses that way at every margin.

## Asked

Whether these poses take a wider rectangle, or expect the gate's
refusal. The walls clear the band at `f·sin θ > 1`, which is f above
1.352 at K = 1.1 and 1.262 at K = 1.3, and so give up the "tightest
admitted arm" of f = 1.002. Both tests block the gate's landing until
one is chosen.

## Resolution (2026-12-22)

The rectangle is widened (the EMBEDWALK orchestrator's ruling): f = 1.002
was never an admissible arm for this pose. `f` is now the gap between
the slab's long walls in `K·ε`, and `short_side`
(`review_blend_k_rk_probes.rs`) derives the rectangle from it, `f·K·ε`
across for a tilt across the short chord and `f·K·ε/sin θ` for one along
it. The walls stand 1.002·K·ε apart in every pose, the tightest arm that
parts them, and no assertion changed.

On `embedgate/gate` `9053a00a6d` both tests pass, at K = 1.1, 1.2 and
1.3 on `xy` and at all three tilted poses (run 51168070292, default ε).
The K = 1.3 pose that refused `Budget(RunCuts)` on the tilted plane
extrudes and validates at the new arm too (run 51168064824, measurement
only).
