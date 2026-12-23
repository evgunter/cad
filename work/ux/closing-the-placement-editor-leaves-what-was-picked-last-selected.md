---
id: closing-the-placement-editor-leaves-what-was-picked-last-selected
kind: issue
title: after a copy is mated and the editor closed, the pane holds the face picked last, with a Delete for the plate, and nothing says that the copy is not in the product
status: closed
opened: 2026-12-23
priority: P2
cost: E
refs: [five-creations-leave-the-selection-on-what-they-read]
branch: ux/mate-sense
closed: 2026-12-23
pr: 10093
---

## Finding

Driven at 1280×800 on main `42c927aa7` (exploratory drive 3, things made of several bodies), from a fresh start each time. The two files are made by the scripts in `the-offer-to-move-an-added-part-into-the-world-raises-an-alarm`.

Add a pin to a plate, mate its top to the plate's top with `Into the world`,
and press `Close`. The pane now shows "the end cap of Extrude 1, on the copy
of Extrude 1" and `Delete Extrude 1 and 2 dependent features`: the plate,
because its face was the last thing picked. A person about to go on with the
pin, or to throw the pin away, has the plate in hand.

The product still reads "product: Extrude 1". The copy is in the world and
drawn like the rest, and nothing says that it is left out of the product.
`Move pin 1 into the world and add to the product`, the other way in, does
both.

```text
window 1280 800
open a1/plate.pncad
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
clickat 640 440
settle
clickat 330 460
settle
click "Into the world"
settle
click "Close"
settle
dump
```

Seen again with a bracket's corner as the last pick.

## Where it comes from

Not traced. `five-creations-leave-the-selection-on-what-they-read` (closed)
settled that a creation selects what it makes; closing this editor is no
creation, so its rule does not reach here.

## What would close it

Closing the editor selects the placement that it edited, whose pane carries
`Add to the product`.

## Band

P2: every mated copy ends here, and the wrong thing's Delete is on screen.

## Closed (2026-12-23)

PR 10093. A pick that a row takes leaves the selection as it is, and one that no row takes selects. Where nothing is selected as the editor closes, its copy is.
