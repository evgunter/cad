---
id: split-and-mirror-do-not-draw-the-plane-they-take
kind: issue
title: split and mirror light the picked face but not the plane they take of it, and mark a held variable or datum plane nowhere
status: closed
opened: 2026-12-23
priority: P2
cost: E
branch: ux/planes-drawn
pr: 10158
closed: 2026-12-23
---

## Finding

Found sweeping for siblings of
`a-patterns-direction-pick-does-not-show-its-direction`. The split and
mirror tools hold a body and a plane (`combine::PlaneTool`). The plane is
a picked face, read as its plane, or a plane or frame variable, a datum's
included (`combine::HeldPlane`).

What a person can't tell from the picture today:

- **That the cut runs past the face.** The picture lights the picked face
  and draws nothing of the plane, so a split at a small face looks as if
  it cut there only. Driven: an elbow tube, *Combine › Split tool…*, the
  tube's flat end picked.
- **Which plane, where it is a variable or a datum.** That one is not
  marked at all while the seat holds it. `PlaneTool::face`, which the
  viewport reads (`crates/viewer/src/pane/viewport.rs`), is `None` for
  it. Read from the code, not driven.

The panel names the plane in words in both cases. The body seat's own
mark is `a-seated-tools-held-node-is-drawn-nowhere`.

## Fix

Draw the held plane, and before the click the one that it would give, as
a mate row draws what it takes. `marks::given` with `Gives::Plane` draws
a circle on the face, which does not reach past it: this row needs the
plane drawn across the body that it cuts or mirrors.

## Closed (2026-12-23)

PR 10158. Each draws the plane that it holds, as a circle and an arrow about the body, and, dashed, the one that a click would give. A curved face is said to have no plane, and Commit waits.
