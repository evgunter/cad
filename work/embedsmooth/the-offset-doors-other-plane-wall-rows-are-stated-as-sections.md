---
id: the-offset-doors-other-plane-wall-rows-are-stated-as-sections
kind: issue
title: Two offset-door statements of a plane × spline-wall edge that may be the wall's row still take a witness — a moved plane on a non-level wall's boundary row (the Side arm), and an Intersection edge transported beside a wall that holds the move
status: open
opened: 2026-12-13
priority: P3
cost: M
refs: [a-native-plane-wall-section-on-a-level-row-is-described-as-an-intersection]
---


## Finding 1: the `Side` arm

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

### What is needed

The `Side` arm answers its row as the wall's iso (`IsoLine` on the
boundary coordinate, on the row's own parameter or run back), and
`derive_edge` states it as it states a level row. Witness first: the
arm is reached where a moved plane lands on a boundary row of a wall
whose other rows are not level (a wall's far rim lying in the moved
plane, or a plane moved together with another chart), and no committed
row is known to reach it; find one at a rational and a polynomial row,
or show the arm unreachable from a move and say so here.

## Finding 2: an `Intersection` transported beside a wall that holds the move

Read from the code by the same lane. `replace_face.rs` `plan_edge`
derives a wall's `IsoLine` beside a moved plane (so it is restated at
the new level), but an edge already described as the pair's
`Intersection` beside a moved plane whose spline neighbour holds the
move (`holds_the_move`) still takes the transport shortcut and its
`EdgeDescription::Intersection` arm restates it with a `Witness` at the
transported carrier's middle. Where the wall's rows are level, that
edge is the wall's row at the new level, known in advance. Not routed
to `derive_edge` here because, where the wall's rows are not level,
the derivation marches and the exact transported carrier would be
traded for a fitted one. Reached by an imported straight rim
(EXCH's `an-imported-straight-level-row-is-a-line-section-where-a-native-move-states-the-walls-iso`)
on a wall extruded along the cap's normal.

### What is needed

Ask `level_row` there first: where it answers, state the wall's iso
(derive, or restate the transported carrier on the row); where it does
not, keep the transport. Witness first.
