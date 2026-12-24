---
id: no-pin-shows-a-carried-trimmed-face-hiding-a-crossing
kind: issue
title: The carry's 'a trimmed face's pair is asked' is pinned by a count alone: no door builds a crossing at a trimmed face, so no pin shows one passing when the trimmed face is carried
status: closed
opened: 2026-12-06
closed: 2026-12-22
priority: P3
cost: M
refs: [a-finish-carries-the-embedding-facts-of-unchanged-face-pairs]
---

## What

The carry's unit (PR 8519) pins "every pair with a face the door
trimmed is asked" by a count: in `topo`
`a_finish_carries_unchanged_face_pairs`, the slot chain, the
untouched solid and the resting-parts cut go red when a face is matched
on its carrier and sense alone (128 asked against 140 in the slot
chain). The row's own pin list asked for the mutant to be shown as a
crossing that passes. No door builds a crossing at a trimmed face, so
none can be cut, and a hand-built one needs a face grown past its
operand's face on the same carrier, which the Euler-op fixtures do not
make.

`crates/topo/src/carry.rs` `same_face` compares the loops place for
place (the guard the mutant drops). `crates/sweep/tests/a_carried_face_pair_hides_no_crossing.rs`
shows a crossing of a carried face with a new one refusing, not one at
a trimmed face.

## Done when

A pin builds a body whose crossing lies in a pair with a trimmed face,
beside an operand holding the untrimmed face, and goes red under the
mutant.

Re-banded P2 to P3 (2026-12-24): what is owed is a pin for a guard, not a change of behaviour.

## Closed

`topo` `carry::tests::a_crossing_of_a_carried_face_with_a_new_one_refuses`:
an arm hanging over a base has its tip moved through the base's top by
hand, so its four sides keep their carriers and grow past the operand's.
It refuses beside the operand, and finishes under the mutant that matches
a face on its carrier and sense alone. It replaces the `sweep` test of the
same name, which tier 3 refused (`MixedDihedral`) before the carry was
asked, on the gate too (probe run 51172644864).

`a_crossing_of_a_carried_curved_face_with_a_new_one_refuses` beside it is
the curved case, a drum's wall carried with its rows and joints.
