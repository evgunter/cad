# Corner fork, round 6, designer A

## For Ev

**The bullet stands. Neither refusal is the bullet reading the wrong enclosure. Both sit near a chart coordinate of `0`, where something gives a side or an end that is a rounding of a magnitude-1 quantity off a line stored as exactly `0`.** In one body that something is the walk's grid; in the other it is a second stored value of the same line. Confidence: likely. I traced both at the site, not through to the source.

### 1. What each site reads (measured on the lane's branch, `069093baf`)

- **Notched T−P, mirrored, ε 1e-12: the vacuous touch.**
  - **What is compared:** a stored line `v = 0`, whose enclosure at `f64` is the point `[0, 0]`, against a cell side at `v = 3.3306690738754696e-16 = 3·2⁻⁵³`.
  - **What `few_ulps` did:** it scales to `max(1, |x|)`, so near `0` it grants `1.8e-15` absolute, and main read the line as touching the cell.
  - **What the bullet reads:** the point does not hold the side, so the line is certainly before it. That reading is correct.
  - **Where the side comes from:** it is not a stored value. It is the shape of a halving midpoint. My reading, not traced: the window on `v` is the outward hull of enclosures around `±π/2`, a few ulps lopsided, so halving it lands `3·2⁻⁵³` above the line rather than on it.
  - **Why it never closes:**
    - corner_cut's `within` now reads the corner's other line as outside the cell. That is the lane's `cut_within` −15,601.
    - So the walk never cuts on `v = 0`.
    - The cell above stays apart from the line by a boundary-free strip `3.3e-16` wide, and `vacuous` rightly says "a line apart from the cell says nothing".
    - Every depth inherits the same side, and the pair runs out of budget.
- **Coaxial seam B−A, mirrored, 0.7 and 0.9, ε 2e-13: the cover.**
  - **What is compared:** the cell's side is at `6.997664042571641e-17`. The covering edges' spans end at the joint enclosure `[0, 2.78e-17]` and at the point `2.78e-17`.
  - **What the bullet reads:** no reading of those edges reaches the side, so the side is uncovered. That reading is correct.
  - **What `inward` did:** it took the side in by `1.8e-15`, and main read it as covered.
  - **Where the side comes from:** it is not a halving midpoint, so it is likely a line held at about `7e-17`. Here `0`, `2.78e-17` and `7e-17` are three readings of what is likely one geometric line: the coaxial seam, re-minted after the mirror and the boolean. Not traced to the door that stores `7e-17`.

### 2. Does the round-5 reading cover them?

**No.** Neither site reads an extent's end, and "cut only on bounds" is about which bounds the walk may cut at, not about cutting on a line at all. Two applications of the same rule would:

- **The notched donut: the walk cuts on the lines in a cell before it halves.**
  - This is round 5's "cut on an enclosure's bounds, never inside one", completed. Where a line lies in a cell, the cell is cut at that line's bound, and halving is used only where no line lies in it. Today `corner_cut` does this only at reflex corners and `shared_line` only for shared lines.
  - With it, no cell side at `f64` lands within a rounding of a line by the grid's accident. The touch then reads `[0, 0]` against a side at `0` as at the side, and `vacuous` fires.
  - It is the same rule as round 5's, and is how the build applies the bullet. No new concession.
  - **The alternative I reject:** letting `vacuous` read a line across a gap that holds no near boundary. It is exact in principle, but whether a gap holds a boundary depends on the ball margins, so it is a new reading. It also leaves the grid's accident in place for every other reader.
- **The coaxial seam: one value per line at rest.** If the seam has three stored values, no reading of one value can make them one, and a reading wide enough to join them is a slack again. The fix is the mint's: a line is stored once, and a boolean that merges coincident lines keeps one value.

### 3. The mint

**It now blocks, or at least blocks the coaxial seam.**
- At `f64` a stored value is exact by `[simple.conditioned]`. Its enclosure is a point, so two stored values of one line are, to the chart, two lines, and only the mint can make them one.
- Three mirrored bodies now refuse, and two of them are values stored a rounding apart: the cut rod's seam at `…586` and `…588`, and probably this seam at `0` and `7e-17`.
- A mirrored body is natural geometry, so by PR 8299's condition the unit cannot land while the mint is open. The alternative is to keep the cover's `inward` charged, as a named exception to "Float rounding", until the mint lands.
- I lean to blocking. An exception would hide the next value stored twice.

### 4. What refuses under this answer

- **With the walk's cut on lines and the mint fix, both built:** I expect nothing among the bodies reported. That is not measured, because neither is built.
- **With only the cut on lines:** the coaxial seam B−A mirrored at 2e-13. It is natural geometry, so it goes to Ev unless the mint lands.
- **At 2e-13, the four `Interval` bodies that escalate before the door** are not this rule's. The door never sees them.

### 5. PR 9588

- **The bullet:** unchanged.
- **The body gains two dependencies, in these words:**

  > *The rule leaves the walk's own choices exact: where a boundary line lies in a cell, the walk cuts at that line's bound before it halves, so no cell side lies within a rounding of a line by the grid's accident. And the rule reads one stored value as one value, so a line the body stores twice, a rounding apart (a mirrored seam), reads as two lines until its rows are stored once; that minting row lands with this unit.*

## For the orchestrator

- **What I ran:**
  - a worktree of `oneround/corner-readings-wip` @ `069093baf` at `/tmp/claude-0/s/088005245139/scratchpad/wt`, built into my own `target/` (release);
  - probes (env `CAD_P_R6`) in `vacuous`, logging where main's `few_ulps` read touching and the branch reads past, and in `covered`, logging where main's `inward` covered and the branch does not;
  - `the_notched_half_donut_is_embedded_at_f64` at `CAD_TOLERANCE_EPS=1e-12`: refuses `Budget`, faces 4v1/9v5, 149 s, which reproduces the lane;
  - `the_coaxial_seam_off_the_grid_is_cut_at_its_reflex_vertex` at `2e-13`: refuses `Uncertified{3v1, 5v5, 18v1, Departure}`, which also reproduces the lane.

  Nothing was pushed.
- **Probe facts:**
  - **Notched:** edge 4 is held at `V = [0, 0]`. Its far end's joint enclosure is `v ∈ [0, 2.2e-16]`. The cell rectangles have `v` from `3.33e-16` up, in every logged case.
  - **Coaxial:** `want` ends at `6.997664042571641e-17`. The spans end at `[0, 2.78e-17]` and at `2.78e-17`.
- **Not traced:** why the `v` window halves to `3·2⁻⁵³`, read from the window's ends; and which door stores the coaxial line at `7e-17`. Both are one probe each: print the window's `v` ends, and the stored `iso.at` of every line within `1e-15` of `0` in the coaxial seam's face.
- **For the lane:** ask, for each refusal, whether the cell side is a midpoint (dyadic, as in the notched donut) or a stored line. A midpoint is the walk's to fix; a stored line is the mint's.
