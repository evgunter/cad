---
id: enter-on-a-number-field-reached-by-tab-drops-the-keyboard
kind: issue
title: Enter on a number field that Tab reached drops the keyboard, and the number typed next is lost
status: closed
opened: 2026-12-23
priority: P2
cost: E
branch: ux/small-ends
closed: 2026-12-23
pr: 10098
---

## Finding

From an exploratory drive on 2026-12-23 (`crates/viewer/examples/drive.rs`,
1280×800, main at `0561d22df`) that made a block with a rounded edge by
keyboard alone, in 96 key presses.

- Enter on a number field that Tab has reached does not open it. It drops the
  keyboard, and the number typed next is lost. Typing without Enter works.
- Enter in a number field lands the value and leaves the keyboard on nothing
  (`focus` prints `None`), so the next Tab starts again at `New…`. Tab lands
  the value too, and moves on.

## What would close it

Enter on a field that has the keyboard opens it. After Enter lands a value,
Tab goes on from that field.

## Band

P2: a value typed is lost without a word, for anyone who works by keyboard.

## Closed (2026-12-23)

PR 10098. Enter on a value that Tab reached opens it with its text selected, and Tab goes on from the field that Enter left. The rule is one, for every text field in the window.
