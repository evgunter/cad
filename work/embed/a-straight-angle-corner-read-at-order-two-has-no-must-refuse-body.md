---
id: a-straight-angle-corner-read-at-order-two-has-no-must-refuse-body
kind: issue
title: A straight-angle corner read at order two has no must-refuse body on its live path
status: open
opened: 2026-12-13
priority: P3
cost: M
---




## Finding

From the EMBED unit `a-straight-angle-corner-of-one-face-is-read-one-order-up`
(branch `embed/corner-order-up`, its review fix pass, 2026-12-13).

The order-two corner reading (`bends_onto_face` in
`crates/topo/src/injective.rs`, asked by `leaves_line`, `leaving` and
`leaves_curve`) newly certifies a body's cell. No must-refuse body
reaches it, so `flip_side` and `no_depth` turn no body row red. That rule
is met at fixture level instead, as the torus carrier's was
(`work/embed/log.md`, 13 Dec 04:01Z): the presentation rows red under
those mutants, as the unit's PR lists them.

## What was tried, and why none reached the reader

A body is wrong here only if the face's other edge stands across the
separator (the shared edge continued past the vertex) by more than ε,
and some partner face's points lie there.
- **A self-crossing sketch.** Profile validation reads every contact of
  a loop with itself, an adjacent pair included past its shared vertex
  (`crates/profile/src/validate.rs`, check 3), and refuses it before a
  body exists.
- **An extrusion** of a sketch whose straight-angle corner bends off the
  face's side. That is a valid body. The partner across the shared edge
  is that edge's side wall, which spans the edge alone. Nothing of it
  lies on the edge's continuation past the vertex, so the dip crosses
  nothing, and a body certified there is valid.
- **A second solid** reaching into the dip is cleared or refused by
  distance, without a corner reader being asked.
- **A hand-built pair** needs a partner face whose region holds the
  shared edge's continuation past the vertex: a face that turns away at
  the vertex while its surface still carries the line on. Closing such a
  pair into a shell that the B-rep gates accept was not reached within
  the fix pass's bound.

## Why a whole body refuses first

Both reviewers of the unit's delta round give this account, argued for a
vertex of three faces and not proved for four or more:
- For the dip to cross anything, the partner face across the read edge
  must carry the read edge's continuation past the vertex: it has a
  reflex corner at the vertex on its own surface.
- With three faces at the vertex, the partner's third edge then leaves
  along the read edge's own ray, or the two side faces are tangent there.
- Either way a valid body of that shape is refused whole on tier 3's
  grounds (a tied vertex) before this arm decides anything, so only a
  face pair asked alone can pin the arm.

## What would close it

A body whose partner face carries the shared edge's continuation past
the vertex, with the face's other edge dipping across it by more than
ε, pinned refused, and turned `Embedded` under `flip_side` and
`no_depth`.
