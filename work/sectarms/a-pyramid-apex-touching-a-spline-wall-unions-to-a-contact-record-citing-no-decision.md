---
id: a-pyramid-apex-touching-a-spline-wall-unions-to-a-contact-record-citing-no-decision
kind: issue
title: A pyramid apex touching a spline wall, and nothing else meeting, unions to ClassificationInvariant: its contact record cites no decision
status: closed
opened: 2026-12-15
priority: P1
cost: M
branch: sectarms/apex-contact-cites
pr: 9416
closed: 2026-12-15
---


## What

A pyramid whose apex touches a loft's planar NURBS wall, with nothing
else meeting, unions to a kernel invariant. Both operand orders refuse
`ClassificationInvariant { what: "a contact record surviving into the
result cites no decision" }` (`crates/topo/src/boolean/ops.rs:5781`,
`cite_rows`). ∩ is empty and ∖ builds at the operands (8 and 1/3).

Measured on `sectarms/flush-regate` (PR 9319), 2026-12-15, release
build at `opt-level = 1` with debug assertions, at the default ε. The
pose is the one in
`work/splice/a-spline-wall-holding-a-pierce-point-has-no-operand-that-reaches-it.md`:
- the loft is three 2 × 2 squares at z = 0, 1, 2, straight and with
  the middle one offset 0.3 in x;
- its wall y = −1 is a planar NURBS face;
- the pyramid has its base in y = −2, corners (±0.5, −2, 0.5 / 1.5),
  and its apex at (0, −1, 1) (`topo::test_support::meeting::posed_pyramid`, `Pose::rest()`).

Both lofts give the same six outcomes.

## Why it is reached now

Before PR 9319 the containment fallback's NURBS re-gate refused this
pose typed, as `NurbsExtentUnsupported`. PR 9319 retired the re-gate,
and the fallback's section pass now reads the wall's pairs. The union
gets past the pass and stops at `cite_rows`, so a typed refusal became a
kernel invariant. It is not a wrong body.

## Where to look (not confirmed)

`cite_rows` refuses a surviving record whose decisions all carry no
margin. That is the same mechanism
`work/honejoin/a-covered-arc-lying-on-a-carrier-places-its-ends-with-no-margin.md`
describes for an arc's ends. The likely source here is the apex's
vertex–face contact on the spline face. The spline face has no residual
to give a margin, which is what the splice item says of its
`held_reads`. So the `push_vf` that records it would cite no decision.
Look at the spline crossing lane's end placement,
`contain::placement_unheld` in `reduce.rs`. I have not traced which
push it is.

## Done when

Every op on this pose builds, with the apex contact citing the decision
that placed it, or refuses typed. A row pins all six ops on both lofts.

## Closed (2026-12-15)


PR 9416 merged (`30eb1e15a5`). "Done when" is met: the apex's
vertex–face record cites the foot that placed it, and
`a_pyramid_apex_touching_a_spline_wall::every_op_builds_with_the_apex_record_citing_its_foot`
pins all six ops on both lofts. It passed at every ε row it ran in of
the 2026-12-20 nightly (run 50585610945, at `3cee88e99a`): the default, 1e-6 and 1e-12.
