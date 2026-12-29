---
id: a-drum-joined-with-a-ring-at-its-corner-lost-the-pair-that-shares-one-vertex-alone
kind: issue
title: Two faces of a drum joined with a ring at its corner were Embedded, and refuse at a vertex since the join takes its pairs in another order
status: closed
opened: 2026-12-28
closed: 2026-12-29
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
edges, and so the order they are listed in. Printed in full on both mains, the
end points, carriers and surfaces are equal to the last digit.

PR 9588 did not lose it. It was refused before that merge and after it, in 1,670
splits and then 3,305.

## Which reader

`injective::seam_params`, which gives a side along two arcs of one circle its
parameters. Each of the two faces is read so at the refused vertex, by the two
arcs of the ring's tube that the pair shares there. It read the side by the row
of the arc listed first, and only where the other's row held a whole number of
turns off it **exactly**, asked at the other arc's two ends.

The two rows differ by `4.6e-17`, a rounding. Asked at parameters 4.84 and 6.28
the interval is `±8.9e-16` wide and holds it. Asked at 0 it has no width, and
does not. So with one arc first the side had parameters, and with the other it
had none, no graph was built, and no cell of any size read the vertex: the 40
halvings it spent were not a budget too small.

**Where a loop is entered did the same**, by the same reader: it moves a row by
a lap, which is rounded afresh. Of the ring's 8 starts one certified.

The parameters now hold what each row reads on its own arc, and are refused only
where the rows are decided farther apart than the two bands that tier 3 leaves
them.

**Two experiments.** While tracing it, eight orders of the edges were tried, the
keys' own, its reverse and six shuffles, each the same for both faces: 4 were
`Embedded`, and with the mend all 8 are. The row below asks four, each face's
order as it is or reversed, one face's apart from the other's: 1 of them was, and
all 4 are. It asks the 7 other starts too, of which 1 was.

PRs 11495 and 11539 do not change the answer: main `b50d407f4b0`, which has both,
refuses the pair in 3,269 splits.

Held by `crates/sweep/tests/a_side_along_two_arcs_reads_from_either.rs`: one
verdict under either order of each face's edges and from every start of its
loops, at `f64`. At `Interval` the ring does not build (`NoLane`, no march
carries the slanted cut across it), so the reader's own rows hold it there
(`crates/topo/src/injective/presentation_rows/seam_rows.rs`).
