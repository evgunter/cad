---
id: dragging-a-value-moves-it-in-fixed-steps
kind: issue
title: dragging a variable's value moves it half a millimetre per point whatever its size: 100 points turns a 3 mm depth into 53 mm
status: closed
opened: 2026-12-13
priority: P2
cost: E
branch: ux/number-fields
closed: 2026-12-23
pr: 9997
---


## Finding

Driven (exploratory drive 2), a 10 mm × 3 mm box with its depth named:

```text
click "name…"
type "depth"
key Enter                      # variables: depth = 0.003 length m
drag 990 763 1090 763          # drag the variable's value 100 points right
```

`depth` reads `0.053`: 0.5 mm a point on a 3 mm value, so a short
drag throws the box far past the window (the picture is one face
filling the viewport). The rate is the same whatever the value's size
or unit. A 6-point drag (`drag 990 763 984 763`) is taken as a click:
it selects the variable, opens its edit row, and the variables pane
jumps from y = 756 to y = 508 under the pointer, so the drag changes
nothing (`clicking-a-variable-drops-the-node-being-edited`, P3, is that
click).

## Fix

Scale the drag rate to the value (a fixed fraction of it, or of the
model's size, per point) and snap to the notation's step; let a drag
that starts on the value drag it rather than select the row.

## Closed (2026-12-23)

PR 9997. A point of drag is a hundredth of the value, landing on round numbers
of the field's unit. A zero length goes by what the picture shows. A drag back
to where it began leaves the exact number and nothing to undo.
