---
id: a-seat-that-meets-a-rounded-corner-or-crosses-a-hole-is-undecided
kind: issue
title: A flat seat whose outline shares or crosses an arc of the other part's outline gives no contact row: two like plates with a rounded corner cannot be stacked quietly
status: open
opened: 2026-12-26
priority: P1
cost: H
refs: [a-wall-below-the-plane-beside-the-face-is-not-read-against-the-face, one-rounded-corner-leaves-a-parts-flat-seat-undecided]
---

Measured on main at `a3c1da3fa4f` with documents of two parts, read through
the at-rest check, each as drawn and turned (the answers agree). The plate is
`4 × 3 × 1`; a rounded corner is a fillet of one upright edge.

| The part on the plate | Rows | Findings |
|---|---|---|
| a plate of the same outline, no arc in either | seat and four walls | 0 |
| **the same plate, both with the one corner rounded by 0.25** | walls | 6 |
| a plate with a rounded corner on a square one | walls | 4 |
| the same corner rounded by 0.15 on 0.25 | walls | 5 |
| a square block flush in the rounded corner's two sides | walls | 4 |
| a block partly over a round hole | none | 4 |
| a round post half over the plate's edge | none | 4 |
| a disc on a disc, offset so that the rims cross | none | 6 |

In each the seat is found and not recorded, and what else is found is a
curved wall against the other part's flat face or its walls
(`CurvedWithinReach`). It is loud, so nothing wrong is certified. But two
plates with rounded corners, one on the other, is an everyday assembly, and
nobody can make one quietly.

What does work there: a hole under a hole of the same or a wider radius, two
discs of one radius on one axis, a block wholly over a hole or over a
rounded corner, and a post that stands wholly on the plate.

**Why.** Read, and not traced: PR 11219 clears a wall that stands on a face's
plane by its heights over the whole plane (`crates/topo/src/census/stands_on.rs`,
*What it does not read*), and where on that plane the face ends is not read. A
wall that starts on the plane beside the face, or whose foot crosses the
face's rim at a point that is no corner, stays undecided. SCALAR's row
`work/scalar/a-wall-below-the-plane-beside-the-face-is-not-read-against-the-face.md`
is the same reading, seen from the result gate, and holds what it would cost.
Agree with SCALAR who builds it before starting.

Two walls on one cylinder (the first bold case) also touch each other. Whether
that pair is read, as it is for two whole discs, was not looked at.
