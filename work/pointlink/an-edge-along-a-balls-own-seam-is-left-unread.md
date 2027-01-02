---
id: an-edge-along-a-balls-own-seam-is-left-unread
kind: issue
title: An edge that leaves along the seam of a round face is left without a class, since the face's two halves there give no reference
status: open
opened: 2027-01-02
priority: P2
cost: E
---

A prism's corner stands on a ball, one of its edges leaving along the ball's seam.
Nothing touches itself. The operation builds with the right volume and leaves the
vertex's edges unread (`BooleanNaming::unread_partners`), on which a name there
refuses (`PartnerUnread`, `crates/editor-core/src/names/emit.rs`).

On main at f563aab9b16, 300 such documents (family `plain` of the branch
`probe/self-touching-faces`, a prism's corner of 45° to 315° and a ball of three
sizes turned about its edge): 1,134 operations build, and 1,114 of them leave a
partner unread. That a document's name refuses for it was not run.

**The cause, by run.** The ball's vertex has two sectors, the halves of its one face
on either side of the seam, both of one tangent plane. The edge is on that plane at
first order, and its side of it is given by its bend, `Positive` to both. A parity arc
starts only at a sector whose plane the cone's own reading puts the edge off
(`link::Cone::reads_with`). Neither half is that, so there is no reference, and the
cone says `ReferenceInBand`. Both sides are known all the same, and say that the edge
is outside.

**Done when** that edge has its class, and the count is none.
