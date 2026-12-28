---
id: main-red-a-thin-lemons-lune-refuses-at-1e-12-after-poly-torus
kind: issue
title: Main red at 1e-12: the_football_revolves' thin lemon lune refuses at rung 3 since PR 9167 (conic/poly-torus)
status: closed
opened: 2026-12-14
priority: P1
cost: M
refs: []
closed: 2026-12-17
pr: 9519
branch: green/sweep-pins-1217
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


## Closed (2026-12-17, PR 9519)

Pinned at main's reading. A hosted probe on main `5e043ae29` at 1e-12
(run 49999283007) stops on the same message as above, byte for byte;
it passes at the default ε and 1e-6. The row is pinned at `[1e-12]`
(`test_utils::pinned_red::row`) on the lune, `EdgeKey(3v1)` and limb
2's bound `1.350767731087229e-12 m`. The fix row is CONIC's:
`work/conic/the-thin-lemons-lune-refuses-limb-2-on-its-spindle-edge-at-1e-12-since-poly-torus.md`.
The two P2 rows on this test,
`main-red-a-thin-lemons-lune-refuses-its-certificate-at-1e-12-on-the-ci-runner`
and `main-red-a-thin-lemons-lune-refuses-limb-2-at-1e-12-on-60b1bd35595`,
are closed into this one.
