---
id: a-path-sweep-refuses-an-ellipse-arc-leg
kind: issue
title: A path sweep refuses a path with an ellipse arc in it: an ellipse turns the section about no one axis
status: open
opened: 2026-12-24
priority: P3
cost: H
design: true
---

A `Path` may hold an ellipse arc since `ellipse_to` (PR 10480), and a
sweep along one refuses, `PathSweepRefusal::EllipseLeg`
(`crates/editor-core/src/eval/mod.rs`), whose way out is to draw the leg
as a line or a circular arc.
`crates/editor-core/tests/a_document_sweeps_along_its_path.rs` holds the
refusal.

DESIGN `[variables.kinds]` makes a path sweep the exact solid that the
section sweeps. A line leg is an extrude and an arc leg a revolve, since
each carries the section by one motion. Along an ellipse the centre of
curvature moves, so the leg is neither, and its walls have no kind here:
a straight edge of the section that lies in the path's plane, square to
the path, sweeps a plane, but a point of the section off the path traces
an offset of the ellipse, which is no conic and has no exact rational
form in general.

So what the exact solid is to be stored as comes first, and is a design
question. `work/splinewall/extrude-loft-and-sweep-mint-the-wall-of-an-ellipse-or-spline-segment.md`
is another matter: there the ellipse is in the section and not the path.

A leg stretched by a factor of 1, or within ε of it, refuses here too. A
closed profile stores such a leg as a circle's arc, chosen in its validation
(`round_leg::circle_for`, `crates/profile/src/round_leg.rs`), and an open path
is not validated as one. A sweep along it is a revolve, so that part needs no
design: the same choice at this door would build it.
