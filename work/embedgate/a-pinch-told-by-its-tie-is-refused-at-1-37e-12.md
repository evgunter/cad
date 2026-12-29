---
id: a-pinch-told-by-its-tie-is-refused-at-1-37e-12
kind: issue
title: A pinch told by its tie is refused at ε 1.37e-12 and embedded at 1e-12, with no place or depth over the band
status: open
opened: 2026-12-29
priority: P2
---

## Finding

`topo tied_vertex::across_rows::a_pinch_on_one_point_key_is_told_by_its_tie` is red at 1.37e-12, main's least ε, and passes at 1e-12, 1e-9 and 1e-6. Its first body, a unit drum and one of half its radius whose disc leans 7° off the first's plane, is refused by its tie:

`Uncertified { a: 2v1, b: 5v1, shared: Vertex(2v1), arm: Departure }`

Seen on the gate at 9625a47f96d, 54a3adb6e54 and 04990b3bc3b. The body is valid.

**No place or depth is over the band.** Every order-two reading of the row was printed at both ε. At 1.37e-12:

- the deepest dip read is 6e-20 of a zero band (`bent_by`);
- no point asked is off its surface by more than the band (`on_surface`);
- the sum of a place and a depth is never reached (`one_epsilon`), where at 1e-12 it is, at 6.4e-15 m or less;
- the narrow cell that is asked before a refusal (`parted_in_a_smaller`) is never asked of this pair or another, where at 1e-12 it is asked once, of another pair.

The walk stops early there: 58 readings against 362.

## Not known

What declines the pair. Only those four readings were printed. The refusal comes before any of them is over its bound.

## Next

Print, for `2v1` and `5v1` at 1.37e-12, what each face is presented as in the cell that refuses, and which separator is asked last.
