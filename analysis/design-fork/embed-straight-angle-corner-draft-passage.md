# The assembled draft sent to all three designers for the closing round

Assembled by the orchestrator from the three round-three drafts. Goes in `docs/DESIGN.md` `[topology.tiers]`, after "Where tier 3 holds no fact, these readings are the only ones." and before "A cell holds none of a face only where it lies off the face."

> A face's own corner can need the same second look. Its two edges meet at a **straight angle** where they leave the vertex along opposite rays. There the second edge is tangent to the first edge's curve continued past the vertex. So the first order does not say which side of that curve the second edge stands on. That side is read one order up, over the second edge's piece at the vertex, by two readings:
> - The **bend** is how fast the edge turns off the continued curve. Its sign is read off its enclosure and held against no band.
> - The **dip** is how far the edge could stand on the wrong side of that curve beside the vertex, for the rate the first order leaves there. It is a distance, decided within ε.
>
> An edge that bends to the face's side is read as a convex corner's edge is. One that bends away, or whose bend no piece decides, is read with the first edge as one curve through the vertex. That reading asks no angle. Where neither reading holds, the corner is unread: the cell is split, and the pair refuses as uncertified where no smaller cell reads it. It does not refuse as a tangent contact. Tier 3 keeps no fact of a straight angle: the body is valid whichever way the edge bends.

Decisions the PR body states beside the text (not in the clause):
1. The dip is at most (the rate at the vertex)² ÷ (2 × the least bend over the piece), in metres through the chart's speed.
2. The dip is held within ε on its own, beside the gap the vertex already concedes (the next edge may start within ε of the wrong side). Each is within ε; they are not summed. This follows decision 4 of PR 8533.
3. The order: the one-order-up reading is tried first, the one-run reading after it. Three corners on plane charts move from the run to the reading from the shared edge; no verdict moves.
4. Not in this fork: the one-run reading on a cylinder, a cone or a sphere (EMBEDCHART's open row); the 52ε gap between faces that share nothing; the sibling row.
