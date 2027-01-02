# Round 2, designer A

## 1. Position

**I hold: `offset(b, from edge)` is refused where it is written, and the refusal offers the distance and the axis.** (likely; the contact half is sure)

**What moved me:**
- **B's turn.** Turning a part about its own edge takes it from resting to overlapping while no point of the edge moves. So no measure of the two cells' points can tell the two apart. That is stronger than my argument from "pushing through", and it makes part of my text wrong. I withdraw "cells that can meet while one runs through the other need a sign; two edges cannot". It is true of the cells, but it reads as if the materials could not overlap.
- **B's flush boxes.** Two overlapping boxes with level tops have `offset(top, from top) = 0`. So my E3 sentence, "for a face or a part that is a touch of materials", is false too. I withdraw it (new text in 3).
- **C's reading of the census** (`census_contact_row` gives no contact row where the crossing's side reads as overlapping or undecided) confirms in code what I had from DESIGN's table. It also supplies the evidence that B asked for.
- **C's leaning edge:** the cone reads −5ε at a far end where the census found a contact. That is one more reason that the cone goes.

**What was not answered:** B does not mention that the document already reads a straight edge's line as `axis of edge`. So for straight edges B adds a second spelling of one number. B's two examples, staggered parallel edges and a hole's distance from an edge, are both said by that form.

**What I got wrong:** I said that "the axis already says it" of edges in general. That holds for a straight edge only.

## 2. The three points

**A circular edge.** `axis of edge` is the line through its centre, square to its plane. A length from the circle's own curve is a different number, and my first report should have said so.
- **The closest approach is already sayable:** `min distance(b, edge)`, as the edge ends.
- **Only B can say** the bare or the `max` offset from the circle, and any offset from an arc carried on to its whole circle. The bare one exists for a coaxial circle: the two rims of a 2 × 2 mm chamfer are 2.83 mm apart everywhere.
- **Is it needed? I found no use that is.** A washer's wall or a chamfer's size is said from its faces or from the axis. For two coaxial rims, `min distance` gives the same number. It can be added later without changing another meaning.

**One spelling.** For a straight edge, `offset(b, from e)` and `offset(b, from axis of e)` are one set of numbers. B is clean only if `axis of` a straight edge goes, and then a straight edge and a circular one need different words for "its line". Refusing leaves one spelling for each: `axis of e` for the endless line, and `distance` for the edge itself.

**What an author expects.** It depends on the edge, which is the best reason not to choose silently:
- **A straight edge:** usually the shortest line, and for parallel edges the spacing. The two agree unless the edges are staggered.
- **A hole's rim:** often the centre. Take two 10 mm holes with centres 50 mm apart. From rim a's circle, the points of rim b stand 40 to 50 mm off. The spacing is read between the centres or the axes, and the web between the holes is `min distance`, 40 mm.

So the viewer offers both readings with their numbers, `min distance` first. Python's refusal names both.

## 3. The two smaller differences

**Value or requirement.** I sign C's rule with the point-to-circle case, which C and I both list:
> A distance is a value where its closest points have a formula: between points, axes and straight edges, and from a point to a circular edge. Between any other two it is a requirement, asserted at a bound.

So `min distance` of two straight edges is a value, and of any other two edges a requirement. An upper bound, `= 0` included, is proved by one pair of points, so it should not wait for the certified sweep. At `f64` today a clearance refuses, and then the finding could not be quieted.

**E3's last bullet.** C's "between two faces that oppose each other … they touch" is still too strong. An offset does not ask that `b` lies over `a`, so two opposed faces in one plane and a metre apart read 0. I would sign:
> **An offset of 0 from a face, bare or `min`, says that `b` reaches that face's surface, carried on, and that no point of `b` lies behind it.** A `min distance` of 0 says only that the two meet. Two faces, or a face and an edge, can meet while one passes through the other, so their contact is said by the offset. Two cells of which neither is a face have no side between them, so theirs is said by the distance. That the materials touch and do not overlap is the census's finding, and neither measure says it.

`max`, for a round part nested in one like it, is the same with "behind" and "beyond" exchanged.

For DESIGN `[assertions.quiet]`, in place of "A distance between parts has no sign, so it quiets no contact", I sign B's text, shortened:
> A distance has no sign, so it quiets no contact that an offset states. Where neither cell is a face, the contact is said as a meeting, as of two axes, and an overlap there is an interference, which it does not quiet.

## 4. Could I sign the other answer?

**Yes, with one change.** B's contact rule is mine already, and its edge offset gives no false verdict: it is unsigned, says so, and refuses a bare number where there is none. The change is that `axis of` a *straight* edge goes, so that the line has one spelling. Unchanged, B has two spellings for the commonest case, which I would not sign as final. If Ev prefers the short line `offset(e2, from e1)`, that is a fair reason to take B so amended.

Going from refusal to B later breaks no document, and going back would. That is why I would start from refusal.

