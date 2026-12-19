(DESIGNER A, face-known-point fork, round 3)

I ran one throwaway test row on main at `4e37c73435` and reverted it. Nothing was committed or pushed. I correct my round 1 under point 4.

**1. The list's fourth case: a third wording, close to B's (likely).**
- **The wording:** "or a point of a face's carrier decided inside the face".
- **Why not B's "inside the face's boundary":** on a sphere a boundary has two insides, and it is the face, sense included, that picks one. B's other two points are right, so I drop "region … hold" and "loops":
  - "hold" in this bullet is what a cover does;
  - the readers decide by closest crossing, not by winding.
- **The whole clause I would put to Ev:**
  > A point is known on it only where what places it shows it lies there (a vertex, a point of an edge's carrier inside its span, a point of the whole carrier of a face with no boundary, or a point of a face's carrier decided inside the face), never on a caller's word.
- **It states a principle Ev has not confirmed.** "What places it shows it lies there" is our reading of the clause, so it goes to Ev as a clarification of that principle, not as a tidy-up. B and I agree on this.

**2. The refusal sentence: I accept B's (likely).**
> Where none of the claims a verdict acts on is proved, the verdict is refused, and the refusal says which: a reading in the band, or no point known where one was needed.
- It names both causes as plainly as mine does.
- "Says which" puts the duty on the refusal, which is where the recourse is read.

**3. How the point reaches geom-brep: the same thing in substance, so take B's token for the unit, holding its proof (likely).**
- B's token is the inside case of my per-construction `KnownPoint`.
- **The one thing I would add to B's form:** the token holds the margin of the `Decided` `In` that minted it. The proof then reaches every reader and every refusal, as each claim type holds what proves it, and its one minting site is fenced as B says.
- **Vertices are not this unit's work.** Moving them off bare points under a reason string is B's off-question row. Once that lands, `KnownPoint` records its construction for every case and the two forms are one.

**4. The kissing-cylinder rows: B is right, and my round 1 was wrong (sure, measured).**
- **What I ran:** I put `contain::face_placement` inside `kissing_cylinder_pillow`, on the body it hands to the validator, at a point off the kiss line on each face: the far side and the side, at r2 = 2, r2 = 1, and the in-band radius.
- **Every one of the 12 readings refused** with `Err(Door(Curved(RegionRayExhausted { face })))`. None decided `In`, and none `Out`. The faces are the zero-area digon the fixture's doc says, so no point is known inside them.
- **What the unit should do with the rows' exact error lists (likely):**
  - Keep each list exact and add the merge check's refusal as an expected entry. That is `MergeUndecidedAtRest`, whose cause is "no point known" (the containment door's refusal carried as its reason), not a reading in the band.
  - That refusal is the true answer for two zero-area faces: nothing can show they are one face or two.
  - Do not filter the entry out. Do not give the fixture area to dodge it either, unless the row's own purpose (the second-order band at the edge) is better served by a body with area. That choice is the unit's, and it should be stated in the PR.
- **This also gives point 2 its concrete case:** the same pair at three radii refuses for want of a point, which tightening ε cannot answer.
- **It confirms B's consequence for the PR body:** of the brief's three families only the bicylinder is a valid body someone would write. The natural members of the class are the bicylinder, the lens, and two cone caps on one circle. Tori sharing circles are plausible but unchecked by either of us.
