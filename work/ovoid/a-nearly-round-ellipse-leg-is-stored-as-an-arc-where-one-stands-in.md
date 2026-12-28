---
id: a-nearly-round-ellipse-leg-is-stored-as-an-arc-where-one-stands-in
kind: unit
title: A nearly round ellipse leg is stored as an arc of a circle where one stands in for it, and refuses nowhere
status: closed
opened: 2026-12-24
closed: 2026-12-26
priority: P1
cost: M
branch: ovoid/nearly-round-leg
pr: 10743
---

Ev, PR 10422 (2026-12-24): a sketch's ellipse arc may be stretched by any
factor, however close to 1. DESIGN `[verdicts.consumers]` lists the choice
of form. PR 10355 and the `ellipse_to` unit were written before that and
refuse near 1 (`EllipseNearCircle`). This unit is on top of both and takes
the refusal out. It is one function, which validation calls for a table and a
constructed loop alike, once the joints are known. A loop holds what was
written.

## What is true when it is done

- No leg refuses for its stretch being slight. `factor = 1` and equal
  semi-axes draw a circle's arc.
- **A leg is stored as an arc of a circle where one stands in for it to
  within ε, its ends and its joints included, and as an ellipse arc
  everywhere else**, in band included. In detail, as weighed with the
  segment's lane:
  1. the ellipse's own facts are checked first, on the ellipse;
  2. the joints of an ellipse leg are read once, on the ellipse's
     tangents, and recorded;
  3. the form is chosen per leg by one length: the greatest of its two
     ends' distances off the circle, and `2g + t`, with `g` the difference
     of the semi-axes and `t` the recorded turn at its smooth joints, over
     the ellipse's radius and not the shorter leg's arm, because a swept
     wall's wedge is read over the radius. Zero
     takes the arc, whose radius is the mean of the semi-axes. A corner
     near the band is also closed after the change of form;
  4. the pass over pairs comes after, on the stored form.
- A slider that takes the factor through 1 rebuilds at each value, with the
  same number of pieces and the same names.

## Check first

How tier 3 takes an edge stored as smooth whose wedge reads in band. If it
accepts one, reading the leg alone would do, without `t`, once the sweep
no longer reads the wedge again.

## Review

Single (FULL), difficulty M.

## Closed (2026-12-26)

The choice is on `crates/profile/README.md` ("Where an arc's consistency is
decided") and is `round_leg::circle_for`. The verbs do not call it, since the
joint at a leg's end depends on the next leg. An open path is not validated,
so the sweep along one asks for its legs in form
(`PlanarChain::legs_in_form`), by the same function.

Checked first: tier 3 accepts no such edge. A joint stored smooth over a
0.1 m leg whose wedge read in band on a 1 m radius refused
`RestJoinUndecided`, so `t` stays, over the arc's radius.

**The one length above was too little for what reads the leg afterwards.**
Beside another arc the turn is taken over `r₁r₂/|r₁ − r₂|` as well as the
radius, an open path is held to where it was drawn all the way to its end,
and the arc names the Zero it was chosen on and has no slope along what
parts the semi-axes. So a slider rebuilds at each value where a circle's arc
stands in, or where the ellipse arc's own readers are built.

What it leaves, each on its own row:

- a leg beside others, stored as an ellipse arc, refuses until its pairs are
  read: `profile-validation-reads-an-ellipse-arcs-pairs-on-the-planar-reader`;
- `a-slider-built-where-a-leg-is-a-circle-cannot-check-its-whole-range`;
- a path swept along refuses an ellipse leg past the circle:
  `a-path-sweep-refuses-an-ellipse-arc-leg`.
