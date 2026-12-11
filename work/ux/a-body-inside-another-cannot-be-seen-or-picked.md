---
id: a-body-inside-another-cannot-be-seen-or-picked
kind: issue
title: a body created inside another body cannot be seen or picked, so subtracting it means guessing
status: open
opened: 2026-12-10
priority: P1
cost: M
design: true
---

## Finding

Driven: an 80 × 50 × 10 mm plate (rectangle profile, extrude), then a
second `New profile` → `Add circle loop` → `Extrude`. The cylinder is
on the same plane at the origin with the same height, so it lies
entirely inside the plate. `nodes` lists both bodies Ok, the viewport
shows only the plate, and the boolean tool (`Combine bodies` →
`Boolean tool…` → `subtract`, "pick the body to keep, then the body to
remove") cannot be given the cylinder because no click reaches it.
Nothing in the viewport says a second body exists.

This is the ordinary way to make a hole by subtraction, so it is the
common case.

## What would fix it

Any of: draw the bodies the active tool can pick with see-through or
hidden-line rendering while the tool is open; let the boolean tool take
a body from the recipe graph (today the blend tool's hover says "a box
picked in the graph does not say which body"); or outline every body
behind the front surface. The first is what CAD users expect; the
second is cheap and also covers bodies hidden by hiding.

Related: `New profile` always lands on the world XY plane at the
origin, with no plane choice besides `New profile on a face…`, which
is why the second body lands inside the first.
