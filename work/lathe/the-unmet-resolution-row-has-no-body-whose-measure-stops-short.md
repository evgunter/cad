---
id: the-unmet-resolution-row-has-no-body-whose-measure-stops-short
kind: issue
title: The Python row of an unmet resolution has no body whose measure stops short since PR 11816, and its refusal has no stop
status: closed
opened: 2026-12-28
priority: P2
cost: E
closed: 2027-01-02
---


`crates/pncad-py/tests/test_validate.py`,
`TestGateAndMeasureInOneQuadrature::test_an_unmet_resolution_answers_its_bracket_inside_the_box`,
wants a body whose volume stops short of the resolution asked: a tapered tube,
64 m long, of two quarter-turn lofts, at the least ε. Its child process now
ends in:

```
pncad.ValidationError: whether the claim on the volume holds is not determined by the model: the volume lies in [1.6835199895317754e4, 1.683519989531801e4] m³, and moving the boundary's points by less than the model's tolerance could change it by 6.74e-9 m³. …
AttributeError: 'ValidationError' object has no attribute 'stop'
```

**Since LATHE PR 11816** ("An uncut lofted wall's volume is read once, along
its strips", merge `9157d0a93b6`): with the module built from its first parent
the row passes, and from the merge it fails so. The same on main `37effee9858`
(2026-12-28). Each was a local debug build of the extension run against the
suite (CI on main skips the Python suite; the nightly runs it). PR 11816 reads
the uncut wall's volume along its strips, so the wall no longer adds width, and
the claim at the bracket's middle then refuses for what the boundary may move
by. That refusal rightly has no `stop`, and the row's own doc says a change to
the quadrature moves it. GREEN's
`work/green/main-red-the-python-row-of-an-unmet-resolution-finds-none-unmet.md`
had found this and closes into this row.

GREEN (lane C, round 15) pinned the row red on that stop: the test now asserts
the child's two lines above and fails if the child passes.

## Done when

The row has a body whose measure does stop short, or, if no uncut body does
any more, says so and asks its question of one that does (a cut spline wall,
say), and the pin comes off.

GREEN lane A, 2026-12-29: one body that does stop short, for LATHE to take. The same tube, split by a plane 20 m up its axis (`Node.split` with `plane_on(doc, tube, (0, 0, 20), (0, 0, 1))`), measuring the part above, asked for the tolerance itself at the least ε, stops at `wall` with a bracket about its frustum, and the claim at its middle refuses `undecided` with stop `wall`; the row's own assertions pass on it, built locally from main.

## Closed

The row takes the body named above, the tube's part above a plane 20 m up, asked
for the least ε itself. It passes whole and the pin is off. A change to how a cut
wall's straight rim is read may move it again.
