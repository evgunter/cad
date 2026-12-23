---
id: nothing-shows-how-to-add-a-paths-next-step
kind: issue
title: a path with a start point shows no way to add its next step, which is inside the menu of the row's ☰
status: closed
opened: 2026-12-23
priority: P1
cost: E
branch: ux/path-steps
closed: 2026-12-23
pr: 10080
---


## Finding

Driven at 1280×800 on main `0561d22df` (exploratory drive 3), from a fresh start each time, and replayed with the same result on `4e28e7d0e`.

```text
window 1280 800
click "Add"
click "New profile"
settle
click "Add path loop"
settle
click "pick a verb"
click "start at"
settle
dump
```

The pane now holds one row (`☰ 0 start at x = 0 y = 0`), then `Clear`,
the three add-loop buttons, and "loop 0 is not closed: its last row has to
end at "Start (close)"; nothing is drawn until every loop has a side with
both its ends written". None of them says how to add a row. The way is `☰`,
then `Insert step after`. The ☰'s hover does say it ("click for insert,
remove and its values' doors"), to someone who rests on it.

It was found here at the first guess. A person who guesses that a path is
drawn in the picture clicks there instead, and loses what they have
(`a-door-refused-draft-has-three-stale-behaviours`).

It is also paid once a point: ☰, `Insert step after`, `pick a verb`,
`line to`, then the two numbers. The knob's outline of eight corners took
eight rounds of that, about fifty presses.

## What would close it

A visible `Add step` after the last row of an open chain, with the last
verb already picked. The menu's words are in
`crates/viewer/src/pane/profile.rs` (`INSERT_AFTER`).

## Met by a second drive on the same day

A drive of other parts stopped at the same place, on the same screen. Its
reading: the message says what the loop lacks, and nothing says how to give
it, and the ☰ looks like a drag handle, whose hover starts "drag to move this
step". It asks that the message name the control too.

## Band

P1: it is the second click of a first drawn profile, any part that is not a
circle or a rectangle needs it, and two drives in two were stopped by it.

## Closed (2026-12-23)

PR 10080. An open path has **Add step** under its last row. It writes the last step's verb again, or a line where that verb cannot follow or would be refused, and puts the keyboard in the new row's first number. The knob's eight corners take 14 presses, where they took 46.
