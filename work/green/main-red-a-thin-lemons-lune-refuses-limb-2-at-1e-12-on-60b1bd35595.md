---
id: main-red-a-thin-lemons-lune-refuses-limb-2-at-1e-12-on-60b1bd35595
kind: issue
title: Main red at 1e-12: the thin lemon's lune refuses limb 2 of its rung-3 certificate on main at 60b1bd35595
status: closed
opened: 2026-12-14
priority: P2
cost: M
closed: 2026-12-17
pr: 9519
branch: green/sweep-pins-1217
---

Found by SCALAR. Two PR heads fail `the_football_revolves::a_thin_lemons_lune_and_half_take_no_row` (`crates/sweep/tests/the_football_revolves.rs:1035`) at ε = 1e-12 in hosted `test (kernel)`. Both are based on main at `60b1bd35595`, neither contains the other, and they fail with byte-identical messages, so the red is main's.

- PR 9249's merge head `49be9bd20e5`, run 49261142551.
- PR 9245's head `356f46240`, run 49262186614. It does not contain 9249.

Reproduced on a clean `origin/main` worktree at `60b1bd35595` by PR 9245's lane, with `CAD_TOLERANCE_EPS=1e-12 cargo nextest run -p sweep -E 'test(/a_thin_lemons_lune_and_half_take_no_row/)'` and the same message. Main's own push CI at `60b1bd35595` (run 49257022134) died priming the build cache. The runs at `97c0e15f302` and `7536705cc24` were cancelled by later pushes. The last nightly read `f44fabb5120`.

## The payload

Panic at `the_football_revolves.rs:857`, in `thin_lemon`'s `revolve(..).unwrap_or_else`:

> the lune, R -0.99999, r 1: an Euler operation refused: edge EdgeKey(3v1)'s description does not certify: the analytic Intersection's rung-3 certificate refused — limb 2 (control-hull sup-norm bound) bounds the carrier's distance from the spindle by 1.350767731087229e-12 m over 8.944255139453995e-3 m of it, which does not clear the run tolerance; the carrier's own enclosure width there is 4.3063488624569874e-15 m, and an upper bound shows no miss, so the certificate cannot show the carrier stays on that surface at this tolerance

The row's own fallback, `thin_lemon_admitted`, does not cover it: `thin_lemon` returns `None` only on `ProfileError::Escalated`, and this refusal comes out of `revolve` as a panic.

## Where it came from

It passes on these heads, none of which holds all of main's merges between 07:30Z and 09:40Z:

- PR 9203's head `96e34816045`, which lacks 9152, 9261, 9164, 9167 and 9253;
- PR 9152's `def791fbf62`, run 49235471077;
- PR 9253's head `07fe75d2f17`, which lacks 9152, 9203 and 9167.

Two merges in that window touched limb 2's inputs. Each passed on its own head, and neither head held the other:

- 9167 (`7536705cc24`, CONIC's poly-torus) touched `crates/geom-brep/src/carrier_net.rs`;
- 9253 (`97c0e15f302`, ENCL's recentring frame) touched `crates/geom-brep/src/ssi/enclose.rs` and `crates/geom-core/src/spline/derivative.rs`.

The other merges in the window touched neither the `ssi` certificate nor `carrier_net`: 9203, 9152, 9261, 9164 and 9268.

Related: SPIRICARM's `a-thin-lemon-wedges-cap-edge-is-limb-2s-kernel-limit-at-1e-12` (P3) is the same limb-2 refusal on the wedge's cap edge.

## What to do

Reproduce on a clean main at ε = 1e-12, using `CAD_TOLERANCE_EPS=1e-12 cargo nextest run -p sweep --test all -E 'test(a_thin_lemons_lune_and_half_take_no_row)'`. Then bisect between 9167 and 9253, and route the row to the owner, or fold it into SPIRICARM's row if the cause is the same limb-2 kernel limit.

## Closed (2026-12-17, PR 9519)

The same test and payload as
`main-red-a-thin-lemons-lune-refuses-at-1e-12-after-poly-torus`,
closed into it: the row is pinned at 1e-12 on that payload, which also
reproduces on a hosted probe of main (run 49999283007), and the fix row
is CONIC's
`the-thin-lemons-lune-refuses-limb-2-on-its-spindle-edge-at-1e-12-since-poly-torus`.
