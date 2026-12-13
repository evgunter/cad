---
id: an-imported-straight-level-row-is-a-line-section-where-a-native-move-states-the-walls-iso
kind: issue
title: An imported plane × spline-wall section on a straight level row is stated as an Intersection over a Line (level_iso skips straight rows), where the native offset door states the wall's iso: the selectors differ
status: open
opened: 2026-12-13
priority: P3
cost: M
refs: [a-native-plane-wall-section-on-a-level-row-is-described-as-an-intersection]
---


## Finding

Found by lane `embedsmooth/native-iso` (2026-12-13), filed on EXCH's
slate by `docs/prompts/implementer-discipline.md` §6.

`step-import` `build.rs` `level_iso` returns `None` where the level
row reads as the straight map (`recognize_curve::straight_map`), so a
straight level row is stated by the line rung below it: an
`Intersection` over a `Line`, a witness selector. Since
`embedsmooth/native-iso`, `topo`'s offset door states every level row
it derives as the wall's iso (`replace_face` `derive_edge`, over
`offset_derive::WallSection`), straight or not: a straight row is a
row of the wall, known in advance (`docs/DESIGN.md` [edges]), and a
native loft states its straight rims on a chart too. So for a
straight level row the two paths carry different selectors, against
Ev's 2026-10-16 selector ruling (a native body and its imported copy
carry the same one).

Seen in `step-import/tests/imported_loft_rim_offset.rs`: the twisted
loft's four straight rims import as `Intersection`s over lines; after
`replace_face_offset` moves the cap, the same rows at `z = 0.95` are
the walls' isos.

## What is needed

`level_iso` states a straight level row as the wall's iso too (its
carrier the row, or the line with a `Chord` map, as `cap_row` carries
a straight rim), or the ruling's reading for straight rows is settled
otherwise and both paths follow it. Re-pin
`imported_loft_rim_offset`'s import-side assertion with it.
