---
id: a-pair-is-found-only-from-an-edge-of-the-running-sheet
kind: issue
title: Two sheets tangent at a self-touch are paired only from an edge of the running sheet, so a seam off the tangent ruling leaves the touch unread
status: open
opened: 2026-12-23
priority: P2
cost: M
---

## Finding

Found by the review of PR 10230. `second_order::held` cuts the running
sheet's fan where its partner ends, whichever rays the fan was drawn with.
It still needs one end of the wedge on an edge of the running sheet, and
`second_order::pair` needs the partner to be one wedge, under half a turn.
So three placements of the same touch read `Curved(Unreadable)`, here the
crescent of `link::lens_rows::crescent`:

- `B`'s seam 0.2 rad off the ruling the two walls are tangent along;
- no seam of `B` there at all, its wall holding the touch inside it;
- `A`'s wall beside the ruling, so that `B`'s runs past it on both sides.

Each refuses, so nothing passes that should not. A valid body's verdict
depends on where its edges stand.

## Repair shape

- **Both ends inside the running sheet**: two mouths, the remainder the sheet
  less a wedge from its middle, which `along_a_line` builds already for a
  plane. The form with both ends decided is what `second_order::kind` reads
  for a lune with no pinch.
- **Off the ruling, or no seam**: the wedge holds the tangent ruling inside
  it, where the gap is zero along a line of both faces. No edge says so, and
  the reading would have to find that line and take it as one both keep
  (`rest::on_carrier` reads a ruling from a real point of it).
