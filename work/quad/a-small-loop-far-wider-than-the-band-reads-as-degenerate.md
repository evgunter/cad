---
id: a-small-loop-far-wider-than-the-band-reads-as-degenerate
kind: issue
title: A small loop thousands of times wider than the band refuses as a face of no area, since its length is bounded far too long
status: open
opened: 2026-12-26
priority: P2
cost: M
---

Measured by the review of PR 11587 at the lane. No Boolean was seen to reach it.

A face's side and a ring's are read as a mean width `2·A/P` against the band
(`mean_width_side`, `crates/geom-brep/src/props/curved.rs`), and `P` is an upper
bound on the boundary's length. A width that reads inside the band is taken to
be there (`PropsError::DegenerateFace`), which an upper bound on `P` does not
show: the true width may be any amount greater.

- A disc of half angle 5e-6 on a ball of radius 1.33 has a loop 4.2e-5 m long,
  whose bound is 2.98 m (`projected_metric_length`,
  `crates/geom-brep/src/props/quad/rotational.rs`). It reads as no area at
  ε 1e-9, though its radius is about 6,700 ε.
- At ε 1e-6, discs of up to 200 ε in radius end so.

Nothing is measured wrong: the face is refused, with a reason that is untrue of
it. Discs of 1e-5 and under were already seen to end so on main (PR 6808's table,
in `a-ring-undecided-at-a-windows-last-round-refuses-a-sign-walk`).

**To fix.** Two halves, and either helps alone.

- Read the sliver where it is proved: with `P` between a lower bound and the
  upper one, a width is in the band only if it is at both. On a sphere the
  isoperimetric inequality gives a lower bound from the area itself,
  `P² ≥ A·(4π − A/r²)`, which is sharp for a disc. A width that is not shown
  either way escalates, and since no round narrows `P` it would refine to the
  lane's floor, which costs rounds that main does not spend.
- Bound a short loop's length as tightly as its size: the bound sums sups of the
  speed over a fixed number of pieces.

**Holes as well as discs** (the review of PR 11666, 2027-01-02, at 1e-6): 49 of
240 caps drawn with up to three holes end `DegenerateFace`. No Boolean reached
it there either.
