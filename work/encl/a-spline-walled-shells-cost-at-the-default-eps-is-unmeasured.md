---
id: a-spline-walled-shells-cost-at-the-default-eps-is-unmeasured
kind: issue
title: the offset fit's production cost on a spline-walled body at the default eps is unmeasured: the curved loft's shell now assembles and can be timed
status: open
opened: 2026-12-11
priority: P2
cost: M
---


Split from `offset-fit-at-tight-eps-refuses-every-curved-nurbs-chart`
(its §2) when that row closed on its §1, the sample cap's limits
question. Owner: the offset fit's (`crates/geom-brep/src/offset_fit.rs`).

## The measurement owed

The offset fit's cost has been taken on patches in isolation
(`bowed()` in `crates/geom-brep/tests/approx_surface.rs`, the twisted
loft's saddle wall in `crates/sweep/tests/saddle_wall_offset_fit.rs`),
never on a body. At ε = 1e-9 `bowed()` at `d = ±0.05` mints a fit of
121 control points where 1e-6 gave 16, about ten times the wall time,
per face. What a real `topo::shell` over a spline-walled operand costs
at the default ε is the number this row wants: the mint of every
wall's fit, beside the tier-3 re-derivation of every `Approx` face,
which runs on every validation call at the same ε.

## Where the one operand stops (measured 2026-12-11)

The operand is `twisted_loft(0.3)` shelled by `THICKNESS = 0.05`
(`crates/sweep/tests/encl_curved_loft_shell.rs`,
`shelling_the_curved_loft_refuses_at_a_walls_fit`). Release build,
`topo::shell` timed alone through a probe crate over the public doors,
one run on a 4-core container:

| ε | outcome | `shell` wall |
|---|---|---|
| 1e-9 | refuses at edge `EdgeKey(12v1)`'s description: the plane × fit lane's limb 2 reads 1.5536e-6 m at a break (`ImageMiss`) | 47.8 s |
| 1e-12 | refuses at the first wall's fit: `WallReached { SampleCap }` on 62 × 35, best 1.3935e-10 m | 2.1 s |

At 1e-9 all four walls' fits certify first, each on 49 × 26 at round
9, about 1.24 s apiece standalone (mint) and 0.43 s per
re-certification, so about 5 s of the 47.8 s is the fits'. The rest
is spent after them, on the seams and rims, before the rim refuses;
this measurement does not split it further.

So on that date the body-level figure had no operand that completes: the
shell stopped at ISOTAIL's
`a-moved-lofts-top-rim-refuses-its-at-rest-certificate`, since fixed
(the last section says what can be timed now). At 1e-12 the operand stops at the fit by design (the
parent row's close records why no cap that costs seconds reaches the
saddle wall there), so the body-level cost is a default-ε question.

## What to measure

Shell the curved loft at 1e-9 and report: total wall, the four mints,
everything after them broken out by stage, and one `validate` call's
tier-3 cost over the result's `Approx` faces.

## 2026-12-24, tracker clean-up

Opened: the blocker is closed as fixed. The curved loft's shell now passes every rim at 1e-9 and is assembled, then discarded at tier 3 because a fitted face's volume is not measured yet. So the mints and every stage after them can be timed today. The cost of one completing `validate` call still waits on QUAD's fitted-face volume (`a-fitted-cap-cut-by-planes-has-a-sub-range-trim-image`).
