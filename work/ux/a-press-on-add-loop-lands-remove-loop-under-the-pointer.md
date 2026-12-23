---
id: a-press-on-add-loop-lands-remove-loop-under-the-pointer
kind: issue
title: pressing Add circle loop puts the new loop's Remove loop under the pointer, so a second press takes the loop off again
status: closed
opened: 2026-12-23
priority: P2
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
click "Add circle loop"
settle
clickat 892 322
settle
dump
```

The add buttons sit under the last loop, and a loop is inserted above
them. The new loop's `Remove loop` arrives exactly where the button was.
On a profile that holds the plate's rectangle, four presses on that spot,
which is how a person starts on four holes, leave the rectangle alone: add,
remove, add, remove.
Nothing says so.

A double click is safe (`dclick "Add circle loop"` leaves the loop). It is
the next deliberate press that removes it. Undo brings the loop back.

The same class, once per feature: `Extrude` on a profile puts `Delete`
under the pointer, so pressing twice, slowly, makes the body and deletes
it. The pane says `Extrude 1 deleted` there.

## Band

P2: the first part of the program meets it, but it is seen and undone.

## What would close it

The press's own place holds nothing that takes back what it did: the add
row above the loops, or `Remove loop` at a loop's right end. README,
*Nothing moves under the pointer* (`crates/viewer/README.md`) is the rule.
The button is `REMOVE_LOOP` in `crates/viewer/src/pane/profile.rs`.

## Closed (2026-12-23)

PR 10080. The add-loop buttons stand above the loops, so a new loop does not move them. A button that loses something waits, faded, where it came to stand under a pointer that was there already (`widgets::losing`, `widgets::arrival`), and a press on it says why.
