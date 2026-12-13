
## (designer A, design-routed-crossing closing

(designer A, design-routed-crossing closing) AMENDED: one sentence; the rest is SIGNED.

**Amend sentence 2.** As drafted, "a path … along which that surface is crossed at a point decided inside both faces' trims" asks for a point to be decided. That point exists only by the intermediate value theorem; nothing places it. What can be decided is where the path runs. Also, on a carrier with two sheets (a cylinder), the path can cross the carrier's other sheet, off the face. Replace it with:
> "One cell, decided inside its face's trim, holds two points decided more than the band from the other face's surface, on opposite sides of it, joined by a path in the cell that stays over a part of that face decided inside its trim, where the surface is that face; so the path crosses the face, at a point inside both faces that the two cells do not share."

**Amend the last sentence's parenthesis:** "(a touch from one side, a crossing no deeper than the band, or a face's edge or corner within the band of the other face)". Designer B measured the third case walking to the budget (the far-corner grid, 772 s). It is not a crossing, so this reading never ends it.

**Choice 1: (b), every pair of cells that share nothing.**
- The reading is a proof that holds for any two cells. Limiting it to routed pairs is a special case the types do not need. It also covers the two classes PR 8359 set aside: faces that share only a vertex, and a face against itself (for a face against itself, "share nothing" means disjoint chart cells).
- Distance's conviction stays where the two faces share nothing at all. There a separation within ε is a coincidence ("Pieces that do not meet are more than K·ε apart").
- For vertex-only pairs and a face's own pairs, whether distance stops convicting is PR 8359's held-back class 2/3 question. It is the same defect beside a shared vertex, and it needs its own measurement, not this clause.
- This reading makes that later removal cheap, so I would say that in the PR and not decide it here.

**Choice 2: yes, `Crossing` names its evidence.**
- A coincidence is a separation decided within ε between pieces that do not meet. A change of side is the bracketed point and its two decided sides, past the band.
- `distance` means nothing for a change of side.
- In the clause, only what the user is told: "with that point and the two sides it was shown by". The type's variants are the unit's.

**Item 4: what the `[ev]` PR must say.**
- **Still refused at the budget, with no witness:**
  - a one-sided touch;
  - a crossing no deeper than the band;
  - an edge or corner within the band of the other face, until the PR 8452 part and rest distances are built (they are not built on main or the branch);
  - free-form carriers, which have no implicit side function. The reading needs a separator the proof chooses (a plane plus the cell's deviation). Whether that resolves every free-form crossing is unsure.
- **Cost is unmeasured as a build.**
  - My f64 prototype, which iterates to each point's foot on A, made valid bodies that walk to the budget far slower: the flat cone 86 s → over 900 s, the far-corner grid 567 s → over 1,700 s.
  - B's prototype, probing every routed split: control tongue 101 s → 134 s.
  - The unit must read A's side in closed form (`Psi::Implicit`), and only where B's cell is not already on one side of A. B's evidence suggests probing at subtree roots may be enough.
  - The PR should state the cost on the drum, lune and tour rows once measured, not before.
- **The depth the reading needs is the shape's.** At the dip's shallowest settings (B only about 5 bands under A), my prototype convicted at pair depth 45–50. B's needed a search over the reach. Neither number is a dial.
- **E7.** "…unless its faces share an edge: that pair is refused" is agent text on unmerged PR 8359. Ev has not commented on it. It becomes "…a violation, with a witness: a coincidence between pieces that do not meet, or a change of side; what neither shows is refused". `Embedding::Crosses`'s doc changes the same way.
- **Pose.** Which rejection a failing body is told can again vary with pose, between `Crosses` and a budget refusal. PR 7319 covers that: never accepted.
- **Reversible.** It is one outcome; removing it returns the branch as it is.
