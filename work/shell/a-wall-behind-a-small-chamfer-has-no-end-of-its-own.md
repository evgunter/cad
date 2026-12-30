---
id: a-wall-behind-a-small-chamfer-has-no-end-of-its-own
kind: issue
title: A wall whose face stops at a small chamfer or round beside the opening has no square end of its own
status: open
opened: 2026-12-30
priority: P1
cost: H
design: true
refs: [a-wall-does-not-end-square-at-an-opening]
---

## Finding

A block opened at its top, with a 45° chamfer of leg 0.4 `t` between a side
and the top. The side shares no edge with the opened face. The square end
that PR 10930 first built for the chamfer stopped the side's wall too, which
left it 0.8 `t` thick at the top of its own face. Below a leg of 0.29 `t` the
opening was refused, and so it is beside a round of radius up to `t`.

O4 (`crates/geom-brep/README.md`, *Opened*) says which wall ends where.

## What the build has to do

- **The side's end**: from the line where the side, carried on, meets the
  opened face, by the mode. For an upright side or one that leans out it lies
  in the opened face. For one that leans in it is a strip.
- **Keep what lies past one wall's end where it is part of another wall.**
- **Refuse, typed, where a carried-on face has no such line**: a spline wall,
  or a dome that turns over below the opened face. It is asked only where that
  wall would show.
- **The end's name**: an end is named by the edge that it runs along, and a
  carried-on one along no edge has none. Its two faces, the kept one and the
  opened one, tell it.
- Until it is built, such an opening refuses by name, and says that the flat
  mode opens it where it does.

## Done when

A block with a chamfer of leg 0.2, 0.4, 0.7 and 1.2 `t`, and with a round of
radius 0.4 and 1.2 `t`, opens square to its closed-form volume, with the side
upright, leaning in and leaning out, and at a corner where one side has the
chamfer and the other has none.
