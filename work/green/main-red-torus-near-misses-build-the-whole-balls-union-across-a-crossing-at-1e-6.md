---
id: main-red-torus-near-misses-build-the-whole-balls-union-across-a-crossing-at-1e-6
kind: issue
title: Main red: torus_touch_off_faces' near_misses_answer_by_the_closed_form_distance builds the whole ball's union across a crossing (δ = −1e-4) at ε 1e-6
status: closed
opened: 2026-12-01
priority: P1
cost: E
closed: 2026-12-03
pr: 8085
---


Found by TANG's delta check on PR 7987 (`tang/circle-locus-arm`), and
shown by nightly run 46583553244. It is red on main `18551ee9a`, byte for
byte the branch's failure, so it is not that PR's.

## Measured

`sweep`'s `torus_touch_off_faces::near_misses_answer_by_the_closed_form_distance`
at `CAD_TOLERANCE_EPS=1e-6`, debug, fails in 7.7 s at
`crates/sweep/tests/torus_touch_off_faces.rs:462`:

```
whole ball, δ = -9.999999999999999e-5 Union A·B: built across a crossing of the faces
```

The row moves each pose `δ ∈ {±100ε, ±1e-4}` along the touch's normal.
At ε 1e-6, `−1e-4` is `−100ε`, so the ball sinks into the donut and its
faces cross. The row asserts every op refuses there, and the union in
the order donut, ball builds instead. It passes at the default ε. Whether
the union built is the right body (the curved lane may now build this
crossing) is not read here: either the build is wrong, or the row's
expectation is stale.

## Owed

Read the built union against the oracle. If it is right, the row's
"refuses typed" expectation for faces that meet is re-pinned per op. If
it is not, find which door let the crossing through at 1e-6.

## Closed

Held and filed (PR 8085, GREEN U27). Bisected on hosted CI to PR 7414 (`lathe/full-revolve-one-band`, `8b164f8e9c`). `1abeb839d6` passes, and the only source change between it and the first red is 7414. The test is `test_utils::pinned_red::row` at 1e-6 and also at 1e-12, where probe run 47049820759 reads the same build (`whole ball, δ = -1e-4`). The fix is `work/lathe/a-whole-ball-sunk-into-the-donut-builds-its-union-across-the-faces-crossing-at-1e-6.md` (P1).
