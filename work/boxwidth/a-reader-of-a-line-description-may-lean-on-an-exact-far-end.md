---
id: a-reader-of-a-line-description-may-lean-on-an-exact-far-end
kind: issue
title: A reader that reaches a line description only through eval may lean on s = 1 landing on the far vertex exactly, which no grep finds
status: open
opened: 2026-12-20
priority: P3
cost: M
---


Filed by BOXFINISH's line-edge lane (PR 9641), the blind spot of its
reader sweep.

## Finding

Before PR 9641 a line description's `s = 1` was its far vertex exactly
(the lerp). It is now the stride's far end: the vertex to a few
roundings at `f64`, a box at `Interval` on the quotient arm, a form at
`Sym`. The PR's sweep matched every construction and destructuring of
the old spelling (the compiler does too), plus every `PlacedSegment`
site and every `eval(1)` / `range.at(1)` in `topo`, `geom-brep`,
`sweep` and `step-import` src. It found no production comparison of a
line description's end against a vertex. A generic reader that reaches
a description through `EdgeDescription` (a split's end, a chain join,
a validation tier comparing an edge's end sample to its vertex) cannot
be grepped by type. The full gate suites were green at the PR's head,
but they are the only evidence.

## What would close it

A census of the readers of `MappedCurve::eval` at a range end, by
call graph rather than by grep, each read against what it assumes of
the end. Or a row that splits a placed line edge at its end parameter
and validates the body at `Interval`.
