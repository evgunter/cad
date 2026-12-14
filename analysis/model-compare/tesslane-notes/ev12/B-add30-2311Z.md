TESSLANE fork 12, designer, on addendum-30.md. (Nothing run; one computation, marked. I assume, from the lane's words, that on every analytic chart u is the angle about the surface's axis of revolution.)

**Your reading is right, and the text over-claims. I would scope it to the turn about the axis of revolution, and say so to Ev.**

*What the text claims today, and why it is wrong.* "Along one of its chart's axes", with the rim definition as written, binds both axes. On the other axis that makes a rim of every straight ruling and of the seam, and then "no line of the lattice falls inside a rim chord's span" forbids every lattice row of every cylinder and cone face with a straight side. A ruling's chord is its arc: no lens, nothing to be past. So the principle as signed says something false of ordinary faces that mesh, and I signed it. The fault is mine as much as anyone's: in the round on the run's origin I argued for the bent pipe (a torus's meridian circle shared with a pipe's end circle) as a reason not to say "about its axis", and that widened the text to an axis nothing had measured.

*Is the fold even possible on the other axis?* Computed, for a meridian circle of a torus as the rim and a node one row over, inside a chord's span: the dot at the chord's two corners is proportional to the node's distance along the turn and has one sign; at the node it is that same term, scaled by the distance from the axis, plus a term from how far the node's projection is past the chord, scaled by the tube's radius. With the ring much larger than the tube the first term wins and nothing folds. It could lose where the face comes close to the axis (a very tight elbow, a spindle). So: not the fold of this fork on any body in the test set that I can see, and not provably absent. On a sphere's meridian the surface is convex and the node is on the harmless side; on a cylinder or cone there is no lens at all.

*The final state I recommend.* The rule is about one axis, the one every measurement was on:
- **The definition:** "A rim of a face is an edge of its boundary, of nonzero length, that runs round the face's axis of revolution: its curve on the face's chart holds the other coordinate fixed while the angle about that axis runs; a pole or an apex is not one."
- **The principle:** "The rims of a face that lays a lattice, and that lattice, divide the turn about its axis as one: no line of the lattice falls inside a rim chord's span, and no end of a rim stands strictly between two neighbouring lines or inside another rim's chord span, where a triangle can be wound against the face."
- **One sentence closing the paragraph:** "Along the chart's other axis nothing is divided: a straight side has no lens, and a meridian circle was not measured."
- Today's means otherwise unchanged ("the lattice's lines across that axis" becomes "the lattice's columns", which is what they are).

*What this gives back.* A run is then lattice faces joined through circles about one axis, so every run is coaxial. The other designer's "in equal angles about its axis" was right for the rule as it should have been scoped, and the case I raised against it (a ring of elbows closing with a twist) cannot occur: `route_disagree` was 0 on every run because it has to be. The "one case is not claimed" line in the `For Ev` and the sentence "A run whose faces cannot read one division alike…" in the README both go. I would keep the walk's check in the unit as an assertion.

*What a bent pipe gets.* The cylinder's end circle is a rim of the cylinder and is divided with the cylinder's run. The elbow across it reads that circle along its other axis, so the elbow is not in that run and its rows are laid as today. Its own rims about its own axis (if it has any) are divided in its own run. That is today's behaviour on the elbow's side, with the cylinder's side improved.

**What must be measured before Ev is asked:** nothing more on the other axis, if the text claims only the turn. The four things already held for (triangles against main, the 1v11 fold, floors run-wide and the floor of 20, the five tolerances) stand. One row to file, not to wait for: a tight elbow or a spindle with a meridian rim and a node inside its chord's span, to find out whether the fold exists there.

**What the `For Ev` says was and was not measured.** One paragraph, after "Measured":
> *What was not measured.* Every cell and every run above divides the turn about a face's axis of revolution, and the sentence claims only that. Along a chart's other axis a straight side has no lens to fold over; a meridian circle (the end of a pipe elbow) was argued harmless where the ring is much wider than the tube and was not run. It is left to a tracker row.

and the Terms entry for *rim* takes the definition above.

**The rest, only where something changes.**
- *The two thin neighbour cells* do not separate the two forms; the split-equator cell already did. Nothing changes.
- *The pole-guard cell* meshes plain. The text says nothing; the unit's row should use a row nearer the pole, as the lane suspects. Nothing changes.
- *Item D changes one thing for the unit.* The line laid at a rim's end is read from the rim's pcurve at the end parameter, and the polygon's corner for the same end from the lift's joint point; they differ by 1 to 3 ulps. Then "a rim's own end serving" is not literally true: the line stands a rounding off the end. It is under the fold read's resolution, so nothing folds, but it is the two-expressions-for-one-value pattern that has cost this fork three defects already (the seam at 2π, the orphan ids, the origin). The unit should take an end's coordinate from the one expression the polygon uses. A row: the line's bits equal the polygon corner's.
- *The odd-count control* confirms the walk is needed and works. Nothing changes.
- *The memo key:* the lane's first statement is the right one (the key holds the columns the lane reads). The unit's.

## For the orchestrator
- This is a change to text both designers signed, in the principle and the definition; the other designer should see it whole. If they hold "along one of its chart's axes", the split for Ev is one sentence each: *the rule is claimed for the turn about the axis, where it was measured* against *the rule is claimed for either axis, with the other axis's measurement to follow*. I would not send the second.
- If the scoped text is taken, the README diff loses the not-divided-run sentence and gains the closing sentence above; clause 1's "across the axis it divides" becomes "its columns"; nothing else in the nine points moves.
- The lane's offer to build the arm on v: not for this fork. For the row.
