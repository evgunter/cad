## Designer B, round 3: does the lane's feasibility measurement reopen the head-and-rest answer?

### Answer (likely)
**The measurement changes neither the recommendation nor its principle. It only bears on today's means, and the means it needs is already ratified but not built.** It is placement deciding at the trim's certified error instead of at the band, which is PR 8521's item 1. The `[ev]` text needs no change. The PR body should say the head depends on that mend, and that the lane's refusals of valid control bodies come from its absence.

### Why the head's bound overshoots, and why it is not a new problem
- The region door, `cell_region_lifted`, uses the band as placement's own margin, in both of its steps.
  - A cell's ball counts as clear of the trim only past one band: `Ball::clear_as` compares `distance − reach` against the band (`crates/topo/src/cell_region.rs`).
  - The cell's centre is placed through `contfp(…, band)`, whose boundary pre-pass turns any margin inside the band into `Undecided`.
  - So no cell within about a band of the trim is ever decided Inside. That is exactly what the lane measured.
- This is the defect PR 8521 diagnosed: "the band is spent twice". Ev approved the mend there: "placement decides at the trim's certified error in both steps", described on the crate page, with the clause text unchanged. `[tolerance.measure]` gained the sentence that binds it: "A reading that only builds such a bound keeps or drops what it reads on certified error, and asks no band of its own."
- The head's upper bound is such a reading. So the head is not a new reader that needs a new door. It is the third victim of a margin already ruled wrong. The other two are the part reading's fringe window (`two-faces-that-do-not-meet-a-slot-of-one-to-two-bands-apart-are-refused-by-budget`, P2) and the walk's own distance arm.
- **That mend is not built.** `work/embed/log.md` (2026-12-06, "a band across a rod's seam") says the near-run lane decided to build the edge-against-edge half "with placement's margin left as it is". I found no unit in `work/` that carries the placement half; the P2 slot row is the nearest, and it is framed as a finding, not as the mend. **Filing that unit is the action**, and the rest-of-an-edge unit waits on it. Confidence: likely. My search was by grep, and the unit may exist under other words.

### The means I would require, and why it is enough (likely)
- **Both placement steps decide at the trim's certified error**, which is at most ε on a valid body, never at the band. That means the ball's clearance of the trim and the centre's placement, for every reader of `cell_region`.
- **How close a decided point must be.** An upper bound taken from a decided point q, laterally offset δ from the true nearest point (foot), overshoots by about δ²/(2d). At the cut, d ≈ band + ε/2, and the head allows an overshoot of about ε/2. So δ ≲ √(band·ε) ≈ 3e-9 m at the default ε. That is three ε, not one; the lane's "within about ε of the true foot" is stricter than needed.
- **A decided point within δ always exists once placement uses the certified error.** Let t be the foot's distance from the trim.
  - If t < δ, a trim point (a boundary edge or vertex, already decided on the face) is within δ of the foot.
  - If t > δ, a cell of radius below t − ε around the foot clears the trim by its certified error. It is decided Inside, and its centre station serves.
- **Cost of finding that point.** The reading refines toward one foot, not along the trim. So it is about log(face size ÷ δ) halvings, and the "length ÷ gap" cost of tiling a slanted trim (prototype M5e) does not arise. No corner sector and no cell flush with an iso-line is needed.
- **General for curved faces and curved trims:** likely. Ball-against-arc clearance already exists (`arc_distance_floor`, `clear_of_arc_as`), and only its margin changes. Curvature adds an O(κ·δ²) term to the overshoot, far below ε. Unsure: chart singularities (poles and apexes), where a cell's ball is clear of the singular set by a separate test. I have not checked what margin that test uses.
- **The lane's failures, read this way** (predicted, not run):
  - In the neck at 100 bands, the walls' edges against the cylinder have their foot in the cylinder's interior near the wall's vertex, within about a band of the trim. Today it is undecided, so the bound falls back to the vertex. With the mend, it is decided.
  - The slotted pyramid's lateral edges against the base are the same case. The foot sits inside the base near a corner, within about a band of both base edges.
  - The control tongue and the rounded prism already clear, because their feet are boundary points or lie far from the trim. That is consistent with this account.

### Does this reopen the sign reading of my round 1? No
- The sign is less sensitive to placement's margin: its within-the-band stretch can hand over at band/2, which leaves the bound a margin of half a band. But it still reads placement: the cells of the face it encloses are those not decided outside. It still needs the mend for its rest. It also adds the enclosure of where the face may be nearest, which the agreed final state avoids.
- The measurement shows a ratified mend missing, not a flaw in reading by values. The two arguments that moved me in round 2 stand untouched: the ε gap is the model's own precision, and the sign buys only differences finer than ε.
- Holding the round-2 answer is also the easier one to reverse: the sign could be added later without removing anything.

### Does the cost in (2) bear on the choice?
- Runtime cost is a property of the final state, so it could decide between options. But **this measurement is taken without the mend**, so it does not measure the final state of either option.
  - In the pyramid's 8.6 s, and in its rests left undecided at the budget, the lower bound beside a trim sticks at the gap minus one band (the P2 row's window). Rests starting at band + ε/2 near a trim can then never clear and run to `RUN_CUTS`.
  - That is the same defect, seen from the side of the bound from below.
- **The cost inherent to the gap** is that every rest starts within ε of the band. Its lower bound must resolve to about ε/2, but only on the rest's first pieces. The pieces refine geometrically away from the cut, so I expect about a log of halvings and not length ÷ ε. Unsure; not run.
- **Measure again after the mend.** The cube, the neck at 100 bands, the slotted pyramid, the control tongue, the rounded prism and the three EMBEDCORNER witnesses, each timed against the walk. Only if the rests stay hundreds of times the walk with the mend in place does cost become an argument between final states. Its alternative would then be the sign: rests that start well past the band, in exchange for the enclosure of possible nearest points and its own unmeasured cost.
- **The stall stop is still owed, for a different reason.** It turns a rest standing exactly at the band (codimension one) into a refusal at the band, not one at the budget. As the lane says, it rescues no valid body.

### For the orchestrator
- Nothing was run. This is a reading of `cell_region.rs`, `part_distance.rs`, `work/embed/log.md` (the entries on PR 8521 and the near-run lane's ruling on the rod's seam), and the P2 slot row.
- **Proposed action:**
  - file, or find, the unit "placement decides at the trim's certified error, in both steps" (PR 8521 item 1, ratified), P1;
  - stack `embed/rest-of-an-edge` on it;
  - re-run the lane's feasibility table there.
- **Ev:** nothing new to ask. If the `[ev]` PR is still open, add to its body that the head's bound relies on the ratified placement mend, and that the measured refusals of valid controls are that mend's absence.
