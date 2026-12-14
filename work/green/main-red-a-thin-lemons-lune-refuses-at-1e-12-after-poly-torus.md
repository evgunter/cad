---
id: main-red-a-thin-lemons-lune-refuses-at-1e-12-after-poly-torus
kind: issue
title: Main red at 1e-12: the_football_revolves' thin lemon lune refuses at rung 3 since PR 9167 (conic/poly-torus)
status: open
opened: 2026-12-14
priority: P1
cost: M
refs: []
---

## Finding

At ε 1e-12 (`CAD_TOLERANCE_EPS=1e-12`, CI's eps step), `sweep::all
the_football_revolves::a_thin_lemons_lune_and_half_take_no_row` fails
at `crates/sweep/tests/the_football_revolves.rs:857`:

    the lune, R -0.99999, r 1: an Euler operation refused: edge EdgeKey(3v1)'s
    description does not certify: the analytic Intersection's rung-3 certificate
    refused — limb 2 (control-hull sup-norm bound) bounds the carrier's distance
    from the spindle by 1.350767731087229e-12 m over ...

Seen on PR 9168's gate (merge ref of `772dc7a6b`), and reproduced on
main's own crates (`geom`, `geom-brep`, `topo`, `geom-core`, `sweep`,
`profile`, `mesh` at main).

## Bisect (`--first-parent` on main)

- good: `0e0cb6989`;
- first bad: `7536705cc`, "Merge pull request #9167 from
  evgunter/conic/poly-torus".

