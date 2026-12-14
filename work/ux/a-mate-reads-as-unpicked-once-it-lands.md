---
id: a-mate-reads-as-unpicked-once-it-lands
kind: issue
title: a mate that has landed reads 'none picked' in Place, new picks open a second mate, and striking out the first removed the second
status: closed
opened: 2026-12-13
priority: P1
cost: M
branch: ux/mate-picks
closed: 2026-12-14
pr: 9155
---


## Finding

Driven (exploratory drive 2). Two documents in one folder: `pin.pncad`
(circle profile, Extrude, **Add to the product**, saved) and
`plate.pncad` (rectangle profile, Extrude, saved), then in the plate:

```text
click "Assemble parts"
click "Add part…"
click "add" 0                 # pin.pncad
click "Zoom to fit"
click "Place…"
vclick 0.683 0.572            # the pin
```

### Mating into the wrong space, then losing the mate

```text
click "add a mate"
vclick 0.683 0.489            # the pin's top face
vclick 0.325 0.417            # the plate's top face
```

The pending line reads "the edit was refused: "InstantiatePart 1" would
read Space d2753aaf77cf and the space of "Extrude 1", and only a
placement relates two spaces. Recourse: place one body into the other's
space, or read only one space", with a button `Into the space of
"Extrude 1"`. The copy went into a `Space <digest>` node that Add part
made; nothing said so, and "space" is a word the author has not met.
Pressing the button moves the pin onto the plate's origin, inside the
plate, and empties mate 1: `none picked`. Picking the two faces again
opens **mate 2** ("Picks fill mate 2"), while mate 1 stays empty and
the editor says `Place: no mate 1 on picked yet`. Clicking mate 1's
`struck out` then removed mate 2, the complete one, and left mate 1
empty and unstruck. Clicking the `mate 1` radio and picking again
took the picks as a plain selection. No sequence tried from here
completed the mate.

### Picking the plate first

```text
click "pick a body"
vclick 0.325 0.417            # the plate: into the space of "Extrude 1"
```

The pin jumps onto the plate's origin. Both default extrudes are 3 mm,
so the pin's top lies in the plate's top and is no longer pickable:
the status reads "the hit test refused: hit test: the ray is tied
between the end cap of "Extrude 1" and the end cap of node
8c29fb8e1f17, so the pick names neither". Typing `10 mm` into
`slide along z` lifts it clear; then

```text
click "add a mate"
vclick 0.498 0.227            # the pin's top face
vclick 0.488 0.643            # the plate's top face
```

lands the mate: the pin moves onto the plate, and after `Cancel` the
copy's Properties lists `constraint 1: mate`. But the Place editor, at
the moment it lands, reads mate 1 as `none picked` and
`Place: no mate 1 on picked yet`, exactly the words of a mate that
failed. `Undo` then says "the changes pending in the placement editor
were discarded — undo took them back first" and the empty row stays.

### What a person reads

A mate that worked looks like one that did not, so the author picks
again, which opens a second mate, and the controls on the empty first
one act on the other. Smaller things on the way: the face of the
part's copy is named `the end cap of node 8c29fb8e1f17` (the part's own
node, by digest) and Properties offers `Delete node 8c29fb8e1f17` on
it; the copy's own space is an unlabelled `Space d2753aaf77cf` node
that evaluates to `NoResult`.

## Fix

A landed mate shows its picks (`on: … to: …`) and its state; the
editor's rows are the document's mates, not a pending draft that
reads empty. Striking a row acts on that row.

Where Add part puts the copy, and the tie between the copy's face and
the plate's once it stands inside the plate, are
`a-copy-moved-into-a-bodys-space-lands-inside-it` (design).

## Cause (ux/mate-picks)

`PlacementEditor::reconcile`, run every frame, probed each seat through
the accessor a pick is seated with, which rewrote a side as written
(and a datum side) into an empty one. Every symptom above is that
rewrite after a change that landed: mate 1 read `none picked` and held
the draft; the next picks opened mate 2 (ratified: a row the landing
wrote is not focused); the strike removed mate 1, and the mate left was
renumbered and emptied; `Into` landed and the put-back mate was
emptied. "Clicking the `mate 1` radio and picking again took the picks
as a plain selection" is the same root: the focused row was an emptied
loaded mate. Driven after the fix, `mate 1` then a pick on the copy
re-seats mate 1's `on`; tested by
`mate_kinds::a_landed_frame_mate_says_each_seat_and_each_side`, which
focuses a reconciled loaded mate and re-seats one seat.
