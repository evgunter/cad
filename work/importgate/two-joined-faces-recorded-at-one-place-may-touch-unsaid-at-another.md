---
id: two-joined-faces-recorded-at-one-place-may-touch-unsaid-at-another
kind: issue
title: Two joined faces that a record says meet at one place may touch, unsaid, at another
status: open
opened: 2026-12-26
priority: P2
cost: M
refs: [11653, an-op-that-joins-two-pieces-of-an-operand-does-not-settle-how-they-meet]
---

An op that makes one solid of two pieces of an operand settles how they meet
(`settles_the_pieces_it_joins`, `crates/topo/src/boolean/ops.rs`). It asks of
each two faces that nothing parts whether their meeting is stated: whether a
record names a cell on each, or they share a point (`Unparted::stated`,
`crates/topo/src/census.rs`). A finding of the operand's census at cells of the
two faces refuses all the same. One that says only that the two were not read
against each other is closed by the statement, wherever on the faces it is.

**The gap.** Two curved faces recorded where they meet at one place, which also
touch at a second place inside both, leave no edge or vertex at the second. The
census says there only that it could not look, the statement of the first
closes that, and the op builds the touch in, unsaid. One such body is built
("The pose", below).

The statement is wider than the piece's own: any record of the result with a
cell on each of the two faces counts, so where a face of the other operand has
merged with one of them, a record of that operand's touch does too.

**Why the statement is trusted now.** The reading that answers for a pair that
nothing states, a union of the two pieces alone, reports any meeting, the stated
one too, so it cannot say of a pair that has one that it has no other.

**What retires it:** the embedding question at every finish
(`work/embedgate/the-at-rest-gate-certifies-embedding.md`), or a reading of two
curved faces that lists where they meet.

## The pose

Found by the review of SECTARMS' lane on touching cycles, 2026-12-28, and
measured on its branch at ε 1e-9.

A ring: a torus about z, R 1, tube 0.3, turned 0.4 about z, its walls the upper
half and the lower. A rod: along x, radius 0.25, its axis at z 0.55, from
x −1.6, its right end cut to a ridge that stands along z at x 1, y 0. The rod
kisses the ring's upper wall at `(1, 0, 0.3)`, at a vertex of the rod, and at
`(−1, 0, 0.3)`, inside both walls. The operand is the two as one body with one
vertex–face record, at `(1, 0, 0.3)`. It has to be handed in: the kernel's own
ring ∪ rod refuses.

- **The block** `(−2..2, −0.6..6, −0.7..1.2)` **less the operand builds**, at
  volume 48.414917611. The cavity's two walls hold both touches, and the
  record of the one states the pair. It does so with the rule as it was before
  that lane, and as it is after.
- The block with y ±0.6, which cuts the ring's walls between the two touches,
  refuses `JoinedTouchUnsettled`. So does the first block cut off at x −0.5, 0
  or 0.9, and the union with a slab or an arm across the ring's hollow. There
  the second touch lies on pieces that hold no part of the record
  (`a_ring_and_a_rod_with_one_of_their_two_touches_on_record_refuse`,
  `crates/sweep/tests/an_op_settles_how_the_pieces_it_joins_meet.rs`).

## Done when

Two joined curved faces that a record says meet at one place, and that touch
unrecorded at another, refuse, and the pieces that only meet where the record
says are joined as before.
