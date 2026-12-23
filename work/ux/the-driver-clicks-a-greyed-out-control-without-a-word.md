---
id: the-driver-clicks-a-greyed-out-control-without-a-word
kind: issue
title: the script driver clicks a greyed-out control, or a row's own label in place of a menu's choice, and says nothing
status: closed
opened: 2026-12-23
priority: P4
cost: E
branch: ux/keyboard-menu
closed: 2026-12-23
pr: 10089
---

## Finding

Found settling `a-verb-picked-on-a-new-path-row-may-not-take`, whose
report was the script's and took a dump to tell from a defect.
`Driver::click` (`crates/viewer/src/app/drive.rs`):

- **A greyed-out control is clicked and nothing is said.** The run is on
  screen, so `find` answers it, the click does nothing, and the script
  goes on as if it had. On a path of "head at angle" alone, `click "line
  of length"` in the verb menu of the next row does this.
- **The first run of that exact text is taken.** With a "line to" row on
  the path, `click "line to"` in a later row's open menu clicks the
  earlier row's verb control, painted first. `click "line to" 1` is the
  menu's.

A click on a control that is off could stop the run, as one on a label
that is not on screen does, and a label painted more than once could be
said when the script gives no index.
