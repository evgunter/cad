# Round 2, designer B

## 1. Position now: I move to A and C. `offset(b, from edge)` is refused where it is written.

**What moved me:** `axis of edge` already exists. I checked it: `PoseDef`'s axis in `crates/editor-core/src/pose.rs` reads "a straight edge's line, a circular edge's axis". My round-1 report did not know that operand.

**Was my argument answered?** Yes, on its one load-bearing case. I argued that two staggered parallel edges need the line carried on to have a bare offset. `offset(e2, from axis of e1)` says exactly that. So my form would be a second spelling of one meaning, which `[one-way]` forbids. My own report used that same argument against `offset(b, from vertex)`; it applies equally to a straight edge.

**What I hold:** the fact that the number from an edge should be about the edge, not the faces beside it. All three reports agree on that, and the refusal keeps it.

## 2. The three points to weigh

**`axis of edge` for a circular edge** is the axis of its circle, not the circle. So under the refusal, a length from the circle's own curve carried on is not sayable in one word. What is sayable:
- `min distance(x, edge)`, from the edge as it ends. For a rim that is one whole turn, this is the circle.
- `offset(x, from axis of edge)`, the radial distance from the axis. "On the rim's cylinder" is that number equal to the radius.
- The gap that remains: the whole circle of an edge that is only part of a turn. I know of no use for it. `diameter` already reads such an edge's radius. Contacts are stated as the edges end.

So it is not needed, and by `designer.md` ("don't build for an imagined case") it should not be built. My round-1 form would have built a carrier for circles that nothing asks for, and refused every other curve anyway.

**One spelling per meaning** decides the straight edge, as above. It also removes a hazard in my form: the same words `from edge` would have meant a line in one document and a circle in another, and a spline would have refused.

**What an author expects who picks an edge:** the ruler's number, `min distance`, which is to the edge as it ends. My corner table showed the two differ past the edge's end (0.5 from the line, 2.06 from the edge). The line is the less expected of the two there, so it should be the one that takes the extra words `axis of`. For two parallel straight edges the viewer offers both, as A and C say.

**A cost that I accept:** `offset(x, from axis of edge)` reads oddly for a sharp box edge, which nobody calls an axis. That is a matter of the viewer's label ("from the edge's line"), and not of the document's words.

## 3. The two smaller differences

**Value or requirement: I sign A's and C's rule.** It is E3's own principle (a value where there is a formula), and my round 1 left it open.

> A distance is a value where its closest points have a formula: between points, axes and straight edges, and from a point to a circular edge. Any other is a requirement, decided at its bound.

I also sign A's point that `= 0` needs no sweep: a distance is never negative, so one pair of points within ε proves it, and the census has that pair. This matters if today's clearance refuses at `f64`, since a refused assertion quiets nothing. I did not verify that refusal myself; it is A's claim.

**E3's last bullet.** The sentence I would sign:

> **An offset of 0 from a face says that `b`'s points touch that face and none enters its material.** Which way the two materials lie is read beside it: for two faces, whether they oppose each other; for an edge or a vertex, by the census, which reports an overlap as its own finding. Two edges, an edge and a vertex, or two vertices have no side to enter by: their `min distance` of 0 says that they meet.

Why this and not A's or C's as written:
- C's opening ("between two faces that oppose each other, an offset of 0 says that they touch and do not enter") is true, but drops the rod on a plate and the edge on a face, which the bullet also has to cover.
- A's ("for a face or a part that is a touch of materials") is not quite true: two boxes that overlap with their tops flush read 0. C's own table makes the same point.
- Both are otherwise compatible with mine, and I would sign either with that one correction.

## 4. Could I sign the other answer as a final state?

**Yes, without reservation.** It is now my answer. The text I would sign for E3 is C's, with A's closing clause:

> **What follows `from` has a side or is an axis**: a face, a plane or an axis. An edge bounds two faces and does not say which is meant, and a point carried on is still that point, so neither is measured from. How far something is from them is a `distance`, and a straight edge's endless line is its axis.

Two notes for the orchestrator:
- **Reversibility favours the refusal.** A refused form can be admitted later; a form withdrawn from saved documents is harder. If an author ever needs the whole circle of a partial arc, it can come then as its own operand.
- **The refusal's message should name all three ways out**, as C's does: `min distance` of the two, `axis of` the edge for its endless line, or the face whose side is meant.

Confidence: sure that the link reading goes and that contacts of lower cells are `min distance = 0` (unchanged from round 1). Likely, now, on the refusal; the residual doubt is only how often authors want the spacing of staggered parallel edges, which costs them two more words.

