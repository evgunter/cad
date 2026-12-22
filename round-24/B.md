Corner readings, round 24 — report from B

Recommendation: round 23's rule stands, the "past" reading stays as landed (every value at or past the far side), and the walk gets the cutter. The one thing missing is a reading for the cell the cutter leaves: **a cell that lies inside a line's enclosure has that line as its side.** That is the claim whose absence stops the bar (`(false, false) => None` at injective.rs 6033–6038), and it is true of every value the enclosure holds.

## For Ev

Nothing to decide yet. Under this answer no body that main embeds should refuse, so nothing meets your PR 8299 condition. If the lane's run of it refuses a natural body, that body comes to you by name.

## For the orchestrator

**What I read and ran.** Ran nothing this round. Read `oneround/corner-readings-land` at its head `4632941d93` (one work-file commit above `7955f168e6`): `line_on_side` (injective.rs 6056), the past reading (6396–6404), `open` (6024–6040), `move_side`, `vacuous`, `corner_cut` and its doc (3840–3929), `cut_at` (clearance.rs 7285). Did not read the probe branch. Every claim below is from reading, none from a run.

**Premise check.** The page says far-end's claim is "false on every body and harmless on some". I accept the first half from your 50-digit table. The second half I do not accept as shown: "the verdict came out embedded" is not "harmless". A dropped sliver is face nobody examined.

**Q1. The rule stands (sure).**
- "Past" makes the cell vacuous. A false "past" removes real face from the walk, and the verdict then covers less than the body.
- I cannot give a statement about the body that makes the false claim safe on the seam and not on the wedge. My guess (unsure, untraced): on the seam some other cell reads the same points (the strip read twice), and on the wedge the reflex corner makes the dropped cell the only one holding that part. That is a fact about which cells exist, not about the body, so it is no licence.
- So no false "past" anywhere, the good bodies included.

**Q2. What the walk owes.**

*The cut (likely).* Where a line is a clip in a cell and a bound of its enclosure lies strictly inside the cell, cut there, the bound on the face's side first. This is `corner_cut`'s own rule taken off the reflex corner: its doc already says the other half holds the enclosure as a clip. After at most two cuts there are three kinds of cell:
- the face's side of the near bound: the line is its side by equality, as landed;
- beyond the far bound: past, by the landed reading, and true;
- between the bounds: the enclosure cell.
A halving that lands inside the enclosure (the bar at `Interval`) leaves a cell with one bound inside it; the same cut applies and leaves a narrower enclosure cell.

*The enclosure cell (likely).* Nobody knows where in it the line is. So:
- **May claim:** the line is this cell's side, the side off the face. Stated as what is true of every value: the edge runs along that side no farther from it than the enclosure's own width. The equality case makes the same claim; there the edge is outside the cell, here it is inside.
- **May claim:** the face's part in the cell lies in the cell's rectangle. A superset, as `move_side` to the outward bound already is.
- **May not claim:** that the face fills the cell, or any of it, across the line. Possible span is the whole cell, certain span is nothing. Round 23's split holds: cover reads the possible span, reach reads the certain one.
- **May not claim:** past. That is far-end again, on a smaller cell.
- **The corner named:** the edge's vertex, where the cell holds it, read as a corner on the cell's side like any other. A cell inside two crossing lines' enclosures has both as sides and the vertex as its corner.
- **Who acts:** the same readers that act on a cell with the line on its side. No new arm.

*In code,* `line_on_side` for a line that is not a hull becomes `near == at || (lo >= line.lo() && hi <= line.hi())`. Nothing else in the landed readers moves, so every row the landing passes keeps its reading: the new clause is true only in cells the landing never builds.

*Why not the plain "holds" reader everywhere.* It would also name the corner, and finding 1 says the side reader is not what broke the wedge. But it says "side" for a cell that reaches far outside the enclosure with its side strictly inside it, where the neighbour may hold face too. That may be sound; I have not shown it, and the clause above does not need it.

**Q3. A corollary in the text, not a change to the principle (likely).** Round 23's sentence stays. Without one more, "only what is true of every value" reads as "nothing can be said in such a cell", which is how the walk came to run to the floor. Proposed, principle first:

> A cell that lies inside one value's enclosure cannot be told from that value. A line read there is the cell's side; the face is possibly anywhere in the cell and certainly nowhere in it. Today the walk cuts at an enclosure's bounds, so a cell holds an enclosure whole or not at all.

The last sentence is the current means.

**Q4. What would falsify it.**
1. *Smallest body:* the bar on the reflex corner's meridian plane at f64, where the line is 3π in one ulp. In the cell that is exactly `[line.lo, line.hi]` at the vertex, print `on_cell_side`, `open`, the rectangle, and every reader that then returns a certifying answer with the span it used. I am wrong if any verdict there rests on the face *filling* the cell: a `covered` satisfied by it, or a reach (`meets_core`) across the line. I read `open` and the rectangle as superset readings but did not follow every consumer (unsure).
2. *The guard that must stay red:* two parallel edges closer than one enclosure, for example a slot narrower than the line's width beside u = 3π at `Interval`. The enclosure cell then holds two lines on opposite sides. It must refuse (`no_width`, or two lines on one side) and never embed. If it embeds, the clause is unsound.
3. *The walk:* if the bar or the seam at `Interval` still reaches the floor with the cut and the clause both in, print the last cell's bounds against the line's. Then the cut is not landing on the bounds, or a second line's enclosure overlaps the first, and my "at most two cuts" is wrong.
4. The far-end mutant of "past" must keep the wedge through the collar red, by assertion.

**Corrections to my own record.**
- Round 23 gave the equality reader for the side and for "past" as one rule, and did not say what a cell inside the enclosure reads. That gap is this round's six refusals.
- Round 23's fallback "a third named slack if it still refuses" is withdrawn: your table shows main's slack is the same false "past" with a wider reach.

Confidence: rule stands — sure. The cut and the clause clear the six rows — likely, unrun. No consumer of `on_cell_side` needs the face to fill the cell — unsure; print 1 settles it.

— B
