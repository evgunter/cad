---
id: a-spline-pairs-side-crossing-is-settled-by-its-residual-alone
kind: issue
title: A spline pair's side crossing is settled by its residual alone, so a shallow one may stand past eps from its root
status: open
opened: 2026-12-23
priority: P3
cost: E
---

Filed by the `sectarms/side-end-one-ladder` lane, from reading and not
from a pose.

## What

`ssi::pair`'s `settle_crossing` (`crates/geom-brep/src/ssi/pair.rs:613`)
stops its Newton at the first state whose residual is within the
settling tolerance, ε/100. Where the pair crosses the side at a small
sine that places the crossing only to the tolerance over the sine: at a
sine of 2.4e-3 about 4 ε along the side.

A wall's side against an implicit partner had the same rule, and an arc
that began there was certified to stop short of its end
(`a-side-end-the-arithmetic-cannot-place-within-eps-refuses-after-every-rung`).
There the root is now taken past the tolerance, while the residual falls
(`ssi::section::place_implicit_root`). In the pair lane limb 3 reads the
arc's end in ℝ⁴ (`ssi::four`), and what it answers from such a crossing
was not measured. A refusal is the most it could cost: an end is still
placed only on what limb 3 certifies.

## Done when

A pair of spline walls that cross a side at a sine under a hundredth is
read, or a row shows why its end does not need the root.
