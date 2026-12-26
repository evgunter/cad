---
id: a-certified-points-member-leaves-a-reading-open
kind: issue
title: A leaf certifies which side of a solid a point is on, and a member of it answers the same side with a reading left open
status: open
opened: 2026-12-26
priority: P2
---

## The finding

`topo::point_in_solid` over a box answers with nothing left open, its middle
leaves the same record, so a leaf certifies. A member of the box answers the
same side and leaves a reading undecided. No member is known to answer another
side or to refuse.

Found by PR 11018's draws once they asked the whole question
(`crates/sweep/tests/review_curved_sign.rs`, `boxes_against_members`), about
curved edges of 15 bodies. On main (21697ef9adb) the same draw finds it too, and
more often. It counts there with every box that answers, certified or not: 130
members beside 11,739 boxes, against 68 beside 11,741 on that PR.

Where a leaf would certify, on that PR: 40 members beside 11,736 boxes at
1e-9, 43 beside 11,724 at 1e-6, and 43 beside 19,940 at 1.37e-12, over two draws.

**A witness.** The cylinder of radius 0.5 cut at 70°, a point 0.25 before
(-0.45755426875086297, -0.20160379745397405, 3.2571200215680673) along x, the box
1.393 ε to 12.219 ε along (-0.2993016328995313, 0.6792865090180114,
-0.6700659454186559). The members at 0.93 and at 1 of the way answer `Out`, as
the box does, and leave `SolidPointRead::Order` open. At 1.37e-12 a waisted body's
seam leaves `SpanRead::EndChord` and `EndRunRead` so.

**What the witness does** (traced by the second review of PR 11018). Up to
0.82 of the way along the box a member's first ray is a graze, and leaves
nothing. From there its two crossings lie 5.6 ε apart, in band, and that `Order`
stays on the record when the next ray answers. The box's first ray is set aside
too, and drops what it read, so the box answers with nothing open.

**A second cause was that PR's own**, and went with its cure: beside a shallow
ray a member's search settled nowhere where its box's did, which left a
`CarrierRead::Gap` open on the member's first ray.

## Done

When either the box leaves it open too, or the member's
reading is one that its answer does not rest on and leaves nothing.
