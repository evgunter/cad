---
id: two-half-balls-that-make-a-ball-refuse-their-names
kind: issue
title: The union of two half balls that make a whole ball refuses its names
status: open
opened: 2026-12-29
priority: P0
cost: E
---

## What a user meets

Two half balls of one centre and radius, their flat faces together, are united. The union
refuses, in both orders:

> name emission failed: no naming rule covers this construction; the recipe and its result are
> sound: edge 3v3 does not lie between two faces as the result's incidence reads it, and a seam is
> named from two. There is no way through yet

Each half is a quarter disc of radius 0.3 turned once about its straight side, which is the axis of
z. The one lies below z = 0.2 and the other above it, so the poles stand across the flat faces.
Measured at `f64` on main with PR 11556 merged. A block cut by an `Assemble` of the two builds and is
named.

P0: a plain union of plain bodies, refused as drawn.

Not run: the poles in the plane of the flat faces, and halves made by cutting a ball.

## Why (read, not traced)

The two half spheres join into one face, and the two meridians that they were closed along into
one edge, from pole to pole, with that face on both its sides. `Incidence` lists the face once.
`held_of_operands` (`crates/editor-core/src/names/emit_topo.rs`), which reads what a joined
edge's two faces hold, wants two and refuses `SeamSidesShape::NotTwoFaces`. What it feeds
expects such an edge already: `joined_candidates` offers a face's own wrap edges where both
sides descend from one. So a likely cure is to read the one face as both sides. The union's end
pass reads an edge's faces by two as well (`emit_union.rs`, `Flush::uncovered`, `Flush::of` and
`name_by_parents`).

## Done when

The union builds in both orders with every cell named, the meridian for the two halves' own, and
so do halves that meet along a plane through the poles and halves cut from a ball.
