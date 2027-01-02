---
id: the-tours-die-with-a-pip-run-into-its-neighbour-refuses-its-fold-at-member-five-since-7414
kind: issue
title: Since PR 7414 the tour's die with a pip moved to 0.58 refuses its union's fold at member five: a hole loop whose piece cannot be decided
status: closed
opened: 2026-12-03
closed: 2026-12-26
priority: P1
cost: M
---

Moved here from GREEN's main-red row
(`main-red-the-tours-die-with-two-pips-run-together-refuses-its-fold-at-member-five`,
closed by PR 8085). BOXFINISH's one-plane lane found it on 11-28.

## Measured

`editor-core`'s `the_tours_die_with_two_pips_run_together_builds::each_pip_moved_into_its_neighbour_builds_its_union_and_meets_a_fillets_door`
(slow set) fails at the default ε, 1e-6 and 1e-12 (probe run
47049820759, main `d21a7a0eb7`):

> #129:767741f704e8ebe6 = 0.5800000000000001: the pips' union builds and names: the fold refused at the step that folds in member 5 (read 12cdcd2e6d62): the Boolean op refused: the operands' sections could not be joined: which piece of a face being divided holds one of its hole loops cannot be decided: every vertex of the loop lies on the piece's boundary, or no reading of it settles. Recourse: move the geometry

## Cause: bisected

On hosted CI (GREEN U27, run 47058667982, default ε): `1abeb839d6`
passes, and `8b164f8e9c`, **PR 7414 (`lathe/full-revolve-one-band`)**,
fails with this message. Those are the two sides of 7414, and nothing
else lies between them. The pip balls are full revolves, so since 7414
each one's wall is a single band, and the cut through a neighbour's
ball now leaves a hole loop whose every vertex lies on the piece's
boundary.

## Held

Since PR 8085 the row is `test_utils::pinned_red::row` at every ε on
that refusal.

## Owed

Make the fold place the loop on the one-band wall (the slit-and-close
path the test's header describes), or show the refusal is right and
re-state the row. Then lift the pin.

## Diagnosed (2026-12-15): waits on ORBIT

The refusal is a gap, and its cause is in topo's cut-in, ORBIT's
ground: the one-band pip ball's cut-in mef leaves an existing hole ring
on the wrong lune, and a later re-homing cannot place it. Filed as
`a-sphere-cut-ins-meridian-mef-leaves-the-faces-rings-in-the-old-lune`
(ORBIT, P1, design). A pose-specific re-homing prototype turns this row
green at the default ε. This row lifts its pin when that lands. Re-priced
E → M (the fix is a design fork in another program).

## Done (2026-12-26)

ORBIT's row is cured: the cut takes each hole of the ball to the piece it lies
in. All eight edits build, name, mesh and meet their fillet's door at 1e-9, 1e-6,
2e-12 and 1e-12, so the pin is off at every ε.
