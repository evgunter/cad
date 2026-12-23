---
id: the-depth-floor-names-departure-where-a-face-is-stuck-at-an-unread-corner
kind: issue
title: A pair walked to the depth floor beside a corner no chart reads refuses Uncertified { Departure }, not naming the Structural corner
status: open
opened: 2026-12-22
priority: P3
cost: E
---

## Finding

Where one face of a pair is `Unpresented::Structural(Stuck::Vertices([v]))`
at every cell holding `v` (a corner no chart of the face reads,
`unread_corners`) and the other face is presented, `injective::first_order`
falls through to its departure fallback,
`let (Ok(px), Ok(py)) = (&px, &py) else { … Outcome::Split { arm: Departure } }`
(`crates/topo/src/injective.rs:21930`). The pair splits to the depth floor, and
the floor reads as `Uncertified { a, b, Vertex(v), Departure }`
(`clearance`'s depth-floor refusal). It spends the whole depth on a
corner the presentation has already typed as read at no depth, and the
refusal names the departure, not the corner.

Measured on the oblique trihedron's fillet at the dual scalar on the gate
tip `2f3cc3c2a1`
(`work/embedgate/the-oblique-trihedron-fillet-at-the-dual-scalar-is-refused-departure-on-the-merge.md`,
Trace): the sphere `14v7` was `Structural(Vertices([20v1]))` in all 531
`first_order` calls against `7v1`, the walk reached pair depth 76, and the
refusal was `Uncertified { 7v1, 14v7, Vertex(20v1), Departure }`. The
stuck path (`stuck`, `stuck_together`) is taken only where both faces are
stuck at the vertex.

## Fix

Refuse such a pair at once where one face is `Structural` at a vertex of
the shared cell and no smaller cell changes that (the `Stuck` premise),
naming the corner, as `stuck_together` does where both are; or carry the
`Stuck::Vertices` corner into the refusal the floor reads.

## 2026-12-23: its own condition does not reach the horn's lunes

The horn's lunes revolved part way spend the pair budget at their cusp
(`work/embed/a-horns-cusp-is-a-zero-angle-apex-no-certificate-parts.md`),
one face `Structural` at a vertex and the other presented, the shape
this row's Finding names. An early refusal ruled for it, refusing only
where both faces are stuck at the same vertex with no reading of the
corner, never fires there: the lune's cap is presented and not stuck
against the sheet. That is the right outcome. A valid body refused faster
is no gain, and the lunes need a reading at the cusp, which is the cusp
row's.
