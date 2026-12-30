---
id: two-sweeps-along-one-curve-have-no-visible-way-to-be-lined-up-edge-by-edge
kind: issue
title: Two sweeps along one curve cannot be lined up by a pair of their curved edges without knowing which mate and which corners do it
status: open
opened: 2026-12-29
priority: P1
cost: M
design: true
---

## Finding

Ev, in chat (2026-12-29): "i made a curved path, then made two sweeps with it. i want to mate them to align a pair of their edges (maybe with
some standoff, but still having them "parallel"). how can i do that? none of the edges are straight".

The editor has no word for "along this edge", and nothing in it answers the question. By reading, not replayed:

- A path sweep builds arcs as revolves (DESIGN `[variables.kinds]`), so its curved edges are arcs, and an arc reads as its bend's axis.
- **What should do it today:** a frame mate: on each sweep, an arc edge, then a corner at the same end of that same bend. Its offset then runs along the bend's
  axis, square to the plane of the path, which keeps the edges the same distance apart all along.
- What the person is told: the button for a frame says "as two tubes butted end to end: pick each end's rim, then a corner of it"
  (`kind_does`, `crates/viewer/src/placement.rs`). An axis or a pivot mate, which one arc on each side offers first, leaves the turn about the bend open.
- **A standoff in the plane of the path** cannot come from a mate of two like sweeps: a copy of a bend moved sideways in its own plane does not
  keep its distance. The way there is a second profile drawn off to one side of its origin, swept along the same path. Nothing says so.
- Two picked edges that are not the same edge of their profiles have different radii. The frame mate still lays one path on the other, so the sweeps can stand
  inside each other.

## To decide

- Whether picking a curved edge on each part should offer "along each other", which writes the frame mate from the bend's axis and the corner at the
  matching end, with a control that turns it round and one that swaps ends.
- What it says where the edges run at different radii, or are chains that do not match.
- How the standoff is offered: square to the path's plane as the mate's offset, and in the plane by saying what to change.

Near it: `no-menu-or-hover-says-where-a-mate-is-made`, `every-mate-row-offers-seven-kinds`,
`a-frame-mates-corner-on-its-axis-is-refused-without-saying-so`, and `work/msolve/a-second-pair-of-picks-makes-the-mate-finer.md`.

## Done when

- The scene is replayed in the app: one path of two bends, two sweeps, two parts, and the way above is confirmed or put right.
- A person who picks a curved edge on each part is offered the mate that lines them up, and can set the standoff.
