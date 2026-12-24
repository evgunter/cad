---
id: a-piece-that-arrives-after-the-region-beside-it-was-lost-misses-its-wall
kind: issue
title: A union member that arrives after the region beside it was lost does not cite the wall between them, and the table turns on member order
status: open
opened: 2026-12-24
priority: P1
cost: M
---


Found by a probe of the joined-edge fork (`analysis/design-fork/borders-joined-edge`,
`probe-n/`, its shape 6), on main at `0ac14118f`. Upright walls, level tops, and
nothing in band.

## What is wrong

A union of five. Boxes are written `[x] × [y] × [z]`:

- `a` = `[-3,0] × [-2,0] × [0,1]` and `c` = `[0,3] × [-2,0] × [0,1]`, which touch at `x = 0`;
- `m` = `[-1,0] × [-1,1.3] × [0.998,1.002]`, which covers `a`'s top up to `a`'s end;
- `s`, a prism on the triangle `(1.1,-1.1) (1.1,1.6) (-1.6,1.6)`, `z` in `[0.4,1.4]`,
  whose slanted wall passes through the corner `(0,0)`;
- `t` = `[-1.2,-0.9] × [-3,2] × [0.3,1.8]`, which cuts `a`'s top.

`m`'s wall at `x = 0` stands between the part of `a`'s top that `m` covers and what
is left of `c`'s top, so `c`'s piece should cite it. It does so in some member
orders and not in others. The union builds and publishes either way.

## Why

In an order such as `a, c, m`, one step loses the region and sees `c`'s piece
beside it. In `a, m, c`, the region is lost before `c` arrives. `m`'s wall is
flush with `a`'s end wall, the two merge, and `a`'s rim dies inside the merged
wall. When `c` arrives there is no edge left for its rim to meet, so no step
records that the two are neighbours. `Obstacles` (`names/borders.rs`) reads only
what a step recorded.

## What to build

Two designers of the fork reached the same rule apart from each other. A
finished edge also borders a lost region where it lies along a *member* edge
that the region's boundary holds, dead edges included, and their extents along
it meet. A member edge is never lost as a name. It is argued and not yet run,
and it builds on the record that
`borders-records-a-join-twice-and-reads-lineage-three-ways` will add: the two
ends of every stretch of a lost region's boundary.

**Closes when** the shape is pinned in all 120 orders at one table, judged by
hand and not by which table is commonest: with the slant 30ε off the corner, the
commonest table is a wrong one.
