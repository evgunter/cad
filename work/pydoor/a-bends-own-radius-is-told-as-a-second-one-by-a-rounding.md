---
id: a-bends-own-radius-is-told-as-a-second-one-by-a-rounding
kind: issue
title: An arc's own radius is told as a second one when the two differ by a rounding, so a bend too tight reads as one that starts off the path
status: open
opened: 2026-12-27
priority: P2
cost: E
---

`path_refusal` (`crates/editor-core/src/eval/wire.rs`, the `PathPlace::Leg`
arm) tells the arc's second radius where
`ratio(turned / drawn) != ratio(T::one())`, with both read by
`Told::about(.., 3)`. `Told` holds the number itself, and three figures are
only how it is spelled, so a ratio one rounding off 1 counts as a second
radius. A bend drawn at 2 mm under a section that reaches 5 mm is then
refused as an arc that "starts off the path's direction there, within the
tolerance, and is so short that the section turns at a radius of 0.002 m",
with the recourse to start it along the path, which it does, where it should
read "the arc of leg 2 bends too tightly".

Seen in `viewer::all sweep_authoring::driven::a_bends_radius_is_typed_where_the_press_leaves_the_keyboard`
(slow set, feature `app`), red at every ε on main `8d9204a1f14`. GREEN
pins it at that stop (`work/green/main-red-a-bends-own-radius-is-told-as-a-second-radius.md`,
closed, says how it was found and which merge brought it).

**Done when** an arc whose two radii are spelled alike is told by its one
radius, and the pin in that row goes red and comes out.

**Band.** P2: the refusal still refuses, and only its words mislead; an
author who follows its recourse is left where they started, which is a GUI
defect nobody has reported yet.
