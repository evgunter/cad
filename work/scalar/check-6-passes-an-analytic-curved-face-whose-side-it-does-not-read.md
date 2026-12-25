---
id: check-6-passes-an-analytic-curved-face-whose-side-it-does-not-read
kind: issue
title: Check 6 passes a cylinder, cone, sphere or torus face whose side it does not read
status: open
opened: 2026-12-25
priority: P3
cost: M
---

Filed from PR 10970's review (2026-12-25). Check 6 has two postures on a
curved face's sense bit (`crates/topo/src/validate.rs`, the curved arm):

- on a spline face, a side that is not read refuses (`SplineSideUnread`),
  unless the loops encode none;
- on a cylinder, cone, sphere or torus face, only a definite disagreement
  refuses. A side that is not read passes and leaves no finding.
  `ValidationError::CurvedSenseInverted`'s docs list the cases.

The second was taken from check 7 when the arm was built. It has not been
asked since whether it still fits. A planar loop whose turn is not read
refuses as well (`LoopTurnUndecided`), so the analytic kinds are the last.

## What to find out

- Which of the listed cases encode no side, and so have nothing to refuse (a
  lune, a rim-only cap), and which are a side that the kernel does not read
  (a boundary that no closed form parses and the rotational lane escalates
  on, a torus face that no closed form parses).
- How many sound bodies hold a face of the second kind, counted over the
  suites as the spline face's were
  (`a-mean-width-or-thickness-is-not-a-distance-margin`). A refusal is only
  worth it if there are none, or once they are read.

`work/topo/check-7-trusts-a-ray-through-a-face-check-6-left-undecided-where-the-walk-does-not-settle.md`
is the same gap seen from check 7.

A reader of such faces: the census's conformal patches
(`crates/topo/src/census.rs`, `sweep_conformal_patches`) hold a
wall against a wall, on a body that tier 3 passed, and `chart_region` orders
each by its sense. Where a sense is wrong and unread, `chart_region` refuses
the pair (`ChartRegionError::SenseInverted`), past the loop's own movement by ε.
