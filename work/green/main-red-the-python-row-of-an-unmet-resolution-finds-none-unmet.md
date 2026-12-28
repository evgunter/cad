---
id: main-red-the-python-row-of-an-unmet-resolution-finds-none-unmet
kind: issue
title: Main red: the Python row whose measure stops short of its resolution refuses for another reason, and its refusal has no stop
status: closed
opened: 2026-12-28
priority: P1
cost: E
closed: 2026-12-28
---



`crates/pncad-py/tests/test_validate.py`,
`TestGateAndMeasureInOneQuadrature::test_an_unmet_resolution_answers_its_bracket_inside_the_box`.
The child process ends in `AttributeError: 'ValidationError' object has no attribute 'stop'`,
after "whether the claim on the volume holds is not determined by the model: … moving the
boundary's points by less than the model's tolerance could change it by 6.74e-9 m³".

- Red: hosted runs [52249284758](https://github.com/evgunter/cad/actions/runs/52249284758) and
  [52245870421](https://github.com/evgunter/cad/actions/runs/52245870421), two branches with
  main at b6e84f94e2b in them. Neither touches a measure or a loft.
- Green: main's nightly of 2026-12-28 at 2d867c8eb8d, job `python suite`.

**Probably from PR 11816 (LATHE), not bisected.** The row wants a body whose volume stops short
of the resolution asked, and takes a tapered tube, 64 m long, of two quarter-turn lofts. PR 11816
reads an uncut lofted wall's volume along its strips, so that wall no longer adds width. Then the
claim at the bracket's middle fails for what the boundary may move by, which is another refusal
and rightly has no `stop`. The row's own doc says that a change to the quadrature moves it.

## Done when

The row has a body whose measure does stop short, or, if no uncut body does any more, says so and
asks its question of one that does (a cut spline wall, say).

## Closed (2026-12-28, GREEN lane A): re-blessed onto a cut wall after LATHE's PR 11816

**Cause, bisected.** The row passes at `c8a88425571` (main just before PR 11816) and
fails at PR 11816's merge `9157d0a93b6` with the row's `AttributeError`, built
locally both ways. PR 11816 reads an uncut lofted wall's volume along its strips,
and on main `7b1271a29d6` the 64 m tapered tube now meets every resolution a run
admits, down to the tolerance itself (stop `met`, pad 7.8e-11 m³ at the least ε).
So no uncut tube of this kind stops short any more, and the claim at its bracket's
middle refuses on the boundary's tolerance, which rightly has no `stop`.

**The row now asks a cut wall.** As this row's "Done when" offers, it splits the
same tube by a plane 20 m up its axis and measures the part above. Asked for the
tolerance itself at the least ε, that part stops at `wall`, verdict none, with a
bracket of [9152.14358137, 9152.14358160] m³ about its frustum of
9152.14358148 m³, and the claim at the bracket's middle refuses `undecided` with
stop `wall` and the same bracket. Every assertion of the row is unchanged; only its
body and resolution moved. It passes locally on main.
