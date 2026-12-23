---
id: the-spaces-of-two-added-parts-are-both-called-space
kind: issue
title: two parts added one after the other each stand in a space called "Space", so a refused mate reads "mate 1's to is in Space; this placement is into Space"
status: closed
opened: 2026-12-23
priority: P2
cost: E
branch: ux/mate-sense
closed: 2026-12-23
pr: 10093
---

## Finding

Driven at 1280×800 on main `42c927aa7` (exploratory drive 3, things made of several bodies), from a fresh start each time. The two files are made by the scripts in `the-offer-to-move-an-added-part-into-the-world-raises-an-alarm`.

Add the same part twice, then mate the second to the first before either is
in the world. The panel says "Place: mate 1's to is in Space; this placement
is into Space, not the world", over a button `Into Space`. The two spaces
are different ones with one name. The sentence reads as saying that nothing
is wrong. Pressing the button is right, and the pin jumps to its place.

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
click "Add part…"
settle
click "add" 0
settle
click "Zoom to fit"
settle
click "edit placement"
settle
clickat 640 520
settle
clickat 545 500
settle
dump
```

Each copy's own line is the same, "in Space, not in the world", and so is
`into: Space, not the world` before and after the press. The parts
themselves are numbered as they are added (pin 1, pin 2).

## Where it comes from

The fallback words for a space with no label are the bare kind, "Space"
(`crates/editor-core/src/spoken.rs`). The insert gives its part a numbered
label and its space none; this last was seen on the screen and not traced
in the code.

## What would close it

The space that an insert makes is said by its part ("pin 1's space"), or is
numbered as other nodes are.

## Band

P2: every assembly of two added parts has it. The button beside it helps.

## Closed (2026-12-23)

PR 10093. A space with neither name nor label is said by the first body placed in it, and two that would read alike are numbered (`spaces::name_of`).
