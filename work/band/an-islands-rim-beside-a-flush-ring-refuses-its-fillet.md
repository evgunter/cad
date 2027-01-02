---
id: an-islands-rim-beside-a-flush-ring-refuses-its-fillet
kind: issue
title: The top rim of an island standing in a ring of the same height refuses its fillet
status: open
opened: 2026-12-26
priority: P1
cost: M
---

Found by a review of PR 10225, whose profiles of several regions make the
pose one sketch and one extrude.

## What

A square ring with a 2 × 2 island standing in its hole, 1 clear of it on
every side and of the same height. A convex fillet of the island's top rim
at r = 0.1 refuses:

> a face the blend does not round cannot be certified clear of the
> material its band removes (margin −1.2e-8 m …)

It builds where the island stands alone, and where the island is 0.3 lower
than the ring. The ring's outer rim, and a disc's rim beside the ring,
build too. The two shapes swept apart and united refuse with the same
words, so the profile has no part in it.

The band removes material only inside the island, which is 1 away from
the ring, so the refusal is wrong. The ring's top lies on the plane of the
island's top, which is the one thing that lowering the island changes. That
points at the clearance of a coplanar face being read against the plane's
whole extent, but nobody has traced it (`face_clearance`,
`crates/sweep/src/blend/battery.rs`).

`work/bypiece/a-fillet-reaching-a-neighbouring-piece-refuses-its-face-clearance.md`
is a different case: a concave band whose material does reach its
neighbour.

## Done when

The island's rim is rounded beside the flush ring, at any clearance that
the band's own width fits in.
