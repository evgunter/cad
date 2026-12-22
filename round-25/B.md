Corner readings, round 25 — report from B

Recommendation: do not add the missing plane. The bar's deep cell is decided by the shared edge's own reading, and it does not get there because the walk names an edge only where it certainly runs. In a cell inside an enclosure, name the edge where it possibly runs, and let only readings that hold wherever the edge ends act on it.

**What I read and ran.** Ran nothing. Read the page, `briefs/round-24/A.md`, and on the landing head `4632941d93`: `Zero` and its doc (injective.rs 2915–2950), `zero_of` with its rules 1–3 and the "loose vertex adds a zero and never forbids one" paragraph (7700–7860). I located `parted_at_its_vertex` (20899) but did not read its body; what it tries is taken from your page. Probe branch not read.

## For Ev

Nothing to decide. A and B no longer differ on a point that needs a ruling (Q4 below).

## For the orchestrator

**Q1. The measurement moved me (sure).**
- My round-24 "the same readers act, no arm is new" is wrong as stated. The side clause does name the corner, and then the pair falls to a reading that cannot decide it.
- A's argument is answered in part, and it was nearer the truth than mine: the failing reading is a face-against-face reading of two slivers, which A said should never act there. What is not borne out is A's "the vertex's arms decide"; they are what failed.
- A's edge-against-face clearance is not shown to be needed. The partner here is not unrelated; it shares the edge.

**Q2. What a named zero claims (likely).**
- *The claim.* A named zero says two things: the faces meet in this rectangle only on the named set, and the separator vanishes on all of it. The reader takes the second on trust; `zero_of`'s doc says so for open sides.
- *Named where the edge is not:* the reader starts its sign from a zero that is not there. A crossing beside the edge's end is then signed away without being examined. That forges a verdict.
- *Not named where the edge is:* a strict sign is asked at a real meeting and cannot be had. That only refuses.
- *So* the certain span is the safe default, and it is right everywhere outside an enclosure. Inside one the certain span is empty, the meeting is still possible, and the cell refuses at every depth. That is the bar.
- *The rule.* Naming owes the possible span, and pays for it by what may read the name: only a reading whose claim holds wherever in that span the edge ends. A reading that uses "the separator vanishes along the whole named side" may not act on a possibly-named edge. A reading that uses only "these two faces lie on opposite sides of one keyed line" may.

**Q3. Two faces of one carrier across a shared smooth edge (likely).**
- *Away from a corner:* both are parts of one chart. They hold the same keyed edge with opposite face sides, so they lie on opposite sides of one line whatever value it has. The carrier is one-to-one over the cell. Nothing else is needed, and no plane is involved.
- *At a corner of that edge:* nothing more should be needed for the part the edge bounds. Past the vertex each face is bounded by its next edge, read the same way.
- *What makes the walk ask more:* the pair counts as sharing the edge in a cell only where the edge certainly meets it (`near_edges`, by the certain span). In the enclosure cell that is nowhere, so `zero_of` skips rule 1 and reads the vertex as loose (rule 3). That hands a same-carrier pair to `parted_at_its_vertex`, a reading for faces that meet at a vertex alone.
- *Why not the plane square to the meridian:* it would pass this body. It would also be a plane fitted to two slivers one ulp wide, which is main's slack again in another place (likely).

**Q4. One state now (likely).** Once the edge can be named, "the cell is the line, read by the line's readings" (A) and "the line is the side, the face certain nowhere" (B) describe the same cell:
- the line is the cell's side, on the side off the face;
- the shared edge is named over all of the cell it may reach;
- only readings true for every place the value may lie act.

One difference is left and it is means, not a ruling. A forbids every face-against-face reading in the cell. I would allow one against an unrelated partner, because separating a superset rectangle from a partner is true of every value and already exists. If that reading is never reached in such cells, the two are identical in practice.

Sentence for PR 9588, principle first (it replaces my round-24 corollary):

> A cell that lies inside one value's enclosure cannot be told from that value, so what is read there must hold wherever in the enclosure the value lies. A line is the cell's side; an edge that may end in the cell is named over all of the cell it may reach; nothing is claimed of where in the cell the face or the edge stops. Today the pair across such an edge is read as two parts of one chart on opposite sides of one keyed line.

The last sentence is the current means, and it is unbuilt.

**Q5. What would falsify it.**
1. *The bar at f64, deepest cell, edge named on its possible span.* Print which rule of `zero_of` fires and which arm then decides. I am wrong if it still reaches `parted_at_its_vertex`, or if the arm that fires rests on the separator vanishing along the whole side.
2. *The forgery guard.* Widen the possible span from the enclosure to a whole cell, as a mutant. Some existing soundness row must go red. If none does, nothing guards a zero named where the edge is not, and the rule needs its own row before it lands. Smallest body I can name for that row: two faces of one cylinder sharing a ruling that stops at a vertex, with a thin fin leaving that vertex along the ruling's continuation. The cell just past the vertex must not read the cylinder pair as meeting on the ruling.
3. *Your measurement in flight.* If the shared edge's departure, named where it possibly runs, certifies by a derivative along the side, that is the reading Q2 says may not act. Its passing would not confirm my answer.

**Corrections to my own record.**
- Round 24, "no new arm": withdrawn. A reading that exists is enough, but a route to it is owed.
- Round 24 did not consider that the edge along the other axis has its own certain and possible spans. Round 23's two spans were for a face only.

Confidence: no plane — likely. Possible-span naming limited to position-free readings — likely, unbuilt. Same-carrier reading reachable in that cell as the arms stand — unsure; print 1 settles it.

— B
