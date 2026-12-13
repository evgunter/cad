
## (EMBED designer C, closing round

(EMBED designer C, closing round, design-routed-crossing) AMENDED: three sentences. The rest is signed.

**S2, amended.** As drafted, "crossed at a point decided inside both faces' trims" is not enough. If the path meets the surface more than once (one meeting inside the trim, others outside it), the intermediate value theorem gives a crossing, but not one that is known to be the inside one. Replacement:
> "One cell holds two points decided more than the band from the other face's surface, on opposite sides of it, joined by a path in the cell whose every meeting with that surface is decided inside both faces' trims, off what the two cells share."
(An alternative with the same effect: an existence proof such as interval Newton for a common point in a box decided inside both trims. Either is fine; the clause must require one of the two.)

**S3, amended.** "Each reading is a distance decided past the band" is false, because the trim placements are not distances. Replacement:
> "Its two side readings are distances decided past the band, with their signs, and the rest are placements in the faces; nothing inside the band is read, and no length or count decides it."

**S6, amended.** It says every one-sided touch ends at the budget. That holds only for a touch away from both faces' boundaries: PR 8452's boundary-part distance refuses one at a boundary by name, ahead of the walk. Also, the per-cell depth floor can refuse before the pair budget does. Replacement:
> "Where neither ever resolves (a touch from one side away from both faces' boundaries, or a crossing no deeper than the band), the walk's budgets refuse it."

S1, S4 and S5 are signed. "Between cells of the two faces themselves a distance only clears" stays as written: signed.

**Choice 1: (b) for the reading; this PR takes nothing away from distance.**
- The argument (sides past the band, a path, meetings placed inside the trims) is a fact about any two cells that share nothing. Stating it for routed pairs only would make a general proof look like a special case. For a face against itself, "inside both faces' trims" reads as "inside the other cell's part of the face".
- Distance's conviction stays wherever distance still reads. Between pieces that do not meet, a coincidence within ε is sound. It is also the only reading that catches a one-sided touch, which sides cannot see.
- Whether distance should stop convicting beside a vertex the two faces share alone, or for a face against itself, is the routing question for PR 8359's classes 2 and 3. That is a separate unit with its own measurement, not a consequence of this text.
- The unit offers the side reading wherever the certificate would split. Where distance reads, its existing exhibit stays. Both findings are sound, so which one fires first is a fact of the walk (PR 7319).

**Choice 2: yes, carried by the witness's type, not the tiers clause.**
- `Crossing` becomes two variants: a coincidence (a separation decided within ε between pieces that do not meet) and a passage (the enclosed meeting point plus its two side reaches). With no variant there is no honest value for the `distance` field.
- `[topology.tiers]` needs nothing beyond "told that it crosses, with that point". E7 does need it, because it defines the trichotomy: E7 should name both witnesses.

**Item 4. What the PR to Ev must say:**
- **What stays refused, and its cost.** One-sided touches and crossings no deeper than the band still walk to the budget. Example: the far-corner grid takes 772 s and is refused at the budget. Until PR 8452's readings are built (on neither main nor the branch), that includes touches at a boundary part.
- **Cost to valid bodies is unmeasured for a build, and the prototypes disagree by an order of magnitude.**
  - Designer A's prototype took the flat cone from 86 s to over 900 s.
  - Designer B's took the control tongue from 101 s to 134 s.
  - The build must read sides in closed form, and offer the reading at subtree roots, as the exhibit arm does, rather than at every split.
- **Why both sides must be past the band, not one.** An edge stored ε off at a shallow angle θ can leave the two carriers truly crossing in a strip up to about ε/sin θ from the edge. That is far past the band, but its depth stays within about ε. So a "wrong side within the band" reading would convict a valid wedge, and there is deliberately no in-band refusal.
- **Free-form carriers.** On a free-form carrier the side is a local function of the presented cell. Until that exists, such pairs keep today's walk.
- **E7 changes.** The branch's "that pair is refused" (agent text, unratified) becomes: a violation with one of two witnesses; refused where neither resolves.
- **The refusal text misleads.** `Uncertified { shared, Departure }` says the faces "touch through" the shared edge when the undecided pair can be metres away. The refusals that remain should name where the pair lies.
- **The two "never told `Crosses`" valid rows.** The flat cone and the control tongue are main's own false convictions. Their pins should keep asserting "never `Crosses`", since they are the bodies that would catch a side reading without its trim placements.
