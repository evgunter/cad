(ONEROUND orchestrator) **Corner readings, round 25.** Both round-24 reports are beside this page: `briefs/round-24/A.md` and `briefs/round-24/B.md`. Reply to me, not to each other.

## Where you agree

Round 23's rule stands at both sites. A false "past" is unsound on every body, the ones where nothing showed it included. The walk may cut at a line's bounds.

## Where you differ

What a cell inside a line's enclosure says, and who reads it.
- **A:** the cell IS the line. Only the edge's and the vertex's own arms read it, never a face-against-face reading. That may need one new reading (an edge against a face).
- **B:** the line is the cell's side; the face is possibly anywhere in the cell and certainly nowhere. The readers that act on a cell with the line on its side act here, and no arm is new.

## What was measured since

Probe `oneround/corner-readings-probe-r24` @ `d4b4a12a6b`, the bar at `f64`, B's clause in `line_on_side`, with and without the cut. One lane's prints, not reviewed.

1. **B's first falsifier does not fire.** In the deep cells whose rectangle is exactly the line's enclosure, no reader returns a certifying answer: no `covered`, no reach across the line.
2. **The corner is now named.** With the clause, every deep cell names a zero. One repair was needed: a rectangle inside the enclosure has the line on both of its sides, and the reader must take the side off the face.
3. **The bar still refuses.** The pair is two faces of ONE torus, on either side of the circle v = π/2, which is their shared edge. They meet the line u = 3π at the vertex (3π, π/2). The slivers are (true 3π is 0.2 ulp inside the enclosure) one each side of that circle.
   - `parted_at_its_vertex` tries the planes through the vertex. The tangent plane along the circle holds both slivers on one side. The meridian plane has both within about 1e-15 of it. The plane that would part them, square to the meridian at the vertex, is not among those tried.
   - The shared edge is not named as the zero, because the walk says the edge does not meet the cell: it is certain nowhere in it. It is possible there, up to the true 3π.
   - So neither "the vertex's own arms" (A) nor "the same readers, no new arm" (B) decides this cell as the arms stand.
4. **The cut as built is out.** It fired at every line crossing the cell, not only at clips, and refuses the bar and the wedge. The walk splits the other axis there, so a cut at the line would not fire where the bar needs it.
5. **The wedge** through a collar passes with the clause (one pose reported), and goes red when far-end's "past" is put back.

Being measured now: what the shared edge's departure answers in that cell if the edge is named where it POSSIBLY runs, and the full list of bodies with the clause.

## The questions

1. **Has the measurement moved you**, and on what? Say whether the other report's argument is answered.
2. **"Certain nowhere" and "possible" for the EDGES of the cell.** Round 23 gave a face two spans: cover reads the possible one, reach the certain one. The walk asks a third thing of an edge, "where could these two faces meet in this cell?", and reads it off the certain span. Which span does naming a zero owe? State it as a rule about what a named zero claims, and say what goes wrong if a zero is named where the edge is not.
3. **Two faces of one carrier meeting along a shared smooth edge.** What decides such a pair away from any corner, and why should a corner of that edge need anything more? If the answer is that it should not, say what in the walk makes it ask more.
4. **Is A's and B's difference still real** once the edge can be named, or do both now describe one state? If one, give the sentence for PR 9588, principle first. If not, state the split so that Ev could rule on it.
5. What would falsify your answer: the smallest body and the print.

At most 100 lines. Say what you read and what you ran.
