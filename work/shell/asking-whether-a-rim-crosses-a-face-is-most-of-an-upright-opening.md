---
id: asking-whether-a-rim-crosses-a-face-is-most-of-an-upright-opening
kind: issue
title: Asking whether a rim's ends cross another face is most of the time of an opening whose walls stand upright
status: open
opened: 2026-12-25
priority: P2
cost: M
refs: [a-wall-does-not-end-square-at-an-opening]
---

## Finding

`rims_clear` (`crates/topo/src/shell.rs`) asks `clearance::embedded` of each
end of an opened shell with each face whose box meets its own. A flat rim round
an upright box shares an edge with every wall beside it, so it is asked with all
of them, although none can cross it.

A 60 × 40 × 30 mm box, opened at its top at `t` = 2 mm. Release build, median of
seven:

| | with the check | main at `62b8bc499b` |
|---|---|---|
| sharp edges | 9 ms | 3 ms |
| upright edges rounded at 4 mm | 92 ms | 14 ms |

21 of 24 stacks sampled in the run were inside `clearance::embedded`.

## What may help

A flat end and a face that lies wholly on one side of its plane cannot cross.
A face's edges and its surface's kind settle that for the walls of an upright
opening, with no cells.

## Done when

The rounded box opens in a time comparable with main's, and
`shell_square_ends::an_end_that_runs_into_the_body_refuses` still holds.
