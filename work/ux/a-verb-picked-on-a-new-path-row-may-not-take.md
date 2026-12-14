---
id: a-verb-picked-on-a-new-path-row-may-not-take
kind: issue
title: in the driver, a verb picked from the menu of a path row added with + left the row at pick a verb
status: open
opened: 2026-12-13
priority: P3
cost: E
---


## Finding

Driving the viewer for PR 9168 (`crates/viewer/examples/drive.rs`):
after "Add path loop", a verb picked for row 0 takes ("angle"), but
after `click "+" 1` and `click "pick a verb"` then `click "line"`, the
dump shows every added row still at "pick a verb" and the run does not
stop, so the click landed on something labelled "line". Not yet known
whether this is a defect or the script's: the label "line" may match a
painting other than the menu item (the verb menu also holds
"line_to"), or the menu may need a frame to open before its item can
be clicked.

## To settle

Drive it once with a `dump` between `click "pick a verb"` and the verb's
click, and see what "line" the driver clicked. If the menu item is not
on screen, it is the script's; if it is and the row stays unpicked, it
is a defect in the path rows' verb menu (`crates/viewer/src/pane/profile.rs`).
