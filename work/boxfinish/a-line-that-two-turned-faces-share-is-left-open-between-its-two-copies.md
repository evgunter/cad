---
id: a-line-that-two-turned-faces-share-is-left-open-between-its-two-copies
kind: issue
title: Whether two faces of one plane share more than a line is left open once the body is turned, and the piece beside the line refuses its holdings
status: closed
opened: 2026-12-26
priority: P1
cost: M
branch: boxfinish/a-shared-run-is-not-asked-past-its-ends
closed: 2026-12-27
---


**Found** by the review of PR 11693, on drawn bodies, and drawn again by its fix pass.

`region_meeting` (`crates/topo/src/boolean/overlap.rs`) is asked whether two faces of one plane share area, where they lie on two sides of one line and share that line alone. On a body whose edges run along the axes it answers no. On a turned one the two copies of the line part by a rounding, and it answers `OverlapRefusal::Unread(TouchUndecided)`. The holding is then `HeldRefusal::Overlap`, and in a document the node fails `NamingError::HoldingsUnread`.

**The least shape found.** The block of `parted_merge_rows::NO_STEP`, 2 long in x, its groove's apex at y = 1.7, z = 1. Cut it to z = 1 over y 1 to 3, x 0.5 to 1, which leaves two faces that meet along the apex. Then cut it to z = 1 over all of y, from x = 0.5 on. The new top merges with the two and is parted along the whole apex, and each piece is asked about the face on the other side. Turned about a skew axis, one of them stays open.

**How common.** The review: of 1,984 operations on turned bodies that merge a face and part it, 236 (12 %) have such a face, and of 799 on axis-aligned ones none. The fix pass: 61 of 2,250 drawn chains of one to three such cuts, all of them turned.

- Main before PR 11693 built each of the review's 236 and named each wrongly, so no right name is lost.
- No document meets it yet: after the first cut the apex runs on under the block that still stands, and the names of that node refuse already. A cure of that brings these documents here.

**Kin.** ATREST's six `inset` documents get the same answer at a **corner**, where a substitution row's face meets the kept one (`which-operand-faces-a-booleans-face-holds-follows-how-the-operand-was-written`, boxfinish). Here it is along an edge. `a-vertex-inside-a-kisss-arc-leaves-the-overlap-unread` is of two curved edges.

**Not traced.** The answer comes from `touch_arc::reads`, which the piece's middle is given to where it lies on the other face's boundary.

**Done when** two faces on either side of one line read as sharing no area at any turn of the body, and the shape above is a row at a tilt.

## Closed

**The cause.** The boundary pass reads the line's two copies as one run and leaves nothing open. `piece_meets` did not hand that on, and `touch_arc::reads` asked the two lines' carriers whether they touch near the point, following each until it stands clear of the other. Two lines a rounding apart in direction do that some 1e8 m away or more, where the reading escalates.

**The cure.** `touch_arc::reads` takes all that the pass read of the two edges. Where they share a run, and no meeting on the list may hold the point in its arc, it reads the corners at the point and does not ask the carriers.

The shape is `shared_run_rows::a_bar_trimmed_twice_holds_turned_what_it_holds_upright`. A strip between the two edges, a plug in its ring and a length over a box are the other rows there.

**ATREST's six `inset` documents are the same case, and answer.** They meet along edges, not at a corner alone. `a-vertex-inside-a-kisss-arc-leaves-the-overlap-unread` is another: there the pass itself leaves the meeting open.
