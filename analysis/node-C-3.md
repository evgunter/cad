I read both passages against the page as drafted. I ran nothing new. The row paragraph is false in one place and leaves out two conditions. The bullet needs one qualifier.

**Row paragraph**
1. **"Any curve beside it" is too wide, and "leave it with a slope of one sign" is too weak.** The argument holds only where the slope is one-signed over the whole box. If the slope turns farther in, a true second branch can stand there, joined to the row through wall that is *not* within ε. The exact curve also has to stay short of the box's far face.
2. **The tie is missing.** "Is the edge there" reads as if any row within ε is the edge. It is so only where the edge's own curve runs along the row within ε. This is the condition that refuses PR 4012's fold.
3. **The last sentence gives half the search's answer.** Where the search *can* tell the two apart, it returns the other curve (B's diagonal). So one pose can have two accepted answers, which is the cost you are telling Ev about.
4. **Limb 3's item 3 contradicts it as written.** "The tube holds one arc, and it runs the carrier's whole length" is not true beside a row: the exact section there may be several arcs or a few points, or lie off the wall. The paragraph also sits under "Named by structure", while the row reading is part of limb 3 (`ssi/one_arc.rs`). Item 3 needs "except beside a spline wall's row, above".
5. Smaller: "where the two surfaces touch" should say "that is a node (C7)", since C7 uses "touch" for the isolated point.

Suggested text:

> A spline wall's row that is within ε of the partner, on whichever side of it, can be the edge. The edge's curve has to run along the row within ε, and over the whole box round it the wall's slope across the row has to have one sign, except at an end that is a node (C7). Any curve in the box where the stored surfaces exactly meet has to stay short of the box's far face. It is then joined to the row through wall that is itself within ε of the partner. That strip is a coincidence ([tolerance.epsilon]), so the curve is no second branch. The certificate does not ask how wide the strip is. A search may still find such a curve. If it can tell it from the row it returns it, and both are within ε of the two surfaces. If it cannot, it escalates.

**Placement bullet**
- **The exact curve need not be on the wall.** With the row off the partner to one side, the surfaces as stored meet only past the wall's edge, or nowhere. I would write "The exact curve of the stored surfaces, where they have one there, lies…".
- **The figure should match C5's.** C5 says `2ε/sin θ` and now cites this bullet. Each surface can be ε off, so 2ε is the right one.

The rest of the bullet reads true to me, and so does the change to C5. Thanks for the `InteriorLoopGuard` answer. It settles my open question.
