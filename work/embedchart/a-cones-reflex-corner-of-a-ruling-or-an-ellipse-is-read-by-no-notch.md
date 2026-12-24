---
id: a-cones-reflex-corner-of-a-ruling-or-an-ellipse-is-read-by-no-notch
kind: issue
title: A cone's face that turns past a straight angle at a vertex is presented by no reading: the two-piece notch reads a cylinder's and a torus's, and turns a straight shared edge away
status: open
opened: 2026-12-24
priority: P3
cost: M
refs: [a-reflex-corner-read-only-as-one-run-or-typed-unread-could-be-read-as-a-notch]
---

## Finding

Found while diagnosing a cone's 281° corner of a shared ruling and an unshared
section ellipse (a cone united with a taller one through its apex, turned 0.6
apart). The taller wall's own corner is `Structural` in a cell of any size.

**That body needs no notch.** Its partner is presented, and the carrier arm
signs the partner by the taller wall's cone. It stopped at ε 1e-12 only because
the zero along the ruling was read by an enclosure that grows with the length
squared, which the ruling's closed form ends (`injective::Straight`, on
`embedgate/line-closed-form`).

A notch is needed where the carrier arm cannot sign: where the partner is
unread too, or crosses the wall's own cone elsewhere in the cell. No body is
known to need it.

## What carries over from the cylinder's (PR 10228), by reading and not tried

- `present_notch`'s cover argument is made in the chart, and no step of it uses
  that a cylinder's rulings are parallel. A cone adds that the reach stays off
  the apex, which `quadrant` asks since PR 10243 (`chart_regular`).
- `is_notch` admits a cylinder alone, and there a shared edge that is a conic's
  arc: a straight shared edge is turned away. With one, the first piece is a
  side of the cell and no graph.

## The body to test it on

The 262° corner of two section ellipses, one shared, in `mesh`'s
`a_cone_face_met_on_its_axis_meshes_at_every_delta` on the landing gate
(`probes/reflex-corners-at-the-gate/` of `origin/embedgate/reflex-measure`).
Ask first whether the carrier arm reads it.
