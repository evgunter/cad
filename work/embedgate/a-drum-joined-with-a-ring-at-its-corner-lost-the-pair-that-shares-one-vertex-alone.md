---
id: a-drum-joined-with-a-ring-at-its-corner-lost-the-pair-that-shares-one-vertex-alone
kind: issue
title: The pair of faces sharing one vertex alone, on a drum joined with a ring at its corner, was Embedded and now refuses
status: open
opened: 2026-12-28
priority: P1
---

## Finding

**Main certified this pair, and no longer does**: lost between main
`b077d375014` and main `d07c30b2d78`. It is a valid body, and the pair asked
alone refuses on it, so no change to another pair can free the whole.

The body is a drum of radius 0.5, cut by a slanted plane, joined with a ring
of radii 0.3 and 0.05 that crosses the slanted rim 1 mm deep. It is the
"corner, 1 mm deep" body, `∪`, of
`crates/sweep/tests/ellipse_torus.rs` (`a_torus_crossing_the_rim_builds_every_op`,
`corner_torus(0.3, 0.05, 1.05, -1e-3)`).

The pair shares one vertex and no edge. Asked with `clearance::embedded` on
the two faces alone, `f64`, ε 1e-9, depth 40, 65,536 pairs:

| main | verdict | splits | discharged | certified | abandoned |
|---|---|---|---|---|---|
| `b077d375014` | `Embedded` | 1,393 | 1,396 | 399 | 0 |
| `d07c30b2d78` | `Departure` at the vertex, depth 40 spent | 3,305 | 3,240 | 1,048 | 67 |

The faces are `4v3` and `7v7` on the first and `3v5` and `6v7` on the second,
matched by the receipts of the other pairs.

**What it holds back.** The whole body refuses on main for this pair and for
two pairs across an edge. PR 10438 embeds those two, and on
`b077d375014` with that PR the whole body was `Embedded`, in 4,634 splits. On
`d07c30b2d78` with it, only this pair refuses.

## Not known yet

Which merge lost it. PR 9588 is the first asked, since it rewrote the corner
readings and what they concede to rounding; 10399, 12010 and 10586 merged after
it, and 10808, 11171 and 11444 before it.

**Closes when** the pair is `Embedded` again with a row that holds it, or when
the row says which rule refuses it and why that rule should.
