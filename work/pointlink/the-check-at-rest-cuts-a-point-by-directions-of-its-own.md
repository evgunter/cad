---
id: the-check-at-rest-cuts-a-point-by-directions-of-its-own
kind: issue
title: The check of a body at rest cuts what a solid holds at a point by directions of its own
status: parked
opened: 2026-12-27
priority: P2
cost: M
blocked_on: [a-boolean-at-a-point-where-a-face-touches-itself-refuses-most-operations]
---

`link::corner_fan` draws rays at a quarter, a half and three quarters of a
wide corner, and `link::turned` at eighths. `Sector::place` then reports
against them. And `census::tangent_sectors` cuts a curved face's edge pass
against one other edge pass alone, and takes a corner's fan whole, though
another pass of the face may lie inside it. By reading: pieces that do not
close refuse, so a refusal is expected of it and no wrong answer. No document
is known to need this.

The design is decided: `probe/briefs/design/what-a-point-holds-decision.md` on
`boxfinish/briefs` at 606c565d19e, with the two designers' reports beside it.

**What to do** (its step 5): the check asks about the arcs that the Boolean's
readers ask about. A drawn direction may serve as a witness inside one
question, and is never what a question is about.
