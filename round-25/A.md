A — corner readings, round 25 (a652c44f15)

**Read:** this page, and `briefs/round-24/B.md`. My round-24 reading of the landing at `7955f168e6` (`line_on_side`, the past reading, `cut_at`, `corner_cut`) still stands. I did not read the probe at `d4b4a12a6b`. **Ran:** nothing.

## 1. Has the measurement moved me? Yes, toward B (likely)
- **B's clause names the corner, and its falsifier did not fire.** No reader in the enclosure cell relied on the face filling it. That answers my worry that a cell inside the enclosure needs its own arms: B's "the line is the cell's side; the face is possibly anywhere, certainly nowhere" is the claim, and it is true of every value.
- **My proposed edge-against-face reading is not shown to be needed.** The bar did not fail for want of it. It failed because the shared edge was never named. I withdraw it as a requirement and keep it only as a falsifier (section 5).
- **What is left of my round-24 position** is "the line's own arms decide": the shared edge's departure and the vertex. That is what this measurement says is missing. It is the same claim as B's, once the edge is named (section 4).

## 2. Which span a named zero owes: the possible span (likely)
- **A named zero claims** that in this cell the two faces meet at most on that edge.
  - The claim must hold for every value. So the zero is named wherever the edge may run: the cover's span, with its end read as the joint's one enclosure (round 5).
  - It is not named only where the edge certainly runs. That is reach's span, and it was the wrong one to ask.
- **Not naming it where it may run is what failed here.** The faces may meet in the cell (up to the true 3π), yet the walk treats the cell as one where they cannot. Then it looks for a separating plane, and none exists, because they really do meet on the circle.
  - That is a refusal here, but the direction is the dangerous one. A reader that went on to certify "apart" there would hide the meeting.
- **Naming it where the edge is not:**
  - The claim "they meet at most on the edge" stays true but is weaker.
  - The risk is in the arm. Departure reads the edge's direction and the faces' leaving directions. Past the edge's end, that reading would use a continuation that is not the body: at a vertex the boundary turns into another edge.
  - So the rule has a second half: an arm acting on a named zero reads the edge only over its possible span. At the end that is the joint's enclosure, never an extension past it.

## 3. Two faces of one carrier along a shared smooth edge
- **Away from any corner, the carrier decides.** On one carrier, the two faces lie in disjoint chart regions either side of the shared held line (here v = π/2, held exactly). The carrier's chart is injective over the window, so they meet only on that line. This is `one_sphere`'s statement for any carrier, and the same thing departure across a shared edge reads in the chart.
- **At the corner, nothing more should be needed.** The second line (u = 3π) ending at the vertex does not affect the v separation. In the cell inside the u enclosure, the two slivers still lie either side of v = π/2.
- **What makes the walk ask more:** the zero is named from reach's span. The shared edge's certain span ends short of the enclosure cell, so the edge is not named. The walk falls through to `parted_at_its_vertex`, which tries planes in space, and one carrier's two faces meeting smoothly have no separating plane at their shared edge.
- So the fault is the zero's span, not a missing plane (likely). Adding the plane square to the meridian would treat the symptom.

## 4. Is the A–B difference still real? No: once the edge can be named, it is one state (likely)
- B's "the readers that act on a cell with the line on its side act here, no arm is new" and my "the line's own arms decide" describe the same thing: departure across the shared edge, and the vertex as the corner.
- **For PR 9588, principle first:**

  > *A reader claims only what is true of every value an enclosure holds. So a line whose enclosure holds a cell's side, or the cell, is that cell's side: the face is possibly anywhere in the cell and certainly nowhere in it. And a zero between two faces is named wherever their shared edge may run, claiming that they meet in the cell at most there, its arms reading the edge over that span only. (Currently: the walk cuts at an enclosure's bounds, and the zero is named from the edge's possible span, its end the joint's one enclosure.)*

- The parenthesis is the current means. The text waits for Ev.

## 5. What would falsify it
- **Smallest body: the bar at `f64`, with B's clause and the zero named from the possible span.** In the deep cell (rectangle = the line's enclosure at vertex (3π, π/2)), print:
  - whether the shared edge v = π/2 is named;
  - departure's verdict there, and what it read: the chart separation either side of the held line, or planes.
- **It is falsified if** departure still fails with the edge named. Then the deciding statement (one carrier, disjoint chart regions, meeting only on what they share) is not among the arms, and it is the one arm owed. Name it, rather than add the square plane to `parted_at_its_vertex`.
- **Guards that must stay red with zeros named from the possible span:**
  - the three ball guards;
  - B's slot narrower than one enclosure, which must refuse, never embed;
  - a box edge ending at a vertex where it turns, with a partner crossing just past the end. Departure there must not read the edge past its end; print the span the arm used.
- **Then the full list with the clause:** the six round-24 rows and the wedge through the collar, read by assertion.
