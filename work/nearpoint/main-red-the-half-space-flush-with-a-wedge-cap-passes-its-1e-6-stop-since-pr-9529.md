---
id: main-red-the-half-space-flush-with-a-wedge-cap-passes-its-1e-6-stop-since-pr-9529
kind: issue
title: Main red (1e-6): the half-space flush with a frustum wedge's cap builds its union past the stop it is pinned to since PR 9529
status: open
opened: 2026-12-20
priority: P2
---


## Finding

Found by BOXFINISH's nightly-1220 lane (`boxfinish/nightly-1220`),
triaging nightly run 50585610945 on `3cee88e99a`.

`sweep::all`
`a_plane_moved_to_a_cone_apex::a_half_space_flush_with_a_frustum_wedge_cap_builds_the_union`
(`crates/sweep/tests/a_plane_moved_to_a_cone_apex.rs`, the pinned stop
near line 552) is red at ε = 1e-6 only, the other way round from a
regression: the row pins the union to stop at that ε and it now builds.

```
the half-space flush with the wedge's cap: pinned to stop on ["y0 = 0.25, tan α = 0.015625, 0.5·ε over the cap, wedge ∪ half-space (start 32.004·ε)", "volume 24.00006791", "against 24.00006891"] at ε = 1e-6, and it passed
```

What the owner decides: whether the build at 1e-6 is right (then the
pin is lifted and the row says so) or the volume it builds is past
its bound (the old stop was a volume check, 24.00006791 against
24.00006891). P2: a pin that now passes, unless the build is wrong.

## The merge

**PR 9529 (`nearpoint/closed-loops`, merge `361a528204`).** Hosted
`probe.yml`, ε 1e-6, slow set: green (the stop still stops) at
`e579735040` (run 50624776754; only a `[skip ci]` render commit lies
between it and the merge's first parent), red at the merge (run
50623983787), and red at every later merge probed and on main
`984fda1259` (run 50615700562).

## Reproduce

```
CAD_TOLERANCE_EPS=1e-6 cargo nextest run --profile ci -p sweep --ignore-default-filter \
  -E 'binary_id(sweep::all) & test(a_half_space_flush_with_a_frustum_wedge_cap_builds_the_union)'
```
