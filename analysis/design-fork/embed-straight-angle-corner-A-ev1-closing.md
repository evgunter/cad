## For Ev

**1. I would sign the draft with five amendments.** Each is a point where the draft says something the code does not do, or something nobody decided.
- **Order of contact.** Old: "A piece that crosses the separator has order one." New: "A piece that leaves the separator at an angle has order one."
  - Why: such a piece leaves the separator; it does not cross it. "Crosses" names the failure the proof rules out.
- **The bound beside what is shared.**
  - Old: "How far each could carry the piece across the separator is bounded as a distance and decided within ε. … Each is held within ε on its own, and they are not summed."
  - New: "How far they could carry the piece across the separator is bounded as one distance, decided within ε. … That distance is held within ε on its own, beside the shared edge's error and the vertex's gap; they are not summed."
  - Why: decision 4 of PR 8533 holds the depth beside the shared edge's error. As drafted, "each" would decide, unasked, that at order three the first and second orders are held apart.
- **Where the first order fails.** Old: "…holds zero at the shared point itself. No smaller cell changes that, so the shared point is tested first." New: "…holds zero at a point of what is shared. No smaller cell holding that point changes that."
  - Why: at an edge's end what is shared is a whole edge, not a point.
  - On PR 8533 (decision 5) you kept "test the point first" out of the clause, as the unit's method. The draft would write it in without asking, so I have taken it out again.
- **The depth.** Old: "(the first derivative at the shared point)²". New: "(the largest first derivative on what is shared)²".
  - Why: at an edge's end the contact is the whole edge, and the measurement showed the rate has to be enclosed along it.
- **The body's tangency.** Old: "Every separator between them is then tangent to one of them". New: "Every separator between them is then tangent to both".
  - Why: both leave along one ray, so a separator they lie on opposite sides of contains that ray. Under the carrier arm, one face is the separator.
- **The proof's tangency.**
  - Old: "Where no separator reads the cell, the question refuses as unread, naming the two faces and what they share. It names no recourse."
  - New: "Where no separator reads the cell, it is split. Where no smaller cell is read, the question refuses, naming the two faces and what they share. It does not refuse as a tangent contact."
  - Why: the code splits to its budget; it never refuses at once. Every refusal family carries one recourse, so "no recourse" would contradict that rule.

**2. The six assembly choices.** I agree with all six. On choice 3, I agree only with the "each" amended as above.

**3. What the text promises that the code will not do.**
- "Orders one and two are read" covers a straight angle of two curves on a periodic chart. There `reading_in` gives no reading by its lean guard, before any reading is tried, and neither unit removes the guard. Either a unit removes it, or the text says where it holds. I think the guard should go.
- "The proof chooses another separator": for the corner, that other reading is the one-curve reading. On cylinders, cones and spheres it waits on EMBEDCHART's row. "Where no separator reads the cell, it is split" keeps the text true meanwhile.

**4. For Ev: does it generalize?**

Yes. The same reading appears wherever the proof shows that something lies on one side of something else and the two are tangent where they meet.
- *The body's tangencies:* an edge's end, two faces' corners sharing a ray, one face's two edges leaving a vertex along one ray, and the lens node. There the second derivative is the two faces' relative curvature.
- *The proof's tangencies:* a corner whose two edges meet at a straight angle. The next edge can be a straight line leaving a chart line, a straight edge leaving a curve (a fillet's straight foot), or a curve leaving a curve.

Not this reading:
- **A curve tangent to a chart axis.** A graph over that axis has no bounded slope at any order, and the graph separator needs one. The fix is another axis or pose.
- **A chart that stops being one-to-one at a pole or an apex.** No higher order restores that.
- **A face that only comes close to a separator away from what the pair shares.** That is a distance held past the band, with nothing it may concede.

What still refuses:
- **The body's tangencies:** a contact or joint flat to second order, such as a curvature-continuous joint, or two faces of equal curvature touching. It refuses naming the contact; no measured body reaches it.
- **The proof's tangencies:** a cell no reading presents, after splitting.
- **A real crossing:** a crossing deeper than ε beside a contact.

## For the orchestrator

- I checked against the tree:
  - `curving`'s doc ("along every line of R across the zero").
  - The `parts` and `Departs` docs: a face lying on the separator brings no rate.
  - `reading_in`'s lean guard on periodic charts.
  - `graph_slope`'s slope hull.
- Not checked: the text and recourse of the Departure refusal family.
