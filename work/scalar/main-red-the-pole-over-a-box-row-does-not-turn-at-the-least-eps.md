---
id: main-red-the-pole-over-a-box-row-does-not-turn-at-the-least-eps
kind: issue
title: Main red at the least eps: the longest member's pole over a box does not turn at 1.37e-12
status: closed
opened: 2026-12-25
priority: P1
closed: 2026-12-25
pr: 11082
---


`linalg::rigid_motion::crossing_and_turn_rows::a_pole_over_a_box_is_not_passed_at_the_longest_members_arm`
(`crates/geom-core/src/linalg/rigid_motion.rs:4906`), added by PR 10934, panics
with "the longest member" at `CAD_TOLERANCE_EPS=1.37e-12`: at the longest arm
alone the turn does not certify. Run on main alone at `f85c72e16`: green at 1e-9
and 1e-6, red at 1.37e-12. Read first in the hosted kernel job of PR 11043 (job
159992554241), whose diff changes only comments in `geom-core`.

It turns the kernel job red for each PR that runs the ε-sensitive set of
`geom-core`. Not looked into: whether the turn should certify there, or the
row's tilt, three escalations over the long arm, is too small for `(x + tilt) - x`
over `[0, 1]` to be read at that ε.

**Done** when the row passes at 1e-9, 1e-6 and the least ε, or says why the
least ε is past what it reads.

## Closed by PR 11082 (2026-12-25)

The fixture was wrong and the door is right. Neither guess above holds: at
the longest arm the pole **certifies** at ε 1.37e-12, reading
[4.1099998959737144e-11, 4.110000118018321e-11] against an escalation of
1.37e-11, so `(x + tilt) - x` over `[0, 1]` is read. What refuses is the
turn's other decision, its conditioning (`TurnError::IllConditioned`): the
lever on its own two directions, `2·arm/chord`, is 4.87e6 m, and the
rounding reach at that ε is 3.47e3 m (2.53e6 m at 1e-9, 2.53e9 m at 1e-6).
An `f64` member, with no box, refuses the same way.

The row's longest arm was `100 · ARM`, and `ARM` is the length that the module
keeps short enough for the pole to bind before the conditioning at every ε.
The longest is now `ARM`, the least a hundredth of it.

The refusal quoted a lever of 0.04 m, the middle of the box's plain
enclosure: recorded on
`work/formwords/chart-past-reach-straddle-branch-unguarded-and-respelled.md`.
