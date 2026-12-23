# Corners fork, round 3: designer A

## The tied vertex and the embedding question

**What a tied vertex holds.** It holds the side on which one edge first stands clear of the other, together with the part that side was read over: from the vertex out to the known point that stands past the band. It no longer holds "the two curvatures are apart".

**When the body is legal there.** Only where that side is decided. A pair that is in band, unread, or Together on two different carriers is refused. Two edges along one carrier stay DESIGN's coincidence, untouched.

**Does the embedding question still get what it uses? Yes, and more soundly** (likely). I read the tangency text, not the code that asks the question, so this rests on the text. What the question takes from "curvatures apart" is that the two cells part to one side and do not cross beside the contact. That is exactly the one-sided claim plus its known point, over a stated part:

- Over a cell inside the part, the question takes the fact: no point strays more than ε to the other side, and the cells do leave each other.
- Past the part's end the two edges stand more than K·ε apart, so cells there are no longer a tangent contact and are read as any two cells are.
- "How deep they could cross beside it" is bounded by ε over the part, in place of a depth computed from 1/κ_rel.

**The ellipse test.** Ellipse 10×1 against the circle 1e-8 off its curvature:

- Today the fact "curvatures apart" is true, and its sign says inside by 1.25e-7. A question that takes it concludes the wrong side.
- Under this answer the tied vertex holds "outside, over the part to a point at most 8.9e-3 clear". The other-side excursion of 5.1e-13 is within ε. The embedding question gets non-crossing on the correct side. The body is legal.

**One sentence in "The body's tangency" must change with it.** Current: "That the two curvatures are apart is tier 3's fact where it holds one (an end, a tied vertex)." Proposed:

> That the two cells part to one side is tier 3's fact where it holds one: at an end, that the two curvatures are apart; at a tied vertex, the side and the part it was read over.

The recourse sentence ("the relative curvature's reciprocal") stays for ends. At a tied vertex the refusal names the vertex and the pair, as the paragraph's last sentence already says.

## DESIGN `[topology.tiers]` item 3

In place of "First order settles it wherever … of the vertex (a **tied vertex**)":

> The side is the one on which one first stands clear of the other, going out from what they share over the part where both run: a known point of one stands past the band off the other, and no point before it stands more than ε off on the other side. The body is legal at a meeting only where that is decided. Where two leave along different directions, their directions show it; today's means is first order, wherever the bend is bounded over that part. Where two leave along a common tangent direction (the body's tangency, below), their directions show nothing. At an edge's end (a cusp or a knife slit) tier 3 reads the side one order down: the body is legal there only where that reading decides it (the tangency is jet-determinate), and the side is kept as a fact of the edge (an **end**). At a vertex tier 3 reads the side off the two edges' own points, and keeps it, with the part it was read over, as a fact of the vertex (a **tied vertex**);

The coincidence sentence that follows is unchanged.

## B's round 2

**Agreed on the rest.** B's section 4 difference is already closed: my round 2 says within ε, and that an excursion between ε and K·ε refuses.

Two notes for the unit, neither a disagreement:

- B's point 3 is right. A cross-back before either edge stands past the band belongs to the corner's own meeting, and the crossing check must not report it separately. Neither of us checked that it does not.
- I did not check whether any reader of a tied vertex uses the second-order number itself, not just its sign. `tied_vertex.rs`'s rows read it as a sagitta against the band. A reader that needs the magnitude would have to take the known point's stand-off in its place.
