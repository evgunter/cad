---
id: the-thin-lemons-lune-refuses-limb-2-on-its-spindle-edge-at-1e-12-since-poly-torus
kind: issue
title: a thin lemon's lune refuses limb 2 on its spindle edge at 1e-12 since PR 9167 (poly-torus)
status: open
opened: 2026-12-17
priority: P2
cost: M
---


Filed by GREEN (lane B, branch `green/sweep-pins-1217`), which pinned the
red row this leaves.

## Measured

`sweep::all the_football_revolves::a_thin_lemons_lune_and_half_take_no_row`
(`crates/sweep/tests/the_football_revolves.rs:1039`; the panic is in
`thin_lemon`'s `revolve(..).unwrap_or_else`, `:857`, `thin_lemon` at `:848`), on main `5e043ae29` by
hosted `probe.yml` at ε 1e-12 (run 49999283007):

```
the lune, R -0.99999, r 1: an Euler operation refused: edge 3v1's description does not certify: the analytic Intersection's rung-3 certificate refused — limb 2 (control-hull sup-norm bound) bounds the carrier's distance from the spindle by 1.350767731087229e-12 m over 8.944255139453995e-3 m of it, which does not clear the run tolerance; the carrier's own enclosure width there is 4.3063488624569874e-15 m, and an upper bound shows no miss, so the certificate cannot show the carrier stays on that surface at this tolerance
```

It passes at the default ε (run 49999290986) and at 1e-6 (49999287567).
The message is byte-identical to the one first seen on 2026-12-14.

## Which merge

**PR 9167** (`conic/poly-torus`, merge `7536705cc`): bisected on main's
first-parent history, green at `0e0cb6989` and red at `7536705cc`
(GREEN's row `main-red-a-thin-lemons-lune-refuses-at-1e-12-after-poly-torus`).
PR 9167 touched `crates/geom-brep/src/carrier_net.rs`, an input to limb
2's bound (the limb is `HullSup`, named at
`crates/geom-brep/src/ssi/certify.rs:410`). PR 9253 (ENCL, `ssi/enclose.rs`) touched limb 2's inputs in
the same window but merged after 9167, and its own head, without 9167,
passes.

Related: SPIRICARM's
`a-thin-lemon-wedges-cap-edge-is-limb-2s-kernel-limit-at-1e-12` (P3)
is limb 2 refusing a wedge's cap edge on the same spindle at 1e-12, as
the kernel's limit. Whether this edge's 1.35e-12 bound is the same
limit, which 9167's carrier now reaches, or a looser carrier than
before, is what this row asks.

## Reproduce

`CAD_TOLERANCE_EPS=1e-12 cargo nextest run -p sweep --test all -E 'test(a_thin_lemons_lune_and_half_take_no_row)'`,
or `gh workflow run probe.yml --ref <branch> -f package=sweep -f eps=1e-12 -f filter='test(/a_thin_lemons_lune_and_half_take_no_row/)'`.
The row is pinned red at 1e-12 (`test_utils::pinned_red::row`) on that
bound, so it goes red the day the edge certifies or refuses otherwise;
take the pin out in the PR that settles this.

## 2026-12-28: at the least ε the turn's last digits decide

`(−0.99999, 1)` revolved by `0.05·i` for `i` from 1 to 125, at ε 1.37e-12: the lune refuses at 70 turns with the turn's
diagonal spelt `t·nᵢ² + c`, and at 72 with it spelt `1 − t·(nⱼ² + nₖ²)` (`Mat3::rodrigues`,
`boxfinish/a-turn-keeps-what-its-axis-holds`). The two differ at ten turns, six one way and four the other, and each such refusal
has a bound of 1.38e-12 to 1.50e-12. So the limit is this bound's, about ε there, and not the turn's.
`a_thin_lemons_lune_and_half_take_no_row` turned by 2, where the second spelling refuses at 1.432e-12, and turns by 3.1 now, amid
seven turns in a row (3.0 to 3.3) that build under both. (Every turn of `(−9.9999, 10)` and `(−4.9999, 5)` refuses there, at
8.5e-12 and 2.9e-12 at the first.)
