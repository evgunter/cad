---
id: a-shelled-twisted-lofts-cavity-spends-the-pair-budget-at-its-cap-against-a-spline-wall
kind: issue
title: On the gate, a shelled twisted loft's cavity spends the pair budget at its flat cap against the spline wall across their rim
status: open
opened: 2026-12-23
priority: P2
cost: M
---


## Finding

`sweep::all encl_curved_loft_shell::shelling_the_curved_loft_refuses_at_a_walls_fit_or_at_tier_three`
is red on the gate since it took main `a706d710cda` (PR 9894's slow set),
default ε. It is a slow test, about 30 minutes there.

**The body**: `common::approx::twisted_loft(0.3)`, a loft between a square of
side 2 and the same square turned 0.3 rad, four bilinear spline walls and two
flat caps, shelled at `0.05`.

**The refusal**, measured on `embedgate/merge-main` (`eb80d42a81`, f64):

    CavityUncertified { refusal: Budget { stop: Pairs { max_cell_pairs: 65536 },
      a: 1v1, b: 4v1 } }

in 1,575 s. In the operand's keys `1v1` is a flat cap and `4v1` a spline wall,
and the two share the rim `10v1`: a pair that touches along an edge, not two
walls facing each other.

**Why main does not show it.** The shell asks its moved cavity the embedding
question at every scalar on the gate; at `f64` main does not ask
(`CavityGate::WaitsOnTheEngineRows`). Main goes on to assemble the thin solid,
and tier 3 refuses that for a fitted face's volume, which is what the test
expects. Before this merge the gate's version of the body refused earlier, at
a rim's certificate, so the question was never reached. So no body main ships
is lost, and a different door answers first.

**Not the stall stop.** With `part_distance::STALL_CUTS` switched off the test
refuses the same way.

**Not traced**: why the pair does not converge, whether it is near the rim or
off it, and which cells spend the budget. The cavity's walls are offset fits,
which lie on their offsets only to within the fit's tolerance.

The test's expected refusal is left as it is.
