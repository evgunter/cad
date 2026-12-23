---
id: no-menu-or-hover-says-where-a-mate-is-made
kind: issue
title: the word "mate" is on no menu and in no hover: it is inside "edit placement" on the selected copy
status: closed
opened: 2026-12-23
priority: P2
cost: E
refs: [a-coaxial-mate-has-no-visible-path]
branch: ux/mate-sense
closed: 2026-12-23
pr: 10093
---

## Finding

Driven at 1280×800 on main `42c927aa7` (exploratory drive 3, things made of several bodies), from a fresh start each time.

With two bodies that should be joined, a person who knows assemblies looks
for "mate", "joint" or "constraint". `Assemble` holds `Add part…` and
`Place…`. Neither the menu, nor `Place…`, nor `edit placement` in the pane
has any hover text. Mates are made in what `edit placement` opens, and the
word is first seen there. It took three guesses here: the menu, `Place…`,
then the pane's button.

The two files are made by the scripts in `the-offer-to-move-an-added-part-into-the-world-raises-an-alarm`.

```text
window 1280 800
open a1/plate.pncad
settle
click "Assemble"
click "Add part…"
settle
click "add" 0
settle
click "Assemble"
settle
hover "Place…"
dump
key Escape
settle
hover "edit placement"
dump
```

Once inside, it is good: a click on the pin's side and one on the hole's
wall make the axis mate, and each kind's hover says what it does.

## What would close it

A hover on `Place…` and on `edit placement` that says "mates and offsets:
where this copy stands", or a **Mate…** entry under `Assemble` that opens
the editor on the selected copy.

## Band

P2: it is met once by everybody who makes a first assembly, and is found by
trying.

## Closed (2026-12-23)

PR 10093. **Place…** and **edit placement** say on hover that mates are made there.
