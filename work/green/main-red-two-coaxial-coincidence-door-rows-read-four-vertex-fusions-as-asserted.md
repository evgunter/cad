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

