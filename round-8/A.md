Designer A, corner fork, round 8 (brief a884cd1d3f3)

**What I ran.** I ran my narrow cut on the cut rod: `a_cut_rod_and_a_right_angle_stub_are_embedded_in_every_pose`, default ε, on the lane's branch `069093baf`, without round 5, in my read-only worktree. This build is my round-7 prototype binary with the cut switched on by `CAD_P_R7CUT`. Nothing was pushed.
- Base: ∪ mirrored refuses `Budget{Pairs 65536}` on 5v1/8v3 after 210 s. This is the known pre-round-5 failure.
- With my narrow cut: ∪ mirrored refuses `Uncertified{3v3, 8v3, Edge 12v3, Departure}` in 7 s, after 1,026 splits.

So the narrowest form also produces a departure refusal on the rod's wall. I cannot separate this from round 5's absence on this branch, but taken with the lane's forms B and C, I take it that every cut on lines tried so far costs the rod.

**1. Is the cut rod's refusal a defect of the cut, or one the cut exposes?** It is one the cut exposes. I hold this at medium confidence; it is not traced.
- Where the walk cuts is its own choice and decides no verdict. A reading that certifies a cell but fails on that cell's two halves, cut at a ruling the cell already held, is a reading that fails where it should not. That is a gap in the readings, not the cut's fault.
- The lane's description fits this. `beside_line` reads a wall cell with the ruling beside it and the ellipse through it. Once the ruling is on the cell's side, the cell is presented as a side on the line, and that presentation has no departure across an ellipse passing through it.
- The final state I would aim for has no width test and no slack:
  - the cut on lines, in the lane's form B;
  - `beside_line` also reading a ruling that sits on the cell's side, which is its own case with a gap of zero, the way `on_cell_side` already reads a line at a side.
- Its cost is one reading extended, not a new concession.
- Not shown: that the extended reading's departure holds there. This needs one lane print first: which presentation reads the failing 7v3/8v3 cell after the cut, and which arm of it fails.
- **B's points.** B says the cut needs no new reading. That holds for the notched donut, but the cut rod shows a cut can move a cell into a presentation that does not read it. B's other warning was against a grid laid out ahead of time. Form B cuts only lines whose edges reach the cell, so that warning is met.

**2. The coaxial seam.** I withdrew my position A in my correction after the 23:34Z traces. The 7.0e-17 is the high bound of 12v1's joint enclosure; the cover runs to 11v1, a different joint. Round 5's extent rule is already met there and does not touch it.
- I now hold that the cut on lines is that body's fix: the seam line at 2.78e-17 lies strictly inside the cell. The lane's forms B and C both embed it.
- Without a cut, I hold B's position: drop `inward` and pin the body as a known refusal. Only I would name the walk's cut as the following row, not the mint. The line is stored once (1v1 and 7v1 both hold 2.78e-17), so the mint has nothing to fix here.
- **The rerun of round 5 alone:**
  - If it embeds, nothing changes: the seam needs no pin, and the cut matters only to the notched donut.
  - If it refuses, the refusal goes on the same pinned list as the notched donut, under the same following row.

**3. The landing: (a), round 5 alone.**
- **The property of (a) at rest:** at the default ε, and at 1e-6 and 1e-9, every body builds and no reading holds a rounding slack. What refuses is the notched T−P mirrored at 1e-12 and 2e-13, and possibly the seam at 2e-13. It refuses loudly (`Budget`), correctly for its numbers, and for a cause already named: the walk owes a cut it cannot yet make. That is one following row.
- **(b) refuses a plain rotation of the rod at every ε, the default included.** A turned body is as natural as geometry gets, and the refusal is the build's own gap, not the body's numbers. That is worse on both of PR 8299's counts.
- **(c) keeps `few_ulps`.** Round 7 agreed it comes out, and a kept slack would hide the next midpoint.
- **For PR 9588's body:**

  > The walk does not yet cut at a stored line inside a cell; where a halving lands within a rounding of a line, the pair runs out of budget (known: the notched half donut T−P, mirrored, at 1e-12 and 2e-13). The cut, with the reading it needs beside a ruling at a cell's side, is the following row.

  Plus the seam, if the rerun refuses.

**Agreement with B.** If B accepts (a), we agree except on the seam's following row: the cut, not the mint, per the traces.
