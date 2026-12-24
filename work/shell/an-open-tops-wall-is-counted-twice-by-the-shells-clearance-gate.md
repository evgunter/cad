---
id: an-open-tops-wall-is-counted-twice-by-the-shells-clearance-gate
kind: issue
title: a box opened at the top refuses a wall more than half its height, counting a wall at the face that is open
status: closed
opened: 2026-12-23
priority: P2
cost: M
closed: 2026-12-24
pr: 10439
---

## Finding

From an exploratory drive (`crates/viewer/examples/drive.rs`, 1280×800, main at `0561d22df`), and run a second time from a fresh start.

A 60 × 40 × 30 mm block, shelled with its top open and a 16 mm wall:

> the shell op refused: two faces face each other across 0.03 m of material
> and the two walls need 0.032 m, so the cavity would self-intersect.
> Recourse: use a thinner wall

The two faces are the bottom and the top, and the top is open, so only one
wall stands between them: a 16 mm floor under a cavity 14 mm deep. In the
other two directions 2 × 16 mm fits in 40 and 60. 14 mm builds, 16 and 19
are refused, and the true limit is 20 (the 40 mm side).

The box (the script every step below starts from):

```
window 1280 800
settle
click "Add"
click "New profile"
settle
click "m"
click "mm"
settle
click "Add rectangle loop"
settle
click "width = "
type "60"
key Enter
settle
click "height = "
type "40"
key Enter
settle
click "Extrude"
type "30"
key Enter
settle
click "Zoom to fit"
settle
```

```
click "Reshape"
click "Shell tool…"
settle
vclick 0.5 0.38
settle
click "Commit shell"
settle
click "3 mm"
type "16"
key Enter
settle
```

## Where it comes from

`wall_clearance` in `crates/topo/src/shell.rs`. It takes the body, the
partition, the thickness and the band, and not the faces designated open, so
it asks every facing planar pair for `2·thickness`. Read, not traced
further: whether the cavity is built closed first, so that a floor past half
the height would need the open face moved by zero or outward before the gate
could be loosened.

## Why P2

The words are false of the part and the refusal is of a valid one, but a
wall over half the height is a rare thing to ask for.

## What it was, and what closed it

The gate could not be loosened alone: with the top moved in by 16 mm the
closed cavity turns inside out. `opening_depths` now leaves an opened face
where it is beside upright walls, and moves it in only as far as the inner
rims behind it where a wall leans in, and `wall_clearance` counts it for that.
The block builds at 14, 16 and 19.9 mm, and refuses from 20
(`crates/sweep/tests/an_opened_face_is_no_wall.rs`).
