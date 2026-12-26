---
id: main-red-a-bends-own-radius-is-told-as-a-second-radius
kind: issue
title: Main red (viewer, slow set): an arc's own radius is told as a second one when the two differ by a rounding
status: open
opened: 2026-12-26
priority: P1
cost: E
---

## What

`viewer::all sweep_authoring::driven::a_bends_radius_is_typed_where_the_press_leaves_the_keyboard`
(slow set, feature `app`) is red on main at `6ca31ed8e1a`, at the default ε.
It bends a path at a radius of 2 mm under a section that reaches 5 mm, and
wants "the arc of leg 2 bends too tightly". The refusal says instead that the
arc

> is drawn with a radius of 0.002 m, but it starts off the path's direction
> there, within the tolerance, and is so short that the section turns at a
> radius of 0.002 m to follow the path

and asks for the arc to start along the path's direction, which it does.

`path_refusal` (`crates/editor-core/src/eval/wire.rs`) tells the second radius
where `ratio(turned / drawn) != ratio(T::one())`, with both read by
`Told::about(.., 3)`. That compares two `Told`s, and `Told` holds the number
itself: the three figures are how it is spelled and not what it equals. So a
ratio one rounding off 1 is a second radius. Read from the code, not stepped
through. The comparison came with `b3dba53c5eb` (PR 11479).

## Done when

An arc whose two radii are spelled alike is told by its one radius, and the
row passes.

Found by NEWVERBS, PR 10708, whose merge of main has the same red.
