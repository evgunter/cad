---
id: a-drum-joined-with-a-ring-at-its-corner-lost-the-pair-that-shares-one-vertex-alone
kind: issue
title: Two faces of a drum joined with a ring at its corner were Embedded, and refuse at a vertex since the join takes its pairs in another order
status: open
opened: 2026-12-28
priority: P1
---

## Finding

**Main certified this pair, and no longer does**: lost with PR 11156 (merge
`bd104e0bf97`). The main before it, `0baf723a35c`, certifies the pair, and the
merge refuses it. It is a valid body, and the pair asked
alone refuses on it, so no change to another pair can free the whole.

The body is a drum of radius 0.5, cut by a slanted plane, joined with a ring
of radii 0.3 and 0.05 that crosses the slanted rim 1 mm deep. It is the
"corner, 1 mm deep" body, `∪`, of
`crates/sweep/tests/ellipse_torus.rs` (`a_torus_crossing_the_rim_builds_every_op`,
`corner_torus(0.3, 0.05, 1.05, -1e-3)`).

The two faces share three edges and four vertices, and the refusal is at one of
the vertices, in cells that reach none of the edges they share. Asked with `clearance::embedded` on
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

## What lost it

PR 11156 changes no reader. It changes which pairs a boolean's join takes and in
what order (`crates/topo/src/boolean/join.rs`). The union is the same after it: the
same 16 edges between the same vertices, compared to 1e-4 m on `0baf723a35c` and
on a head with main `b50d407f4b0`. What differs is the keys of its faces and
edges, and so the order they are listed in. So a valid body's answer hangs on
that order, or on digits below 1e-4 m.

PR 9588 did not lose it. It was refused before that merge and after it, in 1,670
splits and then 3,305.

## Not known yet

- Which of the two it hangs on: the order of the keys, or the last digits. To
  tell them apart, print the coordinates in full on both, and if they agree, list
  the body's faces and edges in the other order. If it is the order, the reader
  that takes it is the fault, and any edit upstream can move a verdict.

PRs 11495 and 11539 do not change the answer: main `b50d407f4b0`, which has both,
refuses the pair in 3,269 splits.

**Closes when** the pair is `Embedded` again with a row that holds it, or when
the row says which rule refuses it and why that rule should.
