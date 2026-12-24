---
id: a-sketch-cannot-draw-a-whole-ellipse-or-run-smoothly-into-one
kind: unit
title: "ellipse(c, along, a, b) draws a whole ellipse as one loop, beside circle"
status: closed
opened: 2026-12-24
closed: 2026-12-24
priority: P1
cost: M
refs: [an-ovoid-cannot-be-authored, ellipse-to-draws-the-stretched-circle-from-a-point-tip, the-egg-and-the-elliptic-prism-meet-the-bar]
---

`docs/PATHS-DESIGN.md` section 2a, item 1, has the shape. No one step
draws a whole ellipse, although the profile format stores one as a single
full turn at one vertex (PR 10355). Two halves joined by `.tangent()` do
draw one, with two vertices (PR 10480). As one leg from the entry back to
`Start` it is refused, because the tip and the target are one point
(`order::a_closing_arc_leaves_its_entry`).

**The smooth joints that this row also listed are not part of it.** A wall
and then its elliptic head, a slot with elliptic ends and a hollow
vessel's half section need `ellipse_to` after `.tangent()`, with its
departure checked. PATHS section 2, "Legs", has had that rule since
PR 8631. The `ellipse_to` unit builds it.

## What is true when it is done

- `ellipse(c, along, a, b)` is a row of `transition_table!` beside
  `Circle`, from the entry to closed, and so is in the typed door, the
  replay and `Step`. The four values are stored as written. The centre
  and the semi-axes lift back bit for bit, and the direction as the unit
  vector along it, which is all that a loop holds.
- It lowers to the full turn that PR 10355 validates, at one vertex,
  `c + a·along`. `a` and `b` are in either order, and the piece keeps its
  count and its name as one passes the other.
- Refused, each by name: a semi-axis that is not definitely positive, and
  a zero direction. Two semi-axes that agree to within the tolerance
  follow whatever `ellipse_to` does with a slight stretch (PR 10422).
- `LoopProgram`, Python (`pncad.pyi` with its census rows) and the
  viewer's list of loops have it, by `circle`'s pattern.
- `LoopForm` in `crates/sweep/src/skin.rs` treats any loop of one vertex
  as a circle, and tells its author to write a split circle. No loft of an
  ellipse builds yet, so an ellipse's author is told that, before any
  vertex is counted. The advice to draw it as arcs comes with its wall
  (`extrude-loft-and-sweep-mint-the-wall-of-an-ellipse-or-spline-segment`).

## Left out

An ellipse arc that takes its direction from the tip and derives its
centre. It is well defined, and joins `ellipse_to` as a second mode if an
outline turns up whose centre the author does not know. A bottle's sloped
shoulder is one.

## Closed (2026-12-24, PR 10553)

`ellipse(c, along, a, b)` is a whole-loop verb in the kernel, the saved
document, the viewer and Python. The one carried part, a loft's advice to
draw an ellipse as arcs, is on
`extrude-loft-and-sweep-mint-the-wall-of-an-ellipse-or-spline-segment`.
