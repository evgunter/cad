---
id: an-assembly-leaves-flat-touches-unread-that-a-blend-of-it-records
kind: issue
title: An assembly leaves flat touches unread that a blend over the same pieces records
status: open
opened: 2026-12-29
priority: P2
---

Found by the confirming read of PR 11327 (2026-12-29), in two of some 480 random
scenes of flat pieces beside an L with one filled edge.

`blend(p ⊔ q)` records touches between flat cells that `blend(p) ⊔ q` says it did
not read. The blend carries a record that the `⊔` made before the fill was there.
Assembled after it, the same two solids are read afresh, and a pair among them
does not decide, so none of their touches is recorded. The blend's answer is the
better one. The two differ all the same, and DESIGN `[operations.operators]`
says that they are one.

The scenes are in the reader's `r-one.txt` and `r-multi.txt`
(`crates/editor-core/tests/review_c/scenes/` on branch
`bypiece/review-11327-cq7m3`); the read did not name the two.

**Done when** the two scenes are named, and the assembly records there what the
blend carries, or the row that reads scenes says why the two may differ.
