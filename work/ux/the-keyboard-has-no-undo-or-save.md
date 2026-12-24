---
id: the-keyboard-has-no-undo-or-save
kind: issue
title: Ctrl+Z, Ctrl+Shift+Z and Ctrl+S do nothing, and nothing says so
status: closed
opened: 2026-12-23
priority: P2
cost: E
branch: ux/undo-keys
closed: 2026-12-23
pr: 10087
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
key Z ctrl
settle
dump
key S ctrl
settle
dump
```

The loop is still there after Ctrl+Z, with the keyboard in no field, and
Ctrl+S saves nothing and says nothing. The toolbar's Undo takes the loop
back. Ctrl+Shift+Z after that brings nothing back, and the Redo button does. The buttons' hovers and the Controls window name no keys.

Ctrl+Z is what a person presses at their first mistake. A person who does
not look at the picture afterwards goes on working over the mistake.

## Where it comes from

No key reaches `SessionOp::Undo`: a search of `crates/viewer/src` for
`consume_key` and `consume_shortcut` finds nothing, and the `Key::Z` it
would need is not in the tree. The driver sets both `ctrl` and `command`
for `ctrl`, so the modifier is not the script's.

## What would close it

Undo, Redo, Save, Open and New on their usual keys (⌘ on a Mac), each said
on its button's hover. Where a text field has the keyboard, the field's
own undo goes first.

## Band

P2: everyone meets it at once, and the Undo button is a way past it.

## Closed (2026-12-23)

PR 10087. Ctrl+N, O, S, Shift+S, Z, Shift+Z and Y (⌘ on a Mac) press the toolbar's buttons, and each button's hover says its keys. What a person did is done in the order they did it, however much of it one slow frame brings.
