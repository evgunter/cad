---
id: a-monotone-failure-names-no-axis-to-halve
kind: issue
title: A monotone failure names no axis to halve: the touching split chooses its cut by geometry, not by what the failed certificate needs
status: open
opened: 2026-12-15
priority: P3
cost: M
---


## Finding

From the design fork on
`a-loft-wall-pinched-to-a-few-hundred-eps-reads-crosses-against-itself-within-the-band`
(record on branch `analysis/design-fork/a-short-ruled-walls-own-chart`,
`record.md` and `A-1.md`). Designer A's first recommendation, not built.

When `injective::monotone` fails on a touching pair, the walk's split
(`clearance.rs`, `split_axis` under `Axes::Metric`) chooses the axis it
halves from geometry: the turn rule, the relative rule where the cell
meets the chart's singular set, else metres at the centre. The failed
certificate names nothing. The departure arm already names an axis
through `injective::Refine` (`Outcome::Split { refine: Some(..) }`,
which `split_by` honours); the monotone arm does not.

**The candidate.** On a monotone failure, name the axis along which the
Jacobian, read in the arm's own frame (the centre's polar factor),
varies most, and halve it. A's probe applied that axis inside the old
collapse reading only, and took all 21 buildable pinched elbows to
`Embedded` at the default ε and `1e-6` (hosted `probe.yml` 49691970247,
49693962585), with `topo`'s slow set unchanged (49693262942 against
49693829115). The collapse reading keyed to the singular set does the
same on the elbows without it, so the elbow needs nothing more.

## Where it could pay

- The spring: `the-projectbox-springs-coiled-wall-spends-the-pair-budget-against-itself`
  (closed by PR 8913) traced 47,439 adjacent same-face pairs splitting
  on a monotone failure, halved along the helix, which never narrows the
  failing hull.
- CLEAR's `monotone-halves-retest-the-hull-that-just-failed`: 61% of
  those splits re-test a hull identical to one that just failed. A split
  on the axis the certificate names is one way to stop that.

**Priority P3.** An axis choice decides no verdict; it moves cost and
whether the walk ends within its budget. No body is known to need it
once the collapse reading is keyed to the singular set.

## What would close it

A body that refuses `Budget(Pairs)` or `Uncertified { arm: Monotone }`
on a monotone failure and reads `Embedded` with the named axis, and the
axis built; or a measurement that no such body exists among the gate's
residue rows, and this row closed on it.
