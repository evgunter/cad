---
id: a-crossing-that-asks-the-section-carries-it-where-no-germ-did
kind: issue
title: A pair whose fitted edges meet again is carried in the crossing search, and costs seconds an operation
status: open
opened: 2026-12-29
priority: P2
cost: M
---

Found by the review of PR 12196, 2026-12-29.

## What

`one_section::beside_on_section` asks for a pair's carried section wherever a
fitted edge lies on a face that has an edge of the same pair of surfaces
(`crates/topo/src/boolean/reduce.rs`, `interior`). Before it, a pair with no
germ that rides its section was never carried. The review timed operations that
built before the change, at 1e-9:

| Operations | Before | After |
| --- | --- | --- |
| 72 on two crossed cylinders of near radii | 131 s | 457 s |
| 165 cuts by a plane, of lofts and spirics | 192 s | 258 s |
| 88 mixed | 191 s | 264 s |

The worst was the common part of a cylinder of radius 1 with what a rod of
radius 0.9999, 1e-7 past the near-node, was cut to: 1.7 s became 11.2 s.

**It is taken once an operation**, and held for every later reader. Counted at
`SectionTable::carried` on two crossed cylinders (radii 1 and 0.4, and 1 and
0.9999), six operations each: one derivation where any reader asks, none where
none does, and no re-derivation (`Kept`). A test build takes it once more, for
`Kept`'s own check. In a dev build one took 3 s at radius 0.4 and 7 s at 0.9999,
so the time is the carrying itself, which is long beside a near-node.

## Where it could go

The reading needs two feet and one tangent on the section, and never the fitted
carrier over its whole length. A foot on the exact pair (its two surfaces, which
are held) might place an edge's ends without the fit. Not prototyped.

## Done when

The operations above cost what they did before, or a measurement says which
part of the carrying they need.
