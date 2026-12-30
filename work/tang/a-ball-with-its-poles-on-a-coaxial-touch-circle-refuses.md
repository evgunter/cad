---
id: a-ball-with-its-poles-on-a-coaxial-touch-circle-refuses
kind: issue
title: A ball whose pole vertices lie on the circle it touches an equal bore or rod along refuses CoincidentShell, and on a rod's end rim CurvedBooleanUnsupported
status: open
opened: 2026-12-01
priority: P3
cost: M
---


## What

The coaxial kisses along a circle answer every op where no vertex lies
on the circle (`crates/sweep/tests/a_coaxial_kiss_along_a_circle.rs`).
The unit ball poled along `y` (`sweep::test_support::ball_poled_y`) puts
both its pole vertices on the circle it touches a coaxial `z` bore or
rod of its radius along. Every op, both orders, at rest and turned,
refuses typed (`a_ball_with_its_poles_on_the_circle_refuses_typed`):

- in an equal bore, and inside an equal rod: `CoincidentShell { Unpaired
  }` (`boolean/shell_witness.rs`). No crossing is found, so the
  fallback classifies the ball's shell by its witnesses, and each lies on
  the other operand's wall: the poles are on the glued circle, and the
  glued `Tangent` pair is no settled one-carrier pair the shell reading
  can lean on.
- with its centre on a rod's end: `CurvedPierceUnsupported`, the pole's
  touch on the rod's rim, which is the glued circle, unsettled at the
  crossing layer.

## Also on this road

`boolean/insert.rs` `record_germ_dir` reads a glued tangency's germ
direction by deriving the locus again with `geom_brep::tangent_locus`,
which gives lines alone, and raises `ClassificationInvariant` ("declared-
Tangent germ without a closed-form locus") for anything else. No pose
measured reaches it with a circle; a germ at a vertex on a glued circle
would. It should read `GluedPairs::tangent_locus` and take the curve's
tangent at the vertex. Since PR 7987's delta check it refuses a germ on
a glued circle `TangencyUnsupported` (typed), so a pose that reaches it
refuses rather than faults; the curve's tangent is still owed.

## The work

A vertex on a glued circle is a point of the touch: read it as the
locus's, both in the shell witness and at the crossing layer, as the
seams' crossings of the circle already are.

## 2026-12-02 — no longer glued (PR 7987's second delta check)

The glue door's guard (`glue::decided_glue`) now leaves this pose's
circle unglued. A seam of the glued carrier lying on the circle, or an
edge whose riding the circle the band leaves undecided, is not the
faces' own. So every op refuses as main does. The torus's parallel
refuses `CurvedBooleanUnsupported`; the ball's poles refuse
`CurvedPierceUnsupported`, in the bore, the rod and on the rod's end,
at every ε. Building it waits on the parting along the circle (or the
pole's germ on it) and on widening the guard for it, with a row.

## 2026-12-30: on the rod's end the meridian is cut at the pole

An edge is cut at its touch of a curved face, so on the rod's end rim the meridian no longer stops the
crossing layer. Every op refuses at the pair of the ball and the rod's wall instead,
`CurvedBooleanUnsupported`.
