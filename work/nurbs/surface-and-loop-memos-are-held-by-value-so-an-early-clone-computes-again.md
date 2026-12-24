---
id: surface-and-loop-memos-are-held-by-value-so-an-early-clone-computes-again
kind: issue
title: A NURBS surface's and a periodic loop's memos are held by value, so a clone taken before the first read computes them again
status: open
opened: 2026-12-23
priority: P3
cost: C
---


Found by SECT's `sect/projected-certificate-cost` lane (2026-12-23), as
the sweep for the shape of
`work/nurbs/a-curve-cloned-before-its-speed-meters-first-read-computes-them-again.md`.

`NurbsCurve3` and `NurbsCurve2` share one cell per memo among clones.
`NurbsSurface` (`stretch`, `axis_floors`, `area_floor`,
`crates/geom/src/surfaces/nurbs.rs`) and `PeriodicNurbs3` (`scale`,
`projection`, `crates/geom/src/curves/periodic_nurbs.rs`) still hold
theirs as plain `OnceLock`s, so a clone taken before the first read
computes its own. Not measured: the ball and cylinder operations that
lane measured hold no such surface or loop.

What closing it takes: count the repeats on an operation with a spline
wall or a periodic carrier first. If they repeat, the same change as the
curve's (its cells in one shared `Memo`, `memo::session_memo` unchanged)
and the same row.
