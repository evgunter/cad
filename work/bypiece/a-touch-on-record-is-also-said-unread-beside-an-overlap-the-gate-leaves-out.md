---
id: a-touch-on-record-is-also-said-unread-beside-an-overlap-the-gate-leaves-out
kind: issue
title: A touch that a door's gate recorded is also said unread, where the overlap at its end is the operand's and is left out
status: open
opened: 2026-12-29
priority: P2
---

`boolean_by_solid`, a union of whole-numbered bricks (spans in x, y, z):

- A: `[1,2]×[2,3]×[1,3]`, `[1,4]×[1,4]×[0,2]`, `[3,4]×[3,4]×[2,3]`;
- B: `[2,4]×[3,4]×[3,4]`, `[0,1]×[0,3]×[2,3]`.

In either order, two edges that lie along each other over `x = 1, z = 2,
1 ≤ y ≤ 2` are on record, as a decision of the assembly's gate. The same two are
also in `SolidRuns::unread`, as `UnrecordedContact` (`EdgeEdgeOverlap`) at
`(1, 1.5, 2)`, whose advice is to record the contact or move the geometry. The
two solids overlap elsewhere, which is the operand's own.

## The cause

Both halves are in `crates/topo/src/census.rs`, and any door whose gate reads
what it made can meet them:

- The stretch stands as a finding after its record until each of its ends is
  backed. The end at `y = 2` is a corner of one solid where the other's material
  begins, so what is there is the overlap, and no record backs it.
- `record_at_rest` leaves out the finding of a recorded touch only where another
  finding is about the same two solids, so that something still says what stands.
  `census_of_made` has dropped that other finding (`less_the_overlaps`), since an
  overlap there is the operand's. So the touch's own is kept.

The census of the same three solids whole keeps the overlap's findings, and says
the touch once.

## The cure

`less_the_overlaps` tells `record_at_rest` which pairs of solids it dropped an
overlap of, and a recorded touch of such a pair is not said again. Dropping the
finding wherever its touch is on record would be wrong: where an end is open for
another reason, nothing would say so.

## Done when

The scene has a row in `crates/topo/tests/a_boolean_of_overlapping_solids.rs`
that finds the touch on record once and `unread` empty, in both orders.
