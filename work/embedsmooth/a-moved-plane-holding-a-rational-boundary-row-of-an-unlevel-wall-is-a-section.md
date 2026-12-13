---
id: a-moved-plane-holding-a-rational-boundary-row-of-an-unlevel-wall-is-a-section
kind: issue
title: A moved plane holding the boundary row of a wall whose rows are not level states the row as an Intersection, where the import states a rational boundary row as the wall's iso (cap_row)
status: open
opened: 2026-12-13
priority: P3
cost: M
refs: [a-native-plane-wall-section-on-a-level-row-is-described-as-an-intersection]
---


## Finding

Read from the code by lane `embedsmooth/native-iso` (2026-12-13), not
run on a body.

`topo` `offset_derive.rs` `plane_wall_section`: where the wall's rows
are not all level, the section is read by `ImplicitSection`, and where
the old edge's middle settles in a `Side` region the carrier is the
wall's exact boundary row (`wall_row`). That row is known in advance,
but `WallSection` carries no iso for it (only `level_row`'s answer
does), so `replace_face`'s `derive_edge` states the moved edge as the
pair's `Intersection`. The import states a plane-held boundary row of a
rational wall as the wall's iso before it asks the section
(`step-import` `build.rs` `cap_row`, `rational_only`), so for a rational
row the native and imported selectors differ (Ev's 2026-10-16 selector
ruling); for a polynomial row both take the section.

## What is needed

The `Side` arm answers its row as the wall's iso (`IsoLine` on the
boundary coordinate, on the row's own parameter or run back), and
`derive_edge` states it as it states a level row. Witness first: the
arm is reached where a moved plane lands on a boundary row of a wall
whose other rows are not level (a wall's far rim lying in the moved
plane, or a plane moved together with another chart), and no committed
row is known to reach it; find one at a rational and a polynomial row,
or show the arm unreachable from a move and say so here.
