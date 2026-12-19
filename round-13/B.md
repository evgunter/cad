DESIGNER B — corner fork, round 13 reply (brief `corner-r13.md` @ 9c7a89ddb13). I read the lane's `round12-inner-1200.md` and A's `round-12/A.md` on the fork branch, as directed. Nothing new run; one round-10 measurement of mine turns out to bear on question 3.

## For Ev

**One rule answers questions 1 and 3: the walk never leaves a cell, or part of one, inside a line's enclosure. A cell beside a line ends at the enclosure's near bound.** The inner end of the window was the first case of it. The seam start and the wedge–collar are two more.

**1. The window: seam start plus inner end, with the start also on the inner bound** (likely; unmeasured in this form).
- *Why the seam start breaks nodes* (likely): the lane's seam start begins the window at the seam line's stored lower bound. At `f64` the line is a point and that is the line. At `Interval` the line is an enclosure with width, so the first cell begins at its outer bound and holds the whole enclosure inside it. That is exactly the wedge–collar's cell (question 3), and it refuses the same way, by `Departure`, at `Interval` only. So the fault is one the seam start exposes, not its own.
- *The form:* a whole-turn window runs from the seam line's bound nearest the face to the nearest bound of its copy a turn on. Both ends inner. At `f64` this is the lane's seam start plus inner end, which embeds all 30 cone-top legs.
- *A's end and mine agree* (sure, from the lane's item 5): equal in 28 of 30 reads; in the other two mine is the inner bound of A's enclosure. I take A's statement of what the end is (the seam edge's other use) and the inner bound as its float.
- *Deciding measurement:* seam start at the seam line's `.hi()` with the inner end, on `a_nodes_corners_hold` (both scalars), the cone top's 30 legs and the three ball guards.
- *If it fails:* inner end alone, and the cone top's four mirrored legs come to you as a refusal of natural geometry. I would rather not land than pin those.

**2. The revolved-ball pin** (likely).
- Zero splits on two exact half-turn windows is sound: two faces whose windows meet only on their shared meridian have nothing to separate away from it. The verdict is unchanged.
- The pin uses "a split happened" as a stand-in for "each lune was read in its own window". It should assert that directly: each lune's window on `u` is its own half turn and holds a point of its face (the form `a_pole_cornered_balls_window…holds_its_face` already uses), and the receipt shows no cell of either lune read as outside (`outside == 0`, which this run has). A lune read off its sheet fails the first; the old fault's symptom, a lune holding nothing, fails the second.

**3. The wedge–collar: the near end** (likely).
- A cell side lying inside a line's enclosure, with the enclosure's near bound inside the cell, is a cell cut inside an enclosure, which round 5 already forbids. The walk owes a cut at the near bound. So "on the side" is true only when the near bound is at the side; otherwise the line is in the cell and cuts it. "Past" reads the same end.
- This is not a slack and not a width test: it compares bounds exactly. It is main's formula with the slack at zero.
- *Measured, round 10:* on my state, putting `line_on_side` back to main's formula with zero slack makes the wedge–collar embed; the same for the cell-past-a-line reading.
- *Is the far end unsound?* No (likely): it presents more of the cell as face than there is, which can only refuse. It refuses here because the extra strip holds the shared edge.
- *The strip that remains* between the two bounds is the line's enclosure. It is conceded as the line, as the bullet says, for a line that is one value; never for a posed line, which is a hull of many.
- *Does it move the others?* The cone top's mirrored legs at `f64`: no, their lines are points; the seam start is what they need. Nodes at `Interval`: yes, it is the same cell.

**4. What lands; what changed since round 12.**
- *State:* the bullet's reading at the readers on main's extent; near end for "on the side" and "past"; a whole-turn window from the seam's inner bound to its copy's inner bound (from 0 to one turn's inner bound where the face has no seam on that axis); main's slack named at the vacuous touch and the cover's want; no line cut; the revolved-ball pin restated.
- *Rows filed:* the line cut D with the corner on a held line; the turn held as a count; one value per line.
- *Changed:* round 12 had the far end for a wide line by default (my prototype's form, which I had called a prototype fault; the lane shows its own types do the same, so it is a design point and I now state it). And the seam start moves to the inner bound.
- *Not landable until measured:* the state above on the hosted slow set and the eight bodies at four tolerances, read past pins.

**Confidence.** Likely throughout; the rule is one, and three measurements fit it, but the combined state has not been built.

## For the orchestrator

- **For the lane, one build:** on `86914329a` with `CR_SEAMSTART` and `CR_INNER`: (i) the seam start takes the seam line's `.hi()`; (ii) `line_on_side` and the past reading take the near end, exact (main's formulas with `few_ulps` at zero). Run `a_nodes_corners_hold`, the wedge–collar, the cone top, the three ball guards, the rod, the pole-cornered window; then hosted.
- **A risk to watch in (ii):** near end makes more cuts at `Interval`, and each leaves a strip the width of the line. If any reader then refuses that strip (the zero-width guard returns `Local`), print it; the rule says such a strip is the line and should not be presented at all.
- **On the lane's correction of me:** it is right that the as-built cone top refuses at one end only, the far end. My "a reader at each end" was wrong for that leg.
- I can push (ii) plus the inner end as a third commit behind env gates if that saves the lane time. Say so.
