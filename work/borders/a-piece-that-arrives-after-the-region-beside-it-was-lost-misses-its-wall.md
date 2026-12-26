---
id: a-piece-that-arrives-after-the-region-beside-it-was-lost-misses-its-wall
kind: issue
title: A piece whose edge lies along one operand's rim misses the wall there where the region lost across it was the other operand's, in some member orders or in every one
status: closed
opened: 2026-12-24
closed: 2026-12-25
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

**A row from the kernel's step: which operand edge a section edge was laid along.**
The edges at the border are section edges laid along a rim (`a`'s, `c`'s), and
nothing records that rim, so neither the lost region's edge nor the finished one
can be traced to it. With that row, a finished edge borders a lost region where
both descend from one member edge and their extents along it meet. This is not
built (`likely`).

Measured on the fork's branch (`probe-rim/`), by comparing each edge with the
member edges by value, in place of a record:

- reading only the rims that the region's boundary already holds cures nothing;
- reading any member's rim is right in all 320 upright orders, and in all 320 of
  a sixth-shape variant where `c` runs on past the corner to `y = 2` and a rim of
  the members present at the loss is not enough;
- it refuses in some orders where a slight tilt puts an offset in band, 12 of
  them orders that main builds. So it is the fallback, and not the answer.

**A second fault in the same shape.** With the slant exactly on the corner, `s`
loses a wall in 40 orders. When `a` lands against `c`'s end wall, the old edge
there dies *before* the zip, and a section edge with no parent takes its place.
So the zip's pairs (`ZipReport::edge_merges`) never name it and do not help. The
same new row should.

This builds on the record of
`borders-records-a-join-twice-and-reads-lineage-three-ways`: the two ends of
every stretch of a lost region's boundary.

**Closes when** both upright shapes are pinned in every order that builds, at the
table judged by hand and not at the commonest one, which is wrong with the slant
30ε off the corner: main is wrong there in 80 of 120 orders at each of ±30ε, and
in 60 of the 80 that build at 0. Do not pin the leaning variants to the table read
off the regions, since the tilt makes that one wrong in places.

**What an edge already holds** (BOXFINISH): its carrier is a
`geom_brep::StatedCurve`, which knows whether two edges are pieces of one stated
curve. That is no answer to the question here. A section edge laid along a rim
that copies the rim's edge does share its statement (`chord_join`'s
`along_edge_spec`), but one read off the two surfaces does not, a line's chord
states a line of its own, and nothing in it names the rim's edge. So the row
above is still to be built, beside it.

## The record it builds on (2026-12-24, PR 10872)

A lost region stands in its operand's clone (`topo::LostRegion::body`). Its dead
boundary edges are `DiscardRow::boundary_chains`, whose first edge is a live edge
of that body, with its ends and its split lineage. No reader takes the dead ones
yet.

## The class is wider than a late piece (2026-12-25, PR 10872's review)

The review swept random shapes against an exact oracle, and found the same miss
where nothing arrives late. What the cases share: **the finished edge lies along
one operand's rim, and the region lost across it was the other operand's.** No
step then records the two side by side. Both shapes below were judged again by
hand. Main has the same fault in each.

**The piece is there first, and the region is lost on arrival.** A union at
ε 1e-6:
- `p` = `[0,30]×[0,1]×[0,2]` and `q` = `[10,25]×[1,5]×[0,2]`, whose tops are one face;
- `w` = `[4,24]×[1,2]×[1.95,2.1]` and `s` = `[10,17]×[-1,1]×[1.975,2.05]`.

What `s` covers of `p` and `w` covers of `q` meet along `y = 1`, so they are one
divider. The right piece runs along `w`'s wall `y = 1` for `x` in `[17,24]`, with
`q`'s lost region across it, and should cite it. In 16 of 24 orders it does not.

**One step, wrong in every order,** so that comparing orders cannot show it. An
intersect `I(p, U(a, b))`:
- `p` = `[0,7]×[0,5]×[0,2]` with the notch `[3,6]×[2,5]` open;
- `a` = `[6,7]×[3,9]×[1,4]` and `b` = `[5,6]×[-1,7]×[-1,2]`.

The top at `z = 2` is left in `[5,6]×[0,2]`, held by `p` and `b`, and
`[6,7]×[3,5]`. `b`'s top is part of the parent, and what it lost over the notch
lies across `x = 6` from the second piece and borders the first along `y = 2`. So
the second piece should cite `p`'s wall `x = 6` as well.

**A subtract whose tool rests on the top and overhangs a notch.** `D(p, U(b, c))`:
- `p` = `[0,5]×[0,6]×[0,2]` with the notch `[1,4]×[4,6]` open;
- `b` = `[1,9]×[4,5]×[2,4]` and `c` = `[2,5]×[1,4]×[1,3]`.

The piece of the top at `z = 2` that holds the origin should cite `c`'s walls
`x = 2` and `y = 1` and `p`'s `x = 1` and `y = 4`. It misses both of `p`'s, along
which `b`'s bottom is lost over the notch.

The three shapes are to be pinned with the two above.

## Closed (2026-12-25)

The kernel publishes three rows that it had read already: which operand edges a germ
runs along on both sides (`BooleanNaming::shared_rims`), which section edges were
minted along an operand's edge (`rim_chords`), and the zip's pairs (`zipped_edges`).
A finished edge borders a lost region where both run along one line by those rows and
overlap over a length. No edge is compared by value. Of a region lost from tops that
had merged, only the part that the piece's own members hold is asked
(`NaryStep::parts`).

Every shape above is right in every order that builds, the second fault in shape 6
too, and all are pinned in `emit_union_borders`. On a curved edge the fault is still
there (`a-wall-along-a-curved-rim-is-missed-from-the-other-operands-side`).
