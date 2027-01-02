---
id: tab-from-a-paths-last-field-lands-on-clear-and-enter-empties-the-path
kind: issue
title: Tab from a path's last field goes to Clear, so typing a value, Tab and Enter empties the whole path
status: open
opened: 2027-01-01
priority: P2
cost: E
---


Found by the daily UX drive of 2027-01-01 (a drawer pull: a 4 mm radius bar swept along a U path, 15 mm legs and a 60 mm span joined by two 10 mm bends; a 6 mm radius boss 5 mm tall on one leg's end, mirrored across a datum at the handle's middle and united with the bar; a 1.6 mm radius hole 10 mm deep in each boss), driven at 1400 × 900 with `crates/viewer/examples/drive.rs` on main `c7662963ec` (its viewer code is unchanged since `1d75033cb6`, the build driven).

## Finding

A new path (**Add › New path**) grows by **Add step**, which puts the
keyboard in the new step's first field. On a two-field step such as
`line to` the rhythm `x`, Tab, `y`, Enter works. After a line,
**Add step** writes `continue smoothly` and `line of length`, one
field, with the keyboard in it. The same rhythm there (value, Tab,
value, Enter) moves the keyboard from that field to **Clear**, the next
control (`focus` read `Some("Clear")`), and Enter presses it: every
step goes, and the path reads "the path has no steps yet". No question
is asked. **Undo** brings the steps back.

Pressing **Add step** again after that writes a blank `pick a verb` row
with no field holding the keyboard, and the next Tab, Enter went to the
toolbar's **New…**, which opened the new-document dialog.

`Clear` is drawn first in the foot row on purpose, "so that neither a
chain that closes nor one that is cleared moves a control"
(`crates/viewer/src/pane/profile.rs:1964-1970`). It is drawn by
`widgets::losing`, which guards it against a stray pointer press but
says "The keyboard's presses still reach it"
(`crates/viewer/src/widgets.rs:3925-3946`).

A fix could take **Clear** out of the Tab order, put **Add step** before
it, or make Enter in a step's last field write the step and stop there.

Filed by the daily UX drive.
