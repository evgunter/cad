---
id: a-verb-picked-on-a-new-path-row-may-not-take
kind: issue
title: in the driver, a verb picked from the menu of a path row added with + left the row at pick a verb
status: closed
opened: 2026-12-13
closed: 2026-12-23
pr: 10058
branch: ux/typed-zero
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

## Settled (2026-12-23): the script's

Driven with a dump between the two clicks, in the same state: a path
loop whose row 0 is "head at angle" and an added row at "pick a verb"
(a row is added from the step's menu now, "Insert step after"). The
menu is open and the choice is on screen, greyed out. A path that has a
direction and no start yet takes no line, and the choice says so on
hover: "line of length is not well-typed here — the tip is a bound
direction with no position yet". The driver clicks it, nothing happens,
and the row stays at "pick a verb". A choice that is live there ("anchor
side at") takes at once, and "line of length" takes on the row after it.

The driver's `click` can also hit a painting the script did not mean:
it takes the first run of that exact text, and an earlier row's verb
control reads the same as the menu's choice, so with a "line to" row on
the path `click "line to"` opens that row's menu. Both are
`the-driver-clicks-a-greyed-out-control-without-a-word`.
