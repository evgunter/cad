---
id: the-crease-pass-reads-a-line-pieces-slope-at-order-0
kind: issue
title: The sweep's crease pass reads a crease line piece's slope at order 0, so a 1-D critical point with a small second derivative would spend its budget as the osculating node did
status: open
opened: 2026-12-14
priority: P3
cost: M
---


## Found (design fork for PR 9242, 2026-12-14; not measured)

A designer on the nearly-osculating fork (PR 9242) read the regularity sweep's crease pass. That pass is the one that runs along each crease line (`crates/geom-brep/src/pair_section/spline_implicit/sweep.rs`, module doc and the pass near line 313). Its line pieces read `∇φ` along the line through the same order-0 slope (`sweep.rs:520`) that made the nearly-osculating node spend the cell budget.

So a 1-D critical point on a crease, not at a crossing, whose second derivative along the line is small would refine to the floor the same way. Nothing measured it, and no row has such a crease.

## What closes it

First, a row: a crease line touching an implicit partner with a small second derivative along the line. If that row declines, read the piece's slope at second order. That is the 1-D twin of PR 9242's part 3, so reuse that stage's reading once it has landed.
