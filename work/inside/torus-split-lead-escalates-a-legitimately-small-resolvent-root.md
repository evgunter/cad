---
id: torus-split-lead-escalates-a-legitimately-small-resolvent-root
kind: issue
title: line_torus_roots' rung 3 (line_quadric_torus_split_lead) escalates every ray whose odd coefficient is small but decided nonzero, not only a rounding-scale contradiction
status: closed
opened: 2026-09-25
priority: P2
cost: M
closed: 2027-01-02
pr: 12486
---


Found by GERM while fixing the resolvent's one-real-root cancellation
(`work/germ/ray-torus-root-search-finds-a-counterexample-at-eps-1e-12.md`).

## The finding

`line_torus_roots` (`crates/topo/src/solid_contain.rs`) decides
`line_quadric_torus_split_lead` on the resolvent's largest root `z` over
`ext`, and its ladder doc (rung 3) says a non-Positive answer is "a
rounding-scale contradiction" of the constant term `−q̂² < 0`. That is
not what reaches it. In the one-real-root branch `z ≈ q̂²/c1`, so a ray
whose `q̂` clears `line_quadric_torus_odd` (`|q̂|/ext² > K·ε`) can still have
`z/ext ≈ q̂²/(c1·ext)` far inside the band. Every such ray escalates
`Uncertain` through rung 3, although its count is certified and its
roots are well defined.

Measured on the pinned pose
(`r1_the_near_perpendicular_ray_keeps_its_roots` in
`crates/topo/src/r1_probes.rs`: `R = 1`, `r = 0.9`,
`q̂ ≈ −1.16e-4`, `z ≈ 1.34e-9`, `z/ext ≈ 3.7e-10`). It certifies at
ε = 1e-12 and returns `Uncertain` at ε = 1e-9 and 1e-6
(replay `CAD_FUZZ_SEED=0x2ce3095461764e3a CAD_FUZZ_EFFORT=1` of
`r1_generic_poses`: "1 uncertain/escalated" at both).

So there is a band of `q̂` between the biquadratic arm's threshold and
roughly `√(K·ε·c1·ext)` where the torus door abstains on a
non-degenerate ray. That costs decidedness, not correctness: the
schedule retries another ray. The doc's rung-3 story is wrong about
which rays reach it. Decide on `α = √z` (a length) instead, or widen
the biquadratic arm to meet the resolvent's own threshold. Either
choice moves k-lint margins and wants re-baselining.


## The fuzz draw changed under this row's seeds (2026-12-05)

From ONEROUND's system-libm unit (PR 8258). `test_utils::fuzz::Rng::log_uniform`
reads `libm::pow(10, range(libm::log10(lo), libm::log10(hi)))` from that PR
on, where it read std's `powf`/`log10` (the system libm); about one draw in
ten changes in its last bit, so a recorded seed can draw another input than
it did. Each seed this row records was replayed with the row's test on main
at `f7619cccd` (before) and on PR 8258's fix head (after), at the default ε,
1e-6 and 1e-12 (a test that sets its own band reads it at every row), on
glibc 2.39; red/green before → after, and whether the output is the same:

- `r1_generic_poses_agree_with_the_geometric_oracle`, `CAD_FUZZ_SEED=0x2ce3095461764e3a` (effort 1): default: green → green, 1e-6: green → green, 1e-12: green → green.

No seed of this row draws a different input that is red: every red above has the same text on both sides, so its recorded input stands as written.

- 2026-12-24 — Cost `D` becomes M. The ladder is now `geom_brep::quartic::depressed_quartic_roots`, whose doc states that a legitimate small root reaches rung 3 and cites this row, so the wrong story is fixed and the abstention is what remains. `line_torus_roots` is in `crates/geom-brep/src/curve_face/line_quadric.rs`.

## Closed 2027-01-02

A line's crossings of a torus are now read on the line's own distance to the
tube (`crates/geom-brep/src/curve_face/torus_turns.rs`): the places where it
turns, three at most, and the side of the tube at each, a decided length. No
quartic is formed.
The ladder with its resolvent is left to the circle's half-angle quartic alone.
