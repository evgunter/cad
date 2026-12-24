---
id: an-assembly-opened-after-its-part-changed-says-nothing
kind: issue
title: an assembly opened after its part's file was changed draws the old part, and says so only by a 2-pixel mark in the graph
status: closed
opened: 2026-12-23
priority: P1
cost: M
refs: [a-part-served-from-its-kept-version-is-silent-that-its-file-is-gone]
branch: ux/part-version
closed: 2026-12-24
pr: 10107
---

## Finding

Driven at 1280×800 on main `42c927aa7` (exploratory drive 3, things made of several bodies), from a fresh start each time.

A bracket with a pin 20 mm long is used twice in a second document. The pin
is made 30 mm long in the bracket's own file and saved. Then the assembly is
opened. It draws the 20 mm pins. The strip reads "product: Extrude 1,
bracketpin 1, bracketpin 2" and the checks list nothing about it. The one
sign is `↻` on the two graph boxes, which at the graph's own fit are 19 × 3
pixels, so the mark is about 2 pixels high.

A person who changed the part in order to see it in the assembly sees that
nothing changed, and is not told why. On selecting a copy, its pane says
"its file holds another version" with a button, `Accept updated version of
bracketpin.pncad, at every instance of it`. That button is good: it moved
both copies, and their mates held. Nothing leads to it.

Seen twice with the bracket and its two copies. The short form, with the pin
and plate that `the-offer-to-move-an-added-part-into-the-world-raises-an-alarm`
makes, shows the same: the strip and the checks name only the pin standing in
the plate.

```text
window 1280 800
open a1/plate.pncad
settle
click "Assemble"
click "Add part…"
settle
click "add" 0
settle
click "Move pin 1 into the world*"
settle
click "Save"
settle
open a1/pin.pncad
settle
click "Extrude 1"
settle
click "20 mm"
type "30"
key Enter
settle
click "Save"
settle
open a1/plate.pncad
settle
dump
nodes
click "checks: *"
settle
dump
```

## Where it comes from

The pin of a version and the offer to accept a new one are ruled
(`crates/viewer/README.md`, "An instance wears `↻`"). This row is that the
mark is all there is until a copy is selected (`ANOTHER_VERSION`,
`crates/viewer/src/parts.rs`).

## What would close it

An entry on the strip where a part's file holds another version ("1 part
has a newer version"), with the accept offer, or a note among the checks.

## Band

P1: changing a part and looking at the assembly is what assemblies are for,
and a first-time author who meets it is shown the wrong thing with no word.

## Closed (2026-12-24)

PR 10107. A line over the picture says which part has moved on, with the ways on.
