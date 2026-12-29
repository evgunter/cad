---
id: two-coplanar-faces-parting-along-a-line-and-its-tangent-arc-refuse-at-their-shared-vertex
kind: issue
title: Two faces on one plane that part at a shared vertex along a line and an arc tangent to it are refused at the Departure arm
status: open
opened: 2026-12-29
priority: P2
cost: M
refs: [the-editor-core-tangency-unions-beside-the-tip-to-tip-horns-still-refuse-departure-through-the-gate, the-at-rest-gate-certifies-embedding]
---

## Finding

The union of a drilled slab and a boss traced on the hole's wall is refused
at rest: the two faces it has on the plane `z = 1` share two vertices, and at
one of them they part along a line and a circle tangent to that line, which no
certificate reads. One test builds it,
`editor-core`'s `intent_s6_e_traced_on_a_face::a_boss_traced_on_a_hole_drilled_through_the_same_chart_proves`
(`crates/editor-core/tests/intent_s6_e_traced_on_a_face.rs:577` on main
`9d6cc2903a`). It is the second of the two tests of
`the-editor-core-tangency-unions-beside-the-tip-to-tip-horns-still-refuse-departure-through-the-gate`,
which has the refusal untraced; the first is not read here.

**Main refuses the pair too.** Main's own question
(`clearance::embedded`), asked of each solid main finishes in the test, says
the same of the same faces at the same vertex. Main builds the body because
its finish does not ask, so the body is one the at-rest gate's landing would
lose (`the-at-rest-gate-certifies-embedding`).

| head | ε | verdict on the 14-face body | splits |
|---|---|---|---|
| merge 6, `a0016677372` | 1e-9 | refused, `Uncertified` at `Departure`, faces `1v1`/`12v9`, vertex `21v1` | 3,603 |
| main, `9d6cc2903a` | 1e-9 | the same | 6,444 |
| main | 1e-12 | the same | 6,444 |
| main | 1e-6 | refused, `Budget` on pairs (65,536), faces `12v9`/`14v1`: the same underside against the boss's wall `y = 0.5` | 65,483 |

The gate's tip before merge 6, `b8ae9aee7e3`, refuses `1v1`/`12v9` at `21v1`
at all three ε. Every other body of the test is embedded. The body holds no
records. Main's test passes at each ε above.

## The body

- A slab, `[-2, 2] × [-2, 2]`, `z` from 0 to 1.
- A hole of radius 0.5 about `(0.1, 0)`, drilled through on the top cap's
  chart.
- A boss drawn on the same chart, 0.5 high, bounded by `y = 0.5` from
  `(0.1, 0.5)` to `(1.1, 0.5)`, then `x = 1.1`, then `y = -0.25`, then the
  hole's arc as it was traced; it overhangs the hole.

The refused pair, both on the plane `z = 1`:

- `1v1`, the slab's top, facing up, outside the hole and the boss;
- `12v9`, the boss's underside over the hole, facing down.

At the vertex `21v1`, `(0.1, 0.5, 1)`:

- on `1v1`: edge `15v11`, the line `y = 0.5` along `+x`, and edge `21v1`, the
  hole's circle, arriving from `(-0.4, 0)`;
- on `12v9`: edge `27v1`, the same circle going on to `(0.6, 0)`, and edge
  `29v3`, the line `x = 0.1` downward.

So between the line and the circle there is a horn that belongs to neither
face. It opens by the square of the distance from the vertex: at `x` past the
vertex the faces are `x²` apart (radius 0.5).

## Where it stops

From merge 6's log of each split of the pair, 3,330 in all:

- 3,253 are of cells within 0.05 of `(0.1, 0.5)`, that is at `21v1`;
- of those, 3,111 are read against the other shared vertex, `20v1`, at
  `(0.533, -0.25)`, and 142 against `21v1`;
- the last cells read against `21v1` are 87 cuts deep: `1v1` over
  `x` 0.0999999 to 0.1000001 and `y` 0.4999995 to 0.5000005, `12v9` over `x`
  0.1 to 0.1000005 and `y` 0.4999993 to 0.5.

**Not traced:** why cells beside `21v1` are read against `20v1`, and whether
reading them against `21v1` would certify them. A cell that no longer reaches
`21v1` lies in a horn whose sides are still nearly parallel there, and the
vertex it is read against is 0.87 away.

## What to do

A reading for a corner whose two faces lie on one plane and part along a line
and a circle tangent to it: the plane separator there is the tangent line
itself, `1v1` on one side of it and `12v9` on the other.
