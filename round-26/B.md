Corner readings, round 26 — report from B

Answer: yes for a side whose chart line is its edge's own line or circle, on one condition, and my round-25 wording that excluded this arm was too coarse. Keep this arm with its condition stated. Do not add a one-chart arm.

**What I read and ran.** Ran nothing. Read on the probe at `b67ec89aa2`: `graphs_of`'s doc and `graph_pieces` (22830–23060), `Along::of`, `Along::over`, `Along::ending`, `Along::under_graph` (3066–3225), `sign_on`'s doc (19520–19635), `read_apart`, `graphs_part`, the `on_edges` closure and the `Zero::Side` build in `present_chart_in` (6736–6800), `zero_of` (read last round on the landing). `P24_POSS` is not at that head, so I did not see the switch itself. I did not read `sign_on`'s body, only its doc.

## For Ev

Nothing to decide.

## For the orchestrator

**Correction first.** Round 25 said a reading that takes the separator to vanish along the whole named side may not act on a possibly-named edge. That lumped two things. What may not be taken on trust is a zero that depends on where the edge ends. This arm's zero does not.

**Why the claim is true past the end (likely).**
- *The zero set.* ψ is the graph of the edge's carrier, a whole circle or line, over a piece `graph_pieces` widens to the side's own parameters (`along.ending`, folded into `reached`). `under_graph` then asks that the side's parameters lie in the piece. So "ψ vanishes along the side" is a fact about the chart line being that circle. It holds at every u of the rectangle, whether or not the edge runs there.
- *Each piece's sign.* It is the rate across the side over the whole rectangle. The rectangle is a superset of the face's part, so the sign holds for the face wherever the line and the edge's end truly are.
- *What that proves:* the two rectangles' images meet only on the circle, over the rectangle's span.
- *What it does not prove:* that the stretch of circle past the edge's true end is the shared edge. Both rectangles hold it. That stretch is conceded, not examined.

**The condition that makes the concession safe.** The possible span exceeds the certain span only by the end vertex's joint enclosure. Then the conceded stretch (0.79 ulp here) lies inside the enclosure of a vertex both faces hold, which is what the bullet already concedes at a joint. Named any wider, the arm certifies a meeting nobody read. So the condition belongs to the naming, not to this arm.

**What it takes on trust.**
1. That the stored carrier is the chart line's image. `Along::of` reads only the KIND (analytic surface, every rim a `Line` or `Circle`), and its doc says so: which line or circle is tier 3's check 8. Checked on this route by kind, described for identity.
2. That the face lies inside its rectangle past the edge's end. See the reflex case below.

**What must refuse.** A side whose chart line is not its edge's own (a spline, a stored section curve): `whole` is false, the piece is not widened, and ψ is the stored carrier over the edge's span only. Past the span nothing says ψ vanishes on the side. `under_graph` passes such a side only on `on_edges`, and `on_edges` is read from `line_ranges` and `covered`. If the possible-span switch also feeds that, a spline side is named zero past its carrier. I could not tell from this head (unsure). It must stay on the certain span.

**What two faces may still do on the line past the end, inside the enclosure.**
- *Touch along other edges lying on the same circle.* The arm sees ψ zero there and concedes it. Sound only by the joint condition above; the one-chart reading would concede the same.
- *A face reflex at the vertex.* Past the edge's end it lies on both sides of the circle. A rectangle clipped at the circle over the whole span then drops real face, which is far-end's fault again on the other axis. In the bar's cell this cannot happen if the cell's own side stands at the circle, since the part across belongs to the neighbouring cell. In a cell inside the u enclosure that straddles the circle, it can. Neither reading sees it; the presentation must not clip there. I have not checked which the code does (unsure).

**Final state: this arm, condition stated; no new arm (likely).**
- The one-chart reading would prove the same separation from the same premise (the chart line is the carrier), and would need its own concession at the same joint. It adds an arm that decides nothing this one does not.
- This arm already decides the pair all along the edge, so the corner is read as the rest of the edge is. That is what round 25's Q3 asked for.
- Round 25's sentence for PR 9588 changes in its last line only: "Today the pair across such an edge is read under the edge's own graph, whose zero is the carrier's and not the edge's span." The principle lines stand.

**What would falsify it.**
1. *Reflex straddle:* the bar's body, a cell inside the u enclosure whose v span holds the circle strictly inside. Print the rectangle and the zero. Wrong if it is a `Zero::Side` clipped at the circle over the whole u span.
2. *Spline side:* two faces of one spline surface across an iso-line edge that ends at a vertex, possible span on. Print `whole`, `on_edges` and `under_graph` in the enclosure cell. Wrong if `under_graph` is true there.
3. *Wide naming:* widen the possible span past the joint enclosure, as a mutant. A soundness row must go red; if none does, the joint condition is unguarded and needs its own row.

Confidence: the zero and the signs are position-free on an own line or circle — likely. The concession is bounded by the joint — likely, by construction of `Use.image`'s ends, not checked here. Spline and reflex-straddle cells refuse as built — unsure.

— B
