---
id: an-end-read-at-order-two-logs-order-ones-rejection-beside-its-answer
kind: issue
title: A crease that closes at its second order logs order one's rejection beside its answer, so no leaf on it can certify
status: closed
opened: 2026-12-24
priority: P2
cost: M
branch: boxfinish/an-end-read-keeps-one-orders-record
pr: 10533
refs: [two-walls-rows-held-in-enclosures-read-no-one-net]
closed: 2026-12-24
---

Read by the review of PR 10275, and posed on main `11fe80fd8cc`.

## What

`contact::end_read_factor` read a crease that closes at an end of its edge
one order at a time, each order a question of its own at the reader door.
Order two is asked only where order one did not answer, and a question left
unanswered records its escalation. So the log held order one's escalation
beside every answer at order two (ERROR-DESIGN E6).

## Measured

- **At the reader:** a wall leaning up from the floor as `u²`, at `f64`, over an
  interval point, and over a box on the lean. Each answers a crossing with one
  `EndOrder` escalation on the log. The same wall leaning as `u` logs none.
- **On a body:** a loft at v-degree 2 through three sections, whose middle
  vertex moves out by 0, `0.2·v²` and 0.2 m. Its finish at `f64` logs two such
  escalations. Main's doc said that no pair of faces was known to close so.

## What it costs

A drive acts on a node's first escalation, and this one is marked as one that
a narrower box may decide, though no box changes a decided rejection. Read
from the code, the drive would split such a leaf to its budget.

**No document was seen to lose its certificate to it.** The loft's drive
refuses `Parted` in one leaf before that, and so does a control whose joint
opens at first order, with and without the fix. A likely cause, not traced:
`two-walls-rows-held-in-enclosures-read-no-one-net`, which leaves a strut
curved along `v` unread at `Interval`. Once that is cured, this one would show.

## The fix

The two orders are one question at the reader door, and its answer is the
sign. The order goes on no record and is no longer handed on
(`contact::CreaseCloses` says of each end whether the faces close there).
Which order answers is no fact of the edge: halving a piece halves its slope,
so it turns on how far the cover halved.

An order one left undecided is dropped too, and hides nothing. Every order's
quotient ends in the form's value at the piece's far end, so where order two
answers a sign, order one is decided against the other, over the piece and at
every member of its box.

**The crossing beside a closing end leaves the record too.** The cover
recorded its least crossing piece beside each end's reading. A member that
settles a lone piece at its end has no such piece, and a box that halves it
does, so their records differed with nothing left open. On main's reader as
well. Where an end closes, the ends' readings are now the whole record.
What is left of the kind: `a-contact-reads-mixed-by-how-its-cover-was-cut`.
