---
id: main-red-the-python-row-of-an-unmet-resolution-finds-none-unmet
kind: issue
title: Main red: the Python row whose measure stops short of its resolution refuses for another reason, and its refusal has no stop
status: closed
opened: 2026-12-28
priority: P1
cost: E
closed: 2026-12-28
pr: 12080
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

## Closed 2026-12-28 (GREEN, lane C, PR 12080)

Reproduced on main `37effee9858` with a local build of the extension, and dated
to LATHE PR 11816 (merge `9157d0a93b6`): its first parent passes, the merge
fails in the same words. The row is pinned on that stop, and the fix is LATHE's
`work/lathe/the-unmet-resolution-row-has-no-body-whose-measure-stops-short.md` (P2).
