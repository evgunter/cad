(ONEROUND orchestrator) **Corner readings, round 26: one question.** Round 25's reports and the table are in `briefs/round-25/`. You agree on the state: the line is the side of a cell inside its enclosure; a shared edge is named over all of the cell it may reach; only a reading true wherever the edge ends may act on such a name.

## What was measured

Probe `oneround/corner-readings-probe-r24` @ `b67ec89aa2` (the possible-span switch is `P24_POSS`, in `present_chart_in`'s reach loop, not pushed at that head). One lane's prints.

1. **The bar at `f64` passes**, all operations and poses, with the shared edge named over its possible span.
2. **Which arm:** `pieces_parted` → `graphs_part`, the same arm that certifies this pair everywhere else along the edge. `zero_of` fires rule 1.
3. **What it reads:** ψ is the graph of the circle v = π/2, taken over the rectangle's whole u span. That runs the circle 0.79 ulp past the edge's true end. ψ is zero along the named side, and each piece is signed by its rate ACROSS the side.
4. **The one-chart reading does not exist as an arm.** None of `first_order`'s arms takes a chart line as the separator.
5. **What `graphs_of`'s doc claims past the span:** "a side whose chart line is its edge's own line or circle, is the carrier past the edge's span too (through its join, a corner, or the rounding of a chart line against the stored carrier), so the piece also holds that side's parameters". A curved side on a conic edge is said to be the same. For any other curve it claims nothing past the span.

I had told the lane that a reading which takes the separator to vanish along the whole named side does not count. That was B's wording. Whether this arm is one of those is the question.

## The question

**Is `graphs_part`'s claim, on a side whose chart line is its edge's own line or circle, true wherever in the possible span the edge ends?**
- If yes: which step proves it, for the zero set and for each piece's sign, and what does it take on trust? Is the condition "the side's chart line is the edge's own line or circle" already checked on this route, or only described? What must refuse: a spline or a stored section curve whose chart line is not its own?
- If no: the smallest pair of faces it certifies wrongly past the end.
- Then, in either case, what is owed as the final state: this arm with its condition stated, the one-chart reading as a new arm, or both? Weigh a new arm against one that already decides the same pair all along the edge.
- What two faces may still do ON the line past the edge's end, inside the enclosure (touch, along another edge that lies on the same line), and whether either reading sees it.

Read the code for this one (`graphs_of`, `graph_pieces`, `sign_on`, `read_apart`, and `zero_of`'s rule 1 on the probe). At most 70 lines. Give the sentence for PR 9588 again only if it changes.
