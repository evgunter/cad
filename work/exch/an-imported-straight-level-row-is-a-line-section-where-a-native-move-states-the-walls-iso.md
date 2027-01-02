---
id: an-imported-straight-level-row-is-a-line-section-where-a-native-move-states-the-walls-iso
kind: issue
title: An imported plane × spline-wall section on a straight level row is stated as an Intersection over a Line (level_iso skips straight rows), where the native offset door states the wall's iso: the selectors differ
status: open
opened: 2026-12-13
priority: P2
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
native loft states its straight rims on a chart too. On main before
that PR (9132) both paths stated a straight level row as a `Witness`
`Intersection` and agreed; that PR opened the disagreement by moving
the native side. The ruling sides with the iso (Ev, 2026-10-16,
`docs/DESIGN.md` [edges] and [intrinsic.meaning]): the question is
whether the curve is known in advance, and a straight row of the wall
is, so skipping it on straightness is a proxy. The importer owes it,
and is already split three ways on the class: `cap_row` states a
straight rational boundary rim as the iso, `level_iso` states curved
level rows as the iso, and a straight level row takes the line rung's
witness. P2 with its curved twin
(`a-native-plane-wall-section-on-a-level-row-is-described-as-an-intersection`).

Seen in `step-import/tests/imported_loft_rim_offset.rs`: the twisted
loft's four straight rims import as `Intersection`s over lines; after
`replace_face_offset` moves the cap, the same rows at `z = 0.95` are
the walls' isos.

## What is needed

`level_iso` states a straight level row as the wall's iso too (its
carrier the row, or the line with a `Chord` map, as `cap_row` carries
a straight rim; which carrier is not a selector question). Re-pin
`imported_loft_rim_offset`'s import-side assertion with it.

## Read 2026-12-26 (nothing run)

Still so on main: `level_iso` (`crates/step-import/src/build.rs`) returns `None`
where `recognize_curve::straight_map` answers for the row, and its doc says "the
line rung below states it". Everything after that test (`column_carrier`,
`on_description`, the `IsoMap`) reads the row as a spline and does not ask whether
it is straight, so carrying the row itself needs only the test and the doc
removed; carrying the line with a `Chord` map needs a second arm.
