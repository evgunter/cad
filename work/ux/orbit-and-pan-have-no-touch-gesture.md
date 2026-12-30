---
id: orbit-and-pan-have-no-touch-gesture
kind: issue
title: The view cannot be orbited or panned by touch
status: closed
opened: 2026-12-23
closed: 2026-12-29
pr: 12330
priority: P1
cost: M
branch: ux/touch-navigation
---

## What

Every drag named a mouse button. A pinch zoomed already.

Ev asked for it in chat (2026-12-29), for the web page on a phone: "single finger drag is pan, double finger parallel is tilt, double
finger rotate is rotate, and keep double finger pinch as zoom? (i.e. the standard thing for navigating space on mobile, e.g. as google
maps does it)".

- One finger pans, with the point under it staying under it. A tap still selects, and a left drag of a mouse is unchanged. Where a drag
  does something in the picture already (a sketch's point, a handle), that wins.
- Two fingers up or down together tilt, a twist turns the view with the fingers, and a pinch zooms. A small threshold for each decides which has
  begun, so a pinch does not also tilt by the fingers' jitter. Lifting one of two fingers neither jumps nor selects.
- The page itself neither scrolls nor zooms under the fingers (the canvas's `touch-action`).

## Done when

The four gestures do as above on the web page, the bindings table and its two copies say so, and a tap still picks.

## Closed

The four gestures are rows of `InputMap::DEFAULT.bindings`, and
`input::Touches` decides which has begun. The canvas already had
`touch-action: none`. What the page does is in `crates/viewer/README.md`,
"Mouse bindings"; outside a page a touch is the left button, as before.
Not tried in a browser or on a phone: the tests drive the pane with the
events that the web backend sends.
