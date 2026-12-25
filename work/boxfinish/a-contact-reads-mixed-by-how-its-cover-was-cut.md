---
id: a-contact-reads-mixed-by-how-its-cover-was-cut
kind: issue
title: A touch along a cone's ruling is recorded by whichever factor decides it first, so a box and its member can part with nothing left open
status: open
opened: 2026-12-24
priority: P2
cost: M
refs: [a-closing-creases-end-read-concedes-an-in-band-stretch-longer-than-eps]
---

Found on the draws of PR 10533 and by its review.

## What

`contact::decide_cover` (`crates/geom-brep/src/contact.rs`) records a touch
that no one decision of all the pieces reaches by the first piece's factor
that decides it. A box and its member can be decided by different factors.

**Along a cone's ruling**, the box can be decided by the ruling's, whose reach
is exact, and records one `Touch` (Zero). Its member can be decided by the
sine's, whose reach is lazy, and records `Touch` (Zero), `FoldBinds`
(Negative) and `Touch` (Zero).

## Measured

6,000 drawn covers of one or two pieces, a quarter of them each about ε, the
band's edge and unity, each read over a box and at two members, over a cone's
ruling or none. Pairs with nothing left open on either side:

| Both read | Over a ruling, differ | No ruling, differ |
|---|---|---|
| a crease | 0 of 2,104 | 0 of 1,364 |
| a touch | 128 of 1,876 | 0 of 136 |
| mixed | 0 of 110 | 0 of 98 |

No box and member read two classes. The class, and what a crease or a mixed
edge records, were cut by the cover until PR 10403: a crease's sign is now two
lengths of the whole edge (C7), and each is recorded as one decision.

## What it costs

Read from the code, none of it run on a document. The node stands, and
`resolve::vdiff` finds the two runs parted with nothing left open. The leaf is
refused and not split. **No document was seen to do so.**
