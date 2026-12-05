## For Ev

**Where I stand now.** The two of us recommend the same final state. On the two points still open I have moved:
- **No sentence is added to "Float rounding".** I am withdrawing the sentence about the tie that I proposed. (Likely.)
- **Order of work: part B's record lands first, or moves into this unit.** Only then does no step of the tree read a bound from one side. (Likely.)
- **My round-2 reading of `SideCode::On` was wrong.** It is a published label, not a coincidence the Boolean builds on. The recommendation does not rest on that reading. (Sure.)

**1. The tie sentence: drop it.**
- *The test.* Under the agreed state, is there a decision whose datum and lever are read at different points?
- *The answer is no.* Each ray's datum (its direction) and its lever (its reach) both come from its own departure, read at its own vertex. That is the same point for both, as the ratified sentence asks.
- *What does differ in position.* In one decision the two things compared can stand on different apices, up to the tie apart (a corner on another key of the point). The decision reads `arm × (unit-vector quantity)`. The apices' offset adds at most twice the tie in metres to that reading, whatever the arm.
- *The ratified text already covers that offset.* "A length that is the reading itself (a residual, an offset, a stand-off) is the margin." The tie's offset is a length in the reading, so it belongs to the margin. Charging it as slack (`Reading::tied`) is that rule applied. It is not a second way of using a lever, so no new sentence is needed.
- *What I conceded.* I proposed the sentence because I read the offset as a matter of where the lever is read. It is a term in the margin.

**2. The order of work against part B.**
- *Both units together.* The final state is the same in all three orders.
- *Part B's record first* (`BoolSector` holds a departure for each edge bound). Every step is sound, and the link's unit lands with no seam.
- *The link's unit first.* The Boolean's feed then hands the cone only `BoundSupport::Conic`'s extent from below.
  - A definite sign is still sound: it is supposed to be read from below.
  - A Zero would be read at the lower bound. That is a shorter lever than the region it is used over, so it takes more coincidences than the rule allows.
  - That is no worse than today, which reads `edge_extent_inf` too. But it is not the agreed state, so "no site reads one bound" would be false for the Boolean until part B lands.
  - Does the Boolean act on such a Zero? In `recl`, `On(k)` is taken only where the bound-side reading itself gave Zero (that is part B's own lever, not the cone's), and the cone's own Zeros only refuse. In `vtxfac`, the Zero becomes the label in point 3: a user-visible label, not geometry.
  - So the seam is tolerable if it is named on part B's row, but it is not sound in principle.
- *Reading `Departure::of` for a sector's half-edge.* This covers edge bounds only. A bisector has no half-edge; its arm is the sector's corner arm, which needs both reaches, which brings it back to part B's record.

**3. `cone_classes`' `SideCode::On` is a label (sure).**
- `insert.rs` never sees these codes. Its `SideCode::On` matches come from the pair records, not from `cone_classes`.
- Both callers of `cone_classes` (in `boolean/mod.rs`) push the rows into `EdgePieceClass`.
  - Its doc says these rows are "a measurement of their own … not a record of what it decided".
  - editor-core reads only `class != Out` from them, for a named edge's sense at a vertex.
- My round-2 claim that the least lever "breaks" here is wrong as I stated it. What remains is smaller: a Zero taken at too short a lever relabels an Out piece as On, and that flips what editor-core reads. That is user-visible, not unsound geometry.
- **The recommendation does not depend on this.** The lever per decision stands on two other things:
  - `Cone::reads_given` already decides each plane side at that bound's own lever.
  - The tree's rule in `rest::judge` takes a Zero where the fewest coincidences are taken. The least lever takes the most.

## For the orchestrator

- **Agreeing for reasons that do not contradict.** Yes.
  - We agree on directions with no positions, on the lever per decision, and on one reader implementation over two pictures.
  - My remaining grounds for the lever per decision are the other report's two (`reads_given` and the rule in `judge`) plus the label flip. None of them conflicts with the other report's list of consumers.
- **What I checked this round.**
  - `boolean/mod.rs`: both `cone_classes` callers, and the `EdgePieceClass` doc around lines 700–730.
  - `insert.rs`'s grep for `cone_classes` and `edge_classes`: no hits.
  - Not read: editor-core itself; I take its `class != Out` reading from the other report.
- **For the unit's brief.**
  - Name the ordering: part B's record first, or moved in.
  - If it is not, name the one-bound seam at `fans`/`line_fans` on part B's row, and narrow the acceptance line to "no site of the census link reads one bound".
- **Still open from round 1, for neither unit to decide alone.** The first-order sign between two curved edges' tangents is levered with no bend charged.
