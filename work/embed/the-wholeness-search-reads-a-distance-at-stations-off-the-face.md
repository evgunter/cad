---
id: the-wholeness-search-reads-a-distance-at-stations-off-the-face
kind: issue
title: The wholeness search reads a full distance at every station off its face, so a search that never finds the face costs its two budgets multiplied
status: open
opened: 2026-12-23
priority: P3
cost: E
---

## Finding

`a_point_clear_of` (`crates/topo/src/clearance/part_distance.rs`) reads
each cell's station against the other face (`distance_to_face`), whether
or not the station is on its own face. Only one on the face can be the
witness. Off it the reading serves one thing: a station found within the
band tightens the cell's bound.

A reading takes up to `RUN_CUTS` cuts and the search up to
`WITNESS_CELLS` stations, 4,096 each. Where no station is ever placed on
the face the two multiply. Measured on
`germ_sphere_no_crossings::a_ball_against_a_cone_face_is_the_section_passs`
(`embedgate/gate` `9053a00a6d`): the intersection's search had not ended
after 1,300 s. The stations close in on the shared edge, where each
spends all its cuts. With no distance read off the face the same search
ends in 2.4 s, at `WitnessCells`.

That body's own cause is another row's: its cone face, bounded by a
spline, places no point
(`the-walk-drops-no-cell-of-a-cylinder-or-cone-face-a-spline-edge-bounds`),
and with that reading its search ends after 14 stations. This row is the
cost any other failing search would meet.

**To weigh.** Skipping the reading drops the tightened bound, so a face
wholly within the band might refuse at `WitnessCells` and not as within
the band. Not measured.
