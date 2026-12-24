---
id: a-contact-reads-mixed-by-how-its-cover-was-cut
kind: issue
title: A contact's record, and whether it reads Mixed, turns on how the reader cut and ordered its pieces, so a box and its member can part with nothing left open
status: open
opened: 2026-12-24
priority: P2
cost: M
refs: [a-closing-creases-end-read-concedes-an-in-band-stretch-longer-than-eps]
---

Found on the draws of PR 10533 and by its review. The PR cures the same fault
for a crossing and leaves these. Main has them too: the PR changes no answer.

## What

`contact::decide_cover` (`crates/geom-brep/src/contact.rs`) answers `Mixed`
at the first two neighbours that disagree, and records those two. Both turn on
how the cover was cut. A touch's record turns on which factor decided it.

- **The class.** An end piece that a member reads whole, as a crease closing
  there, a box may have to halve. The half at the end can be so short that all
  of it lies within the band. It reads a touch, and beside a crossing the edge
  is then `Mixed`. Neither run holds an escalation, and they answer two
  classes.
- **The record.** Where a box and its member both answer `Mixed`, the two
  pieces that disagree need not be the same two: an end's reading for the one
  can be a crossing for the other.
- **A touch along a cone's ruling.** The record is the touch of the first
  factor that decides one. The box can be decided by the ruling's, whose reach
  is exact, and records one `Touch` (Zero). Its member can be decided by the
  sine's, whose reach is lazy, and records `Touch` (Zero), `FoldBinds`
  (Negative) and `Touch` (Zero).

## Measured

250,000 drawn covers of one or two pieces, each read over a box and at one
member of it, with no ruling and norms of one. The coefficients are drawn
about the band's edges, so the rates are not a body's. Pairs whose records
differ with nothing left open:

| Box / member | Drawn | Differ, nothing open |
|---|---|---|
| crossing / crossing | 15,821 | 0 |
| touching / touching | 23,753 | 0 |
| a jump of sign / the same | 300 | 0 |
| mixed / mixed | 26,966 | 5,416 |
| mixed / crossing | 68 | 68 |
| mixed / a jump of sign | 277 | 194 |

One of the mixed / crossing pairs, on one piece at an arm and norms near one:
the sine's coefficients are zero twice, then about 1e-8 for three, then about
1e-9, then −0.44, then zero. The member's two ends close (`EndOrder` twice).
The box records two readings of a touch and a crossing.

Over a ruling, the review drew 24,000 covers at four seeds: of 280 pairs that
both touch, 31 differ. Its row
(`a_box_and_its_member_that_cross_record_alike_over_rulings_and_norms`, on
`review/end-orders` at `d3d4f38975`) was run again at `R_SEED` 1, 2 and 3: 7
of 132 pairs over a ruling differ, and none of 11 with no ruling. One of the 7,
at seed 1, on one piece:

- the sine's coefficients are the boxes [−2.97e-10, −1.60e-10], 0 and
  [−1.06e-9, 7.5e-10];
- the apex is at the finish, the arm 0.34 and the reach 1.33.

## What it costs

Read from the code, none of it run on a document.

- **Where both answer one class and their records differ**, the node stands,
  and `resolve::vdiff` finds the two runs parted with nothing left open. The
  leaf is refused and not split.
- **Where the box says `Mixed`**, it turns on who asked. Check 4 refuses the
  edge (`edge_wedge`, `WedgeRefusal::Mixed`). A node that fails so is split
  (`drive::classify_replay` answers `Bisect`), unless its record turned.
- **A loft catches it and goes on.** `state_junction`
  (`crates/sweep/src/loft.rs`) reads `CertifyError::ContactTurns` as
  `OneWall::ContactTurns` and states the junction as one wall's image. So a
  box may describe a junction otherwise than its witness does. Not traced:
  whether check 4 stops that body.

**No document was seen to do any of these.**

## Before building

EMBEDSMOOTH's
`a-closing-creases-end-read-concedes-an-in-band-stretch-longer-than-eps`
rewrites this reader's ends on a ruling of Ev's (PR 9884): a station in an
end's approach refutes nothing. That may cure the class; run the draws again
after it.
