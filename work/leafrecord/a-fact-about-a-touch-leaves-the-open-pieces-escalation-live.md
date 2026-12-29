---
id: a-fact-about-a-touch-leaves-the-open-pieces-escalation-live
kind: issue
title: A touch answered NoEdge or Mixed whatever its open piece is keeps that piece's escalation live, so no box round such a member certifies
status: open
opened: 2026-12-24
priority: P2
cost: M
---

Found by PR 10838's review, and chosen there: the plain form, for want of a better one.

`rim_wedge::of_pieces` (`crates/topo/src/rim_wedge.rs`) answers `NoEdge` or `Mixed` past a
piece whose reading is open, since either is true of the touch whatever that piece is. The
piece's escalation stays live. A box that opens a piece its members decide is split for it,
which is honest and settles. **Where the piece is in band at the member itself**, no split
settles it, so no box round that member certifies, though the answer does not rest on it.

One more case of it: a piece that one face is definitely off is no part of the touch
whatever the other face reads there, and the other's escalation stays live too.

Superseding the escalation alone is no cure. A witness that decided the piece holds
verdicts there that the box's record lacks, and the leaf parts from it. The fact would have
to be the one thing on the record (ERROR-DESIGN E6): where a piece settles the touch alone,
the other pieces leave neither verdict nor escalation, in both lanes, and the answer goes
on under one name. `ATTEMPTS`'
`a-ladder-that-answers-past-a-kept-rung-leaves-the-kept-rungs-verdicts-on-the-node` is the
same question of the ladders.

No document is known to reach it.
