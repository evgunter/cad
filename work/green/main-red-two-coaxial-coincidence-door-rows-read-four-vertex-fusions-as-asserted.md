---
id: main-red-two-coaxial-coincidence-door-rows-read-four-vertex-fusions-as-asserted
kind: issue
title: main red: two coaxial coincidence_door rows read four vertex fusions as Assert where OneConstruction is pinned
status: open
opened: 2026-12-19
priority: P2
cost: M
---

Found by BOXFINISH's line-pair (PR 9083) re-running its unit row's
failing set on its head. Main's own nightly is red on both rows the
same way, so the move is main's.

## What

`editor-core`'s
`coincidence_door::a_bushing_stacked_on_its_own_axis_glues_its_walls`
(`crates/editor-core/tests/coincidence_door.rs:3055`) and
`coincidence_door::two_copies_on_one_axis_glue_their_walls_on_one_axis`:
four of the eight `OnCarrier VertexFusion` rows read
`unproven/Numeric/Assert` where the pin has
`unproven/Numeric/OneConstruction`; every other row matches.

Red in main's nightly 50448586029 (main at `819bd42a26`, 2026-12-19),
in every suite job that runs the rows, with the same left side. Both
rows were green on 2026-12-13 (line-pair's probe 49073829087 ran them
on a tree merged with main of that day). Which merge between moved
them is not yet bisected, nor whether `Assert` or the pin is right.


## Evidence (2026-12-21, from PR 9714's review folds)

`two_copies_on_one_axis_glue_their_walls_on_one_axis` is wider than
"four of the eight `OnCarrier` rows": its eight `OnCarrier
VertexFusion` rows match the pin, and all eight of its `Meet
VertexFusion` rows differ, four reading `unproven/Numeric/Budget` and
four `unproven/Numeric/Assert` where the pin has `OneConstruction`.
Seen so in main's nightly 50585610945 (main at `3cee88e99a`,
2026-12-20, the 1e-12 shard jobs that run the row) and locally on
`coincide/door-names-its-residual` merged with main at `35d1fd1d9a`.
`a_bushing_stacked_on_its_own_axis_glues_its_walls` is as described:
four of its eight `OnCarrier VertexFusion` rows read `Assert`.

## Evidence (2026-12-22, from PR 9525)

The move is older than 2026-12-19: both rows are red in main's nightly
49725999592 (2026-12-16), in every eps lane, and on probe run 50032980160
at main `34b8e0033d` (2026-12-17). With the green reading above, the merge
that moved them landed between 2026-12-13 and 2026-12-16.
`a_bushing_stacked_on_its_own_axis_glues_its_walls` is still red in main's
nightly 50980679397 (main at `3787c9bca9`, 2026-12-22).
