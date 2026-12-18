---
id: a-tilted-circle-elbows-cap-against-its-wall-refuses-departure-at-1e-12
kind: issue
title: At ε 1e-12 a tilted circle elbow's cap against its pinched wall refuses Uncertified Departure at the rim edge, behind the self pair's budget on main
status: open
opened: 2026-12-15
priority: P2
cost: M
---


## Finding

From the design fork on
`a-loft-wall-pinched-to-a-few-hundred-eps-reads-crosses-against-itself-within-the-band`
(record on branch `analysis/design-fork/a-short-ruled-walls-own-chart`,
`analysis/design-fork/a-short-ruled-walls-own-chart/record.md`, "Off the
question, routed").

**The body.** `sweep`'s
`pinned_corners_at_the_loft_door::a_tilted_circle_elbow_just_clear_of_its_tangent_builds_unless_its_wall_turns`:
the unit circle lofted to itself turned about an axis through
`(1 + d, 0, 0)`, tilted out of the plane. At ε `1e-12`, the 12 tilted
elbows that build (tilt 0.3, 0.6 and 1, the turns tier 3 does not refuse
`MixedDihedral`, `d` of 300, 1000 and 3000 ε) refuse
`Uncertified { a: 1v1, b: 6v1, shared: Edge(12v1), arm: Departure }`:
a cap against the lofted wall across their rim edge. The 9 untilted
ones read `Embedded`.

**It is on main, not made by the cut.** On main the self pair of the
wall `6v1` spends the pair budget first and hides it. Designer B ran
main with self pairs skipped (unsound, measurement only): the tilted
asks then spend `Budget(Pairs)` on that same cap/wall pair, at 100 to
325 s an ask (hosted `probe.yml` 49694064750). Designer A's run applying
an axis rule to one face's pairs only reads the same (49697183469).
With the self pair certified (the collapse reading keyed to the chart's
singular set, `clearance.rs`'s `split_axis`), the refusal is fast and
typed, about 1.5 s an ask (49692726765, 49693925043).

## Reading

Not traced. Likely the cap's rim near the pinch, where the wall leaves
the cap at a shallow angle and its rulings are short: the test's doc
notes the wall turning through the cap at the steeper poses, which
tier 3 refuses `MixedDihedral`. Whether the separators the departure
arm reads at the rim cannot part the two faces at `1e-12` at any depth,
or the walk cuts the wrong cells there, is open.

**Priority P2.** It refuses a valid body at the finest ε row only; the
default ε and `1e-6` read `Embedded`. A refusal is never a wrong answer.

## What would close it

The 12 tilted elbows read `Embedded` at ε `1e-12` through
`pinned_corners_at_the_loft_door::a_circle_elbows_pinched_wall_is_embedded`,
or a typed reason the departure arm cannot part a cap from a wall that
leaves it this shallowly is ratified.
