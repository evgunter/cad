---
id: a-fillets-slit-stands-at-the-seam-its-body-lists-first
kind: issue
title: The slit of a fillet round a closed rim stands at the seam its body lists first, so its names turn on the member order
status: open
opened: 2026-12-26
priority: P2
cost: M
---

## Witness

Scenes: a rod of radius 1 and height 2 (one full revolve, or an extruded circle)
cut into sectors about its axis by an intersect with a wedge each, the sectors
united in one union, then `Node.fillet` or `Node.chamfer` of 0.1 on every edge of
the top rim. Through Python, at `f64` and the default ε, in every member order.

Three thirds give three sets of names over the six member orders, a half and two
quarters two or three, and four quarters four over 24. The faces, edges, vertices
and the volume are alike in every order, and so are the names of the rod before
the fillet. Measured on PR 11252; main `2fbbdaef7aa` builds none of these
(`work/borders/a-fillet-of-a-rim-between-two-faces-that-share-two-seams-refuses-as-a-naming-bug.md`).

## Why

A band round a closed rim is a whole turn, so it keeps one slit
(`RoleSeg::BandSlit` in `crates/editor-core/src/names/emit_blend.rs`), which
stands at one of the wall's seams. In the order that lists the first third first
it stands between the first and the second, and with the second first it stands
between the second and the third. The other seams cross the band and are named as
crossings, so two names trade places with the order. This is against
`docs/DESIGN.md` `[operations.operators]`, one operation later.

## Done when

The slit stands at a place that the rim or its names fix, and the names of the
filleted body are the same in every member order.
