---
id: a-bends-own-radius-is-told-as-a-second-one-by-a-rounding
kind: issue
title: An arc's own radius is told as a second one when the two differ by a rounding, so a bend too tight reads as one that starts off the path
status: closed
opened: 2026-12-27
priority: P1
cost: E
closed: 2027-01-02
pr: 12551
branch: ux/tight-bend-refusal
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

**Band.** P1, from P2 on 2026-12-29: Ev met the misleading sentence in ordinary
use of the viewer, with both radii told as 0.00625 m, and could not tell what
was wrong (`work/ux/a-bend-too-tight-for-its-section-reads-as-an-arc-off-the-path.md`).
The refusal still refuses, and only its words mislead; an author who follows its
recourse is left where they started.

## Closed (2027-01-02)

Closed by UX with `ux/a-bend-too-tight-for-its-section-reads-as-an-arc-off-the-path`,
whose sentence it chose. `path_refusal` compares the ratio's three-figure
spelling with 1's, not two `Told`s, so a ratio a rounding off 1 carries no
turned radius (comparing the radii's own spellings would split at a
rounding tie, 1.235 mm against a hair above it). And
`PathSweepRefusal::write_bend` (`crates/editor-core/src/eval/mod.rs`) tells
a turned radius only where it spells apart from the drawn one in the
reader's notation. The pin in
`sweep_authoring::driven::a_bends_radius_is_typed_where_the_press_leaves_the_keyboard`
came out, and the row asserts the bend-too-tight sentence.
`a_document_sweeps_along_its_path::a_turned_radius_spelled_as_the_drawn_one_is_told_once`
holds it in metres and inches.
