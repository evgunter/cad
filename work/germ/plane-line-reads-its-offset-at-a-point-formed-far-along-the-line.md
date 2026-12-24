---
id: plane-line-reads-its-offset-at-a-point-formed-far-along-the-line
kind: issue
title: plane_line forms its midpoint as line.origin + line.dir·mid before reading the plane offset, a formula loss on stored data where the line's origin lies far from its run
status: open
opened: 2026-11-22
priority: P2
cost: E
---


Filed by GERM's `germ/plane-pose-far-frame` lane (PR 7411) from its
FULL review.

## Finding

`curve_face::pose::plane_line` (`crates/geom-brep/src/curve_face/pose.rs`,
`plane_line`, the `at_mid` line) reads the line's offset at its run's
middle as `geom::plane_offset(origin, normal, line.origin + line.dir·mid)`.
PR 7411 posed `plane_offset` itself well (`Real::difference_dot`), but the
point `line.origin + line.dir·mid` is formed first, in plain arithmetic:
where the line's stored origin lies far from its run (`|mid|` large),
each coordinate rounds at `ulp(|line.origin| + |mid|)`. The stored
`origin`, `dir` and `mid` determine an exact offset
`n·(origin − o) + mid·(n·dir)`, so on the PR's own premise (stored data
exact) this is a formula loss. The plane door's parallel `offset`
(`curve_face::plane_crossing`, `SpanPlaneMeet::Parallel`) forms the same
point.

## Settles when

The offset at the middle is formed from the stored terms without
forming the point: `n·(origin − o)` through `difference_dot`, plus
`mid·(n·dir)` with its product error-free. Measured by a far-origin row
at ε 1e-12 against an exact oracle.

## Read again (BOXFINISH, PR 10738, 2026-12-24)

`plane_line` no longer forms the point. It reads the line's height with
`within_band::line_height`, `(origin − o)·n + (d·n)·t`, and so do the ends
that `cross` reads. **That does not settle this row.** Of 20,000 random
lines a case, each run beside the plane, the largest error at `f64` against
exact rationals:

| | formed point | `line_height` |
|---|---|---|
| the line's origin 900 m from its run | 7.8e-14 m | 1.5e-13 m |
| the whole scene 900 m from the world's origin | 9.1e-14 m | 6.1e-16 m |

So the far scene is cured, and the far-stored origin is not: there both terms
are 900 m long and cancel. An exact `(origin − o)·n` alone leaves 7.9e-14 m,
which is `d·n`'s own rounding times `t`. Both products have to be error-free.
All of it stands under the least ε, 1.37e-12.
