MOVING-CORNER R5 C

**1. What moved me: I now take B's composition, with one refinement. A's points and mine on "not summed" do not survive the text (§3).**
- **Accepted from B:**
  - S3 cannot be re-presented without new proof obligations (§2).
  - Composing residuals is one rule for every arm.
  - Check 5 and D4 ¶2 already bound every term for planes with line edges.
- **Accepted from A:** the two conditions on the frame part. Check 5 must have read the same carrier, end parameter and plane, and the frame's slack goes into the bound.
- **Rejected from B: "each enclosure's upper end" as the recorded value.** At `Sym` over these leaves, every residual's enclosure is as wide as the motion, which is the defect itself. These residuals passed the gate over leaves 0.0234 wide, and only the symbolic tier can decide that (a normal-form zero or a registered identity). So the record must keep how each residual was decided:
  - an identity: contributes 0;
  - a value read: contributes its enclosure's upper end;
  - a pass at the band only: contributes the band.

  The sum is then decided at the read's level. If the record keeps only passes, S2 and S3 stay over the level, as B says.

**2. The sector: traced in `present_plane`'s `whole` arm (`injective.rs` about 8700–8790), and in `two_edges` and `quadrant` (about 8126–8200).**
- **How the frame is built.** Origin `o` = `e1`'s `segment` end. `x` = `to1` lies exactly on `e1`'s chart line. `y` = `to2` is the chord from `o` to `e2`'s far end. It is not `e2`'s own line, which misses `o` by `e2`'s end residual.
- **How the hold is computed.** It is computed afresh from whichever pair is chosen: every edge's lean over every stored vertex, and the reach over all stored vertices and edge ends ("which differ by the vertex residual").
- **Why `e1` is what it is.** It is simply the first valid pair `find` returns.
- **S2 (re-present from `E`) is symmetric in this arm.** It swaps which edge's end residual the `y` chord misses by. The code would already pick `E` if the iteration order did.
- **Not traced:** the other three `two_edges` callers (about 8216, 8272, 8610).
- **S3 (origin at the stored vertex) is not symmetric.** Both axes become chords, missing both edges' lines by their end residuals. The claimed region moves by a band-scale amount on both sides, and its hold needs a new argument.
- So B is right that re-presenting moves the sector. For S2 the move is today's concession swapped; for S3 it is new. Composition needs neither.

**3. "Not summed" (`[topology.tiers]`, "A side, and the order it is read at").** The text: "How far they could carry the piece across the separator is bounded as one distance and decided within ε. That crossing the proof concedes. It is held within ε on its own, beside the error of the shared edge or vertex itself; the two are not summed."
- **Provenance:**
  - Ev decided it on PR 8533 (decision 4).
  - The text entered on `[ev]` PR 8624 (Ev: "sounds good!"), which cites "Beside a contact the depth stands beside the shared edge's error. At a corner it stands beside the vertex's gap."
  - PR 9439 (Ev: "yes, good catch!") added that the vertex's own offset is "an order-zero term of that same kind", inside the conceded distance.
- **What it decides.** "Not summed" separates two things: the conceded crossing, and the shared part's own error (the edge's envelope, the vertex's gap). It says nothing about how the one conceded distance is bounded.
- **A triangle bound on that distance**, made from recorded residuals and decided within ε as one number, keeps it "bounded as one distance and decided within ε". It changes nothing the clause decides.
- **What would change it:** deciding each term at the band and calling their sum decided. That breaks "decided within ε", not "not summed".
- My round-4 claim that a sum changes the principle was wrong on the text.

**4. Recommendation.**
- **The read.** At every `Zero::Point` arm (line plane, listed edge or off-edge; vertex-alone plane):
  - the along-part is zero by construction (line planes);
  - the offset is bounded by the sum of tier 3's recorded residuals of the carriers the corner is spelled from: check 5 for the carrier on the face's plane, D4 ¶2 for each end at the vertex, check 3 for the vertex on the plane under the vertex-alone plane's premise, and the frame slack;
  - each term carries how it was decided (an identity is 0), and the sum is decided at the read's level.
- **What stays as today.** No re-presenting. Curved faces and the graph arm stay read by value.
- **Unit additions:**
  - the verdict records, per (edge, plane) and per (edge, end), the decided bound and its kind, readable from `Facts`;
  - the constructor allowlist for the along-part.
- **Confidence:**
  - the text reading: likely;
  - the means: likely;
  - that recorded identity-zeros exist for these leaves: likely (they passed at `Sym` at this width), unverified. The probe is to log each residual's decision kind at ask 11's gate.
- **Ev's to decide:** nothing in the means. It is a change of means, and "Today's means" is reworded with the code.
- **Separately, Ev's:** the principle says "within ε" while the means and the checks decide "at the band". Composition makes that level decide outcomes, so it should go to Ev on its own row or `[ev]` PR before or with this unit. It is pre-existing and not this fork's.

designer C
