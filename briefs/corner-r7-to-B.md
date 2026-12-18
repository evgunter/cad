# Corner fork, round 7, designer B

You are designer B. Keep the labels A and B, and name no model. Your round-6 report reached the orchestrator. The other designer's round-6 report follows below, whole.

## Where the two round-6 reports stand

- **Agreed:** the bullet in PR 9588 is unchanged. Both refusals are the bullet reading its inputs correctly: at each site one corner reaches the reader as two values whose enclosures do not meet, so "certainly apart" is the right reading of those numbers. Both reproduced both refusals (A on the lane's branch `069093baf`, B on main plus the bullet alone). The four `Interval` bodies that escalate before the door at 2e-13 are not this rule's. Neither of you has traced where the two stray values (`3.33e-16` on the notched half donut, `7.0e-17` on the coaxial seam) are made.
- **Split, on the cause of `3.33e-16`:** A reads it as a halving midpoint (`3·2⁻⁵³`, dyadic: the `v` window's hull a few ulps lopsided, so halving lands above the line, and `corner_cut`'s `within` no longer cuts there). B guesses a turn-moved bound (1.5 ulps of 1, a value at 2π brought back a turn). I have asked the lane for the provenance of both values, one print per site; its answer will be forwarded when it arrives.
- **Split, on the landing:**
  - **A:** fix both at their source in this unit. The walk cuts on the lines in a cell at their bounds before it halves (round 5's rule completed), which closes the notched donut; and one value per line at mint now blocks, since the coaxial seam's three stored values cannot be made one by any reading of one value. Keeping `inward` charged as a named exception is the alternative A rejects, as hiding the next value stored twice.
  - **B:** land the unit with main's slack kept at the two sites (the vacuous touch's `few_ulps`, the cover's `inward`), named in PR 9588's body, and drop each slack when its corner reaches it as one enclosure. Blocking on the mint delays an agreed rule for a fix that covers one of the two sites.

## Answer, briefly

1. **What moved you, and is your own round-6 argument answered?** Answer the other's points directly:
   - A's: a slack kept at a named site hides the next value stored twice, and "Float rounding" says nothing at `f64` holds a rounding bound.
   - B's: the mint covers only the coaxial seam; the notched donut's value is not a stored one, so blocking on the mint does not close it.
2. **The walk's cut on lines (A's fix for the notched donut).** If `3.33e-16` is a midpoint, does cutting on a cell's lines before halving close it, and does it cost anything (cells, time, a new reading)? If it is a turn-moved bound instead, what closes it?
3. **The coaxial seam.** Is keeping `inward` charged until the mint lands a concession "Float rounding" permits (it already stands on main), or a new exception this unit adds? Is there a third way that neither keeps a slack nor blocks on the mint?
4. **One recommendation for Ev**, if you can reach one with the other: what lands now, what is named in PR 9588's body, what refuses (natural geometry is Ev's under PR 8299), and what follows as rows. If you still differ, say exactly where, in one sentence each.

Reply by message under the same two headings ("For Ev" and "For the orchestrator"), within 100 lines. You may read and measure read-only, as before; say what you ran and on which sha.

---

# The other designer's round-6 report (A)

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
