---
id: main-red-the-tie-bar-turned-refuses-departure-across-its-torus-wall-edge
kind: issue
title: main red: the tie bar turned refuses Uncertified Departure on 1v9 x 3v1 across 6v7
status: closed
opened: 2026-12-10
priority: P1
cost: M
closed: 2026-12-13
---


## Finding

`sweep::all a_torus_wall_corner_against_its_cutting_plane::the_tie_bar_turned_is_embedded`
(`crates/sweep/tests/a_torus_wall_corner_against_its_cutting_plane.rs:341`)
is red on main `208b70aec4`, release, found by EMBEDSMOOTH's lane
`embedsmooth/tangent-seam` (2026-12-10) and re-run on a clean worktree
of that main commit:

    the tie bar's T ∪ P turned about a generic axis: Refused(Uncertified { a: FaceKey(1v9), b: FaceKey(3v1), shared: Edge(EdgeKey(6v7)), arm: Departure })

The same refusal on the lane's branch, so not that branch's. Not
bisected.

## 2026-12-13: the same red as EMBEDSMOOTH's row

The same refusal is EMBEDSMOOTH's
`the-tie-bar-turned-refuses-departure-on-main`, bisected there to PR
8821 and fixed on `embedsmooth/tie-bar` (`run_params` reads a run's
share of a coordinate line off the span). This row closes with that
PR.

## Closed (2026-12-13, EMBEDSMOOTH orchestrator)

Fixed by PR 9115 (merged): bisected to PR 8821; `run_params` reads a
run's share of an affine coordinate line off the edge's span, exact at
the vertex. Tracked on `work/embedsmooth/the-tie-bar-turned-refuses-departure-on-main.md`.
