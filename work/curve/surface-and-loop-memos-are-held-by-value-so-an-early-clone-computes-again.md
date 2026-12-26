---
id: surface-and-loop-memos-are-held-by-value-so-an-early-clone-computes-again
kind: issue
title: A NURBS surface's memos are held by value, so a clone taken before the first read computes them again
status: open
opened: 2026-12-23
priority: P3
cost: C
---


Found by SECT's `sect/projected-certificate-cost` lane (2026-12-23), as
the sweep for the shape of
`work/nurbs/a-curve-cloned-before-its-speed-meters-first-read-computes-them-again.md`.

`NurbsCurve3`, `NurbsCurve2` and, since PR 10297, `PeriodicNurbs3` share
one cell per memo among clones. `NurbsSurface` (`stretch`, `axis_floors`,
`area_floor`, `crates/geom/src/surfaces/nurbs.rs`) still holds its own as
plain `OnceLock`s, so a clone taken before the first read computes its
own. Not measured: the ball and cylinder operations that lane measured
hold no such surface.

What closing it takes: count the repeats on an operation with a spline
wall first. If they repeat, the same change as the
curve's (its cells in one shared `Memo`, `memo::session_memo` unchanged)
and the same row.
