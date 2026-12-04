---
id: a-held-step-row-runs-past-a-side-panes-edge
kind: issue
title: A held point step's row runs past a side pane's edge
status: open
opened: 2026-12-04
---

A profile editor's held step row is one `ui.horizontal` that does not
wrap (`crates/viewer/src/pane/profile.rs:937`): the step's index, its
four step controls, the verb picker, the target picker
(`crates/viewer/src/widgets.rs:1733`, 152 points wide), then the
point's `x` and `y` fields and the written-unit picker
(`point_args`, `crates/viewer/src/widgets.rs:1684`). In the headless
harness's Properties pane, about 544 points wide, the fields start
about 412 points in. That leaves about 132 points for two fields of
`NumberField::room` each (a name and 12 glyphs) and a picker of
`UNIT_PICKER_WIDTH` (72 points). So the picker lands past the pane's
edge when every argument is a plain number.

A review probe on PR 8174 showed it: the short case, `x = w`, already
put the picker's `m` at 1594–1605 against a clip of 1600. Since PR 8174
a literal field's head reads `x = ` rather than `x `, which takes about
two glyphs more per field.

`a_driven_argument_keeps_its_rows_other_fields_inside_the_pane`
(`crates/viewer/src/app.rs`) therefore compares a driven row with its
literal self instead of with the pane's edge. Once a held row fits the
pane, it can assert the pane's edge.

Ways out: wrap the arguments onto their own line under the step's
controls when the row lacks the room, or give the fields the row's
leftover width (`pane::properties`' `left_after` does this for a lone
slot field). Either is a layout decision for the step row.
