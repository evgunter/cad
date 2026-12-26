---
id: a-split-leaving-a-corner-of-an-area-two-pieces-rest-on-refuses-its-record
kind: issue
title: A split that leaves one side only a corner or an edge of the area two pieces rest on refuses ContactCarry Unread, so the assembly cannot be split there
status: open
opened: 2026-12-25
priority: P1
cost: M
---

## Finding

Two pieces of an assembly rest on each other over an area. A split whose
plane runs through a corner or along an edge of that area leaves one side
holding both pieces, touching there at a point or along a line only. The
split refuses:

    ContactCarry { refusal: Unread { record, cells: [Face, Face] } }

The carry (`landings`, `crates/topo/src/boolean/records.rs`) reads the
record's face pair on each side, and the confirm of two faces that share no
area does not read, so the whole split fails.

Three shapes, blocks on a half lattice, each read at f64 through the
document:

- `a` is the union of `[0, 2.5] × [1.5, 2] × [0, 1.5]` and
  `[0.5, 1] × [1.5, 2.5] × [1, 2]`; `b` the union of
  `[2, 2.5] × [1, 2.5] × [1.5, 2]` and `[1.5, 2.5] × [1.5, 2] × [2, 2.5]`.
  They rest on each other over `[2, 2.5] × [1.5, 2]` at z 1.5. Assembled and
  split by the plane `x = y`, which passes the corner `(2, 2)` of that area,
  it refuses.
- Two triangular prisms with one corner line in common, stacked at one
  height, split along that line. This refuses at `da49fa7410` too.
- `a` the union of `[1, 2] × [1.5, 2.5] × [0, 2.5]` and
  `[1, 1.5] × [1.5, 2.5] × [0, 2]`, `b` that of
  `[2, 2.5] × [0, 2.5] × [0.5, 1]` and `[1, 2.5] × [2, 2.5] × [1, 2.5]`,
  split through `(0, 2.5, 1)` along `(1, 2, −1)`. Here the two also overlap.
  Until `a-touch-beside-an-overlap-is-not-said` the assembly held no record
  of its touches, so this split built.

How often, over random pairs of pieces that both overlap and rest on each
other, each split three ways: unions of blocks on a half lattice, 9 of 279
splits, in 7 of 93 scenes; slanted prisms, 3 of 291. Each built while such an
assembly held no record of its touches. A union takes the same refusal
(`CarryRefused { Unread }`), in 1 of the slanted scenes.

## Owed

The side holds the touch at the corner or the edge, and its record is owed
there. The split's gate reads the cells on its cut against the other pieces
(`census_of_made`), so a face pair that shares no area on a side could be
consumed by the cut, as a record that the cut parts is, and the smaller
touch left to that read. Whether that is sound for an operand of one solid
is the question to settle first.
