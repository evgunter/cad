A — corner readings, round 24 (82e2c7c80f)

**What I read and ran.** I read the landing at `7955f168e6`, in my own detached worktree. Nothing was run.
- `injective.rs:6044-6066`: `on_cell_side` and `line_on_side`. Equality: `near == at`; a posed hull reads "holds".
- `injective.rs:6396-6405`: the past reading. `p.min(q) >= 0` puts the line in `outside`; a posed line uses the max.
- `clearance.rs:7285`: `cut_at`. It tries the corner cut, then the shared cut, then the midpoint.
- `injective.rs:3877`: `corner_cut`, which cuts at `at.hi()` or `at.lo()` by the face side.
- So no cut ever lands at a line's near bound except through `corner_cut`, at reflex corners.

## 1. Round 23's rule stands (sure)
- **Far-end's "past" sends the cell to `outside`**, and that reads it as holding none of the face. The table shows every such cell holds a real sliver of face, so the claim drops part of a face.
- **That is the unsound direction.** A crossing confined to the dropped sliver is presented nowhere. On the wedge it happened to show up as a refusal; on the bar and the seam nothing reached the sliver. Being harmless there is luck about the partner, not a property of the reading.
- **No property of the body makes it safe.** The only candidate is "no partner comes within the line's width of the sliver", and that is exactly what the walk is trying to certify. A reader that assumes it argues in a circle. Nothing distinguishes the seam from the wedge except where the partner happens to be.
- **The falsified neighbouring-floats form** is the same claim made where the sliver is under an ulp wide. It fits one width, not a principle.

## 2. What the walk owes, and what a cell inside a line's enclosure may claim
- **Where it cuts: the cutter (likely).**
  - Where a line is a clip that reaches into a cell from the cell's far side, the walk cuts at the line's near bound. This is ahead of the midpoint, after the corner cut and the shared cut.
  - The part on the face's side then has the line on its side exactly (`near == at`), and equality reads it as the side.
  - What is left over is the line's own enclosure.
  - It terminates: each such cut is made once per line per lineage.
- **What a cell inside the enclosure may claim:**
  - Nothing about which side of the true line a point is on.
  - Only that every point of the face in it lies within the line's own width of the line, which the bullet concedes and the joint concession binds at 4ε in metres.
  - So the face's presence there means "this is the line": a boundary, not interior.
- **Who acts on it: the line's own readings, never a face-against-face reading of the sliver.**
  - **Line on a shared edge:** the departure across that edge, which reads the edge.
  - **Cell holds a vertex of the line** (the bar's final 1-ulp cell): the vertex is the corner named. It is read as the joint's one enclosure (round 5), by the vertex's arms.
  - **Line on no shared edge, against an unrelated partner:** the partner must be apart from the edge (the curve) by more than the line's width. That is an edge-against-face clearance. If no arm reads that today, it is the one new reading this needs.
- **One more owed fix: windows.** The coaxial seam at `Interval` has its window end at the line's far bound, "the hull of the line's own bound". By round 22's principle, a window end goes at the line's near bound, so the enclosure is not the inside of the last cell. With that, the seam would not need the cutter there (likely).
- **Cost to watch:** the cutter is a cut at a line. Every earlier form of that refused natural bodies: the cut rod's corner whose ruling lay on a cell side, the cone wedge, and the vertex mirrored.
  - The difference is that it fires only where a clip already reaches into the cell, not at every line strictly inside one.
  - But it puts lines on cell sides at corners, which is where D failed, so those legs have to be in its run.

## 3. The text of PR 9588 (likely a change to the text)
- The round-23 condition already says a claim holds for every value held. What is missing is what a cell inside the enclosure is, because that binds future readers.
- **The sentence, principle first:**

  > *A reader claims only what is true of every value an enclosure holds; so a cell that lies within one line's enclosure is that line, read by the line's own readings (its edge, its vertices) and never as face beyond it, and the walk places a cell's side at a line's near bound so that such a cell is the line's alone (currently: a cut at the near bound where a clip reaches into the cell, and a window end at a line's near bound).*

- The parenthesis is the current means. The text waits for Ev.

## 4. What would falsify it
- **Smallest body:** the bar on a reflex corner's meridian plane at `f64`, with the cutter on.
- **Print the leftover cell, one ulp wide, at the vertex:**
  - its presentation (the vertex named, or `Local`);
  - which arm decides the pair there, and its verdict.
- **It is falsified if:**
  - that cell still reaches the floor with no arm certifying it, so no reading treats it as the line or vertex. Then the claim "the line's own readings act" is false as built, and the edge-against-face reading is owed before anything lands;
  - or the cutter refuses any leg equality now passes: the wedge (5 poses, both scalars), the cone top (30), the nodes, or the injective rows;
  - or it refuses D's old casualties: the cut rod's turned and mirrored legs, the cone wedge −4.72 moved, and the vertex on a box face mirrored at 1e-12.
- **Second print, the seam at `Interval`:** whether its window's end is the line's far bound, and whether it still needs the cutter once the window ends at the near bound.
