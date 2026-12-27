---
id: round-pins-in-round-holes-take-time-by-the-square
kind: issue
title: releases_along takes time by the square of the number of round holes in a plate
status: open
opened: 2026-12-27
priority: P2
cost: M
parent: a-body-is-certified-to-release-along-a-pull-direction
---

`topo::releases_along` on a plate of round holes with a round pin in each,
in a release build without LTO:

| faces | holes | along the pull (proven) | 0.64° off it (undecided) |
|---|---|---|---|
| 390 | 64 | 0.10 s | 0.86 s |
| 1,182 | 196 | 0.77 s | 3.2 s |
| 1,542 | 256 | 1.7 s | 4.5 s |
| 2,406 | 400 | 4.2 s | not timed |

Square pins in square holes take 0.96 s at 4,006 faces along the pull.

Both ends of the plate have every hole's edge in their boundary, and each
hole's wall and each pin's end is parted from them. A ring reads how near
the plate's end comes to the hole's axis, which asks every edge of that
end (`Scene::nearest`, `crates/topo/src/release.rs`). So the time grows as
the square of the number of holes. A square hole is parted by the rim of
its own hull first, which asks only for the edges whose boxes are over it.

## Owed

How near a face's boundary comes to a line, asked only of the edges near
that line: a `bvh` over the edges' boxes seen along the pull, as the pairs
of faces have.
