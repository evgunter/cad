---
id: a-lower-bound-that-fails-all-over-a-leaf-refuses-by-budget-unless-the-leaf-is-a-point
kind: issue
title: A lower bound that fails at every point of a leaf spends the pair budget and refuses, unless the leaf is about ε/10 wide
status: open
opened: 2026-12-26
priority: P2
cost: M
---


Measured on the tour's `chain::joint` (`demos/tour/src/chain.rs`): a pin's
wall in a bore's, coaxial, 0.80 mm and 0.85 mm in radius. The leaf runs back
from the tightest corner of the tolerances (bore −0.01 mm, pin +0.01 mm,
where the gap is 0.03 mm) by the width shown on each radius. Default ε,
`ci-tour` profile, through `assertion_at`.

| claim | leaf width | the gap over the leaf | answer |
|---|---|---|---|
| at least 0.049 mm | 1e-10 m | 0.03 mm | Violated, by a pair 0.03 mm apart, 1.2 s |
| at least 0.049 mm | 1e-8 m | 0.03 mm | none in 25 s |
| at least 0.049 mm | 1e-7 to 5e-6 m | 0.030 to 0.040 mm | none in 25 s |
| at least 0.04 mm | 1e-7 and 1e-6 m | 0.030 to 0.032 mm | none in 25 s |
| at least 0.045 mm | 5e-6 m | 0.030 to 0.040 mm | refused, 65,536 pairs, 120 s |

The runs without an answer were stopped at 25 s, so that they too end in the
budget is a guess from the last row.

The claim fails at every point of each of these leaves, by a third of the gap
or more, and the `f64` rebuild at the leaf's middle would show it. So this is
not `a-lower-bounds-box-dependent-refusal-gives-the-drive-no-cue`, whose
question is decided in part only: bisecting parameters helps here only at a
width that no drive reaches. The same claim that HOLDS over a leaf answers in
one pair.

Where it comes from was not traced. The verifier's pair is read over the leaf
before the rebuild is asked, so one place to look is whether a cell pair is
offered at all while the radii have width.
