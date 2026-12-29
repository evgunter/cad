---
id: a-long-hyperbolas-one-span-is-meshed-in-proportion-to-its-weight
kind: issue
title: A long hyperbola's one span is meshed in proportion to its weight
status: open
opened: 2026-12-24
priority: P2
cost: M
---

## What

A hyperbola's arc is one rational quadratic span of weight `cosh h`, `h` half
its hyperbolic length (`crates/geom-brep/src/intersect/conic_arc.rs`). An edge
on it is chorded at one parameter step, sized by the greatest second
derivative over the span (`crates/mesh/src/chords.rs` `nurbs_chord_count`).
The parameter runs fastest at the span's ends, so nearly all the chords in the
middle are far finer than asked. The points grow with the weight; the error does not.

A window about the vertex, its chord 1 m, at 1 mm:

| weight | points | points if cut to spans of weight under sqrt 2, each at its own step |
|---|---|---|
| 1.4 | 25 | 25 |
| 4 | 98 | 38 |
| 10 | 259 | 54 |
| 100 | 2,653 | 64 |
| 1000 | 26,585 | 60 |

A three-quarter frustum 2 high on a base of radius 1, hollowed, reaches these:

| top radius, wall | weight | the whole mesh's points at 1e-3 |
|---|---|---|
| 0.2, 0.02 | 1.36 | 2,227 |
| 0.15, 0.02 | 1.52 | 2,395 |
| 0.02, 0.004 | 3.86 | 7,065 |
| 0.004, 0.0004 | 8.20 | 30,337 |

## What is owed

A schedule that follows the span's own speed: cut the parameter where the
bound falls (`accel_upper_bound_over` reads it over a run), each piece at its
own step. The carrier stays one span: a knot inside it reads as a crease.

- 2026-12-26 — moved from CHORD to TESSLANE by `git mv` when the kernel/mesh tracks merged (`docs/doc-ledger/chord-and-tesslie-merge-into-tesslane.md`), id and body unchanged.

## 2026-12-25: a hyperbola's arc is cut to even spans

PR 10418 mints the hyperbola on simple inner knots (`C¹`, so no crease), whose
spans weigh at most 1.25 each. The whole mesh of the three-quarter frustum at
1e-3, against the table above:

| top radius, wall | points |
|---|---|
| 0.2, 0.02 | 2,037 |
| 0.15, 0.02 | 2,105 |
| 0.02, 0.004 | 2,685 |
| 0.004, 0.0004 | 2,953 |

An edge is still chorded at one step, its fastest span's
(`work/tesslane/a-spline-edge-is-chorded-at-its-fastest-spans-step.md`).
