---
id: a-failure-reads-in-kernel-vocabulary
kind: issue
title: a failed feature explains itself in kernel vocabulary, in metres, with nothing in the viewport saying what the colours mean
status: open
opened: 2026-12-10
priority: P1
cost: M
design: true
---

## Finding

Ev: "It's often hard to see what is going wrong when things aren't
rendering because of being invalid."

Driven: an 80 × 50 × 10 mm plate, one vertical edge filleted, then the
fillet's radius set to 60 mm. The viewport tints the upstream extrude
brown and lights one side face yellow; the Properties pane says:

> "Fillet 1" (ea89840f5a21) failed: the fillet op refused at the side
> wall over piece 1 of loop 0 step 0 of "Extrude 1" (a0b97e2cfa80): the
> clearance screen cannot certify that a support face survives: two of
> its boundary features are 0.05 m apart, nearer than the blend sets
> back from them; the screen is conservative by direction. Recourse:
> reduce the blend size, enlarge the band's support faces, or move a
> face the band reaches clear; if that face came after the edge, blend
> before it, re-picking the edges there

(`crates/sweep/src/blend/mod.rs:2399`), followed by "has no picture:
it did not evaluate, so there is nothing of it to move". The toolbar
gains `failed: "Fillet 1" (…)`.

What a person cannot get from this:

- **Where**: "piece 1 of loop 0 step 0" is the kernel's address of the
  face; the yellow face in the viewport is that face, but nothing in
  the viewport says so, and nothing says the brown body is the last
  good upstream body standing in for the failed one.
- **Why, in their terms**: "clearance screen", "support face",
  "conservative by direction" are implementation words. The plain
  version is "a 60 mm fillet does not fit on a 50 mm-wide plate".
- **How far to go**: "reduce the blend size" without the size that
  would fit, where the kernel has the 0.05 m it compared against.
- **Units**: 0.05 m, where every number the author typed was in mm
  (`prefer-the-authors-unit-over-metres`).

The profile refusal in `adding-a-path-step-breaks-the-profile` is the
same shape.

## Units (Ev, in chat, 2026-12-10)

"When a unit is actually stated the failure message should use it."
The working notation's default stays metres
(`prefer-the-authors-unit-over-metres`, closed), but a refusal about a
value the author wrote in a unit (the 60 mm radius here) speaks in
that unit: "0.05 m apart" is "50 mm apart". So a refusal's numbers
carry which slot they compare against, and the viewer renders them in
the unit that slot was written in, falling back to the working
notation for values nobody wrote.

## Direction

The failure belongs with the picture (Ev's broader point that the
information is all off in the right pane): a callout at the failing
site in the viewport, the failed node's name and a one-line reason,
the failing face/edge outlined, and the stand-in body labelled as
"last good: Extrude 1". The kernel sentence stays available as the
detail. Which words each refusal gets is a per-refusal pass; the first
unit should do the blend and profile ones driven above and the
viewport callout, and file the rest as a census.

## More cases (exploratory drive 1, 2026-12-11)

- Extrude distance 0: "the extrusion has no definite length across the
  sketch plane (it is in-plane or sliver-thin). Recourse: move the
  geometry". The fix is a non-zero distance.
- Empty profile on a face: "the face's chart's turn cannot be levered
  over what it carries … Recourse: mate a part that has a body". The fix
  is to add a loop (PR 8981 takes this one).
- Width 80 → 40 with holes at ±30: "profile has 5 outer boundaries
  [0, 1, 2, 3, 4]; one face region per profile". It does not say the
  holes now lie outside the outline; the plate, extrude and fillet all
  vanish rather than showing last good (see
  a-half-typed-value-hides-the-part-and-moves-the-pane).
