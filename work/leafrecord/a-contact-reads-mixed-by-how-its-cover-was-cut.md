---
id: a-contact-reads-mixed-by-how-its-cover-was-cut
kind: issue
title: A touch along a cone's ruling is recorded by whichever factor decides it first, so a box and its member can part with nothing left open
status: closed
opened: 2026-12-24
priority: P2
cost: M
refs: [a-closing-creases-end-read-concedes-an-in-band-stretch-longer-than-eps]
closed: 2027-01-02
pr: 10403
---

Found on the draws of PR 10533 and by its review.

## What

`contact::decide_cover` (`crates/geom-brep/src/contact.rs`) answers `Mixed`
at the first two neighbours that disagree, and records those two. Both turn on
how the cover was cut.

- **The class.** An end piece that a member reads whole, as a crease closing
  there, a box may have to halve. The half at the end can be so short that all
  of it lies within the band. It reads a touch, and beside a crossing the edge
  is then `Mixed`. Neither run holds an escalation, and they answer two
  classes.
- **The record.** Where a box and its member both answer `Mixed`, the two
  pieces that disagree need not be the same two: an end's reading for the one
  can be a crossing for the other.
- **A touch along a cone's ruling: cured 2026-12-26.** The record was the way
  the first factor that decided the touch went about it, which could be the
  ruling's for the box and the sine's for its member. A touch is one question
  now, and records its answer alone (`touch`).

## Measured

6,000 drawn covers of one or two pieces, a quarter of them each about ε, the
band's edge and unity, each read over a box and at two members, over a cone's
ruling or none. Pairs with nothing left open on either side:

| Both read | Over a ruling, differ | No ruling, differ |
|---|---|---|
| a crease | 0 of 2,104 | 0 of 1,364 |
| a touch | 128 of 1,876 | 0 of 136 |
| mixed | 0 of 110 | 0 of 98 |

One of the mixed / crossing pairs, on one piece at an arm and norms near one:
the sine's coefficients are zero twice, then about 1e-8 for three, then about
1e-9, then −0.44, then zero. The member's two ends close (`EndOrder` twice).
The box records two readings of a touch and a crossing.

Over a ruling, before a touch was one question, the review drew 24,000 covers
at four seeds: of 280 pairs that both touch, 31 differ. Its row
(`a_box_and_its_member_that_cross_record_alike_over_rulings_and_norms`, on
`review/end-orders` at `d3d4f38975`) was run again at `R_SEED` 1, 2 and 3: 7
of 132 pairs over a ruling differ, and none of 11 with no ruling. One of the
7, at seed 1, on one piece:

- the sine's coefficients are the boxes [−2.97e-10, −1.60e-10], 0 and
  [−1.06e-9, 7.5e-10];
- the apex is at the finish, the arm 0.34 and the reach 1.33.

## What it costs

Read from the code, none of it run on a document. The node stands, and
`resolve::vdiff` finds the two runs parted with nothing left open. The leaf is
refused and not split. **No document was seen to do so.**

## Closed

A touch's record was cured first (2026-12-26): it is one question and records
its answer alone. PR 10403 took the rest. A crease's sign is two lengths of
the whole edge (C7), each recorded as one decision, so neither the class nor
the record turns on the cover's cuts, and no end is read by its order.
`contact`'s row
`a_box_and_its_member_that_cross_record_alike_over_rulings_and_norms` draws
both, creases and touches.
