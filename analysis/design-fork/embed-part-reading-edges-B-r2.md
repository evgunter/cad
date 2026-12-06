## For Ev

**Asked of you: two rulings and two wording fixes.**
1. **Near the other face's edge:** keep the promise as written, "more than the band clears it". The window between one and two bands is a defect in how the bound is built, not a limit to state. It is fixed in two places that make one design (below). (likely)
2. **An edge that meets what the two faces share is asked too,** past where it first clears the band. (likely)
3. **Wholeness** is shown by one point of the face more than the band from the other face. (sure)
4. **The flat-face formula sentence goes.** (sure)

**Terms.**
- *ε*: the model's precision, 1e-9 m. *Band*: ε to K·ε (K = 10, so 1e-8 m). A reading inside the band refuses as ambiguous.
- *Part*: an edge or vertex of one face's boundary that does not meet what the two faces share.
- *Trim*: a face's boundary edges. The surface the face lies on continues past them.
- *Placement*: the tree's test of whether a patch of surface is on its face, off it, or undecided.
- *Certified error*: how far a stored edge curve is proved to lie off its surface. It is at most ε on a valid body.
- *Neighbour edge*: an edge that is not shared but ends at a shared vertex.

### 1. A part near the other face's edge

**What the window is evidence of (sure, read from the code).**
- Placement calls a patch off the face only once the trim clears the patch *by the band*.
- So surface up to one band outside the face's edge is always kept. The distance to what is kept is then asked against the band a second time, and a part needs about two bands to clear.
- `[tolerance.measure]` already forbids this: "any bound a kernel decision stands on … is refined against that decision, never to a resolution chosen ahead of it".
- Placement's own question is whether a patch holds any of the trim. Its margin only needs to cover how far the stored edge may lie off the surface, its certified error, not the verdict's band.
- Every reader built on placement inherits the blind band. That includes the walk's own distance reading between faces that do not meet, so two coplanar faces across a 15 nm slot would be refused. (read, not run)

**Recommended final state: a part's distance to the other face is decided by two readings.**
- **To that face's boundary:** edge against edge, curve against curve. This is `[topology.census]`'s number for two edges that share nothing, and it needs no placement.
- **To that face's inside:** where the first reading is more than the band, the surface within the band of the part holds none of the trim.
  - So each connected piece of that surface lies wholly on the face or wholly off it, and one point of each piece says which.
  - A piece off the face: the part clears. A piece on it: the part refuses, naming the part, the face and the gap.
- **Placement's margin is the trim's certified error, not the band.** The point that classifies a piece may lie within half a band of the trim, so this is part of the same fix, and it closes the walk's window too.
- **The floor that remains is the model's own.** A gap within the trim's certified error of the band's edge cannot be read finer than the trim is defined. It refuses as ambiguous with its gap, never by budget.

**The flap** (1.5 bands wide, its far edge 1.5 bands past the plate's edge; main certifies it):
- The boundary reading gives 1.5 bands, to the plate's edge.
- The surface under the far edge is one piece, off the plate.
- Verdict: clears, as on main.

**Cost.** The measured blow-up (part length ÷ (gap − band), up to 5M pairs) comes from filling the gap between two curves with square cells of surface.
- Edge against edge does not have that shape: two straight edges have a closed form. Beside a curved trim it is unmeasured.
- Under a cover-only reading with the margin fixed, the window closes to the model's floor but that cost stays.

**Alternatives set aside.**
- *State the window as a limit:* it refuses a valid body main certifies, and keeps the cost.
- *Only add the two readings and leave placement's margin at the band:* the point that classifies a piece can lie inside the margin. A small window stays, and the walk's own window stays.

### 2. An edge that meets what the two faces share

**Rule.** Each edge of either face is more than the band from the other face, except on the stretch that runs out from where it meets what they share until it is first decided clear of the band.
- An edge that meets nothing shared has no such stretch: that is a part.
- An edge that never clears refuses.
- Each vertex off what they share is asked the same.

**Why.**
- Being in the band near a corner is unavoidable, because every face is thin at its corner. Coming back into the band farther along is an unresolved sliver of material or of gap. The far end of an edge is in the same position as a part.
- The clause now sorts whole edges by incidence: whether the edge touches what is shared. What matters is each point.
- No extent is read: where the stretch ends is never compared with anything, only the order along the edge.

**Examples.**
- *The control tongue's wall edge:* in the band for 1.7 cm from the shared vertex, then 6e-8 m clear at its far end. Valid.
- *A curved edge that clears and swings back to half a band:* refused by name. With the lever gone, nothing else would stop it.

**Need.** No body with such an edge is built yet. Straight edges on flat faces cannot return; only curved edges or faces can.

**Alternative: leave it legal.** `[topology.census]` asks an edge that shares a vertex only for its largest distance. Under that, a returning near-touch is certified. I lean against it.

### 3 and 4. The two sentences

- **Wholeness.** "Neither face lies wholly within the band of the other" is shown by any one point more than the band from the other face. A part or edge that cleared already is one.
  - "Its point farthest from what they share" was a hint about where to search, written as a definition.
  - It refuses as within the band only where every point is decided within it. A search that ends without a witness is a budget refusal and says so.
- **"Its run … times the sine … taken as one from a right angle on."**
  - Read at the planes' acute sine, it is the distance to the other face's plane: a sound bound from below, already covered by the inside reading.
  - "Taken as one from a right angle on" is not a bound where the other face crosses the shared line past the edge's end.
  - It needs no sentence.

### Ratified text (`[topology.tiers]`; all agent text you approved on PR 8452)

- **Old:** "each part of either face's boundary that does not meet what they share (an edge with no vertex on it, a vertex off it) is more than the band from the other face".
  **New:** "each edge of either face is more than the band from the other face over all of it but the stretches that run out from where it meets what they share until it is first decided clear of the band (an edge that meets nothing shared has none; one that never clears refuses), and so is each vertex off what they share".
- **Old:** "bounded from below over that face's surface less what is decided outside its trim, and from above by points decided on the face, so nothing asks where on the face the least is attained."
  **New:** "the lesser of its distance to that face's boundary, read edge against edge, and its distance to the face's inside: where the first is more than the band, the surface within the band of the part holds none of that boundary, so each connected piece of it lies wholly on the face or wholly off it, and one point of it says which."
- **Old:** "A face with no such part is asked the distance to the other face of its point farthest from what they share, which between flat faces is its run … taken as one from a right angle on."
  **New:** "Neither face lies wholly within the band of the other: one point of each more than the band from the other shows it, and an edge or vertex that cleared is such a point; it refuses as within the band only where every point is decided so."
- **Placement's margin** is not clause text. It goes in the `cell_region` row of `crates/topo/README.md`: "a patch is decided clear of the trim by the trim's certified error, never by a verdict's band".

**What you would be accepting.**
- A new edge-against-edge reading beside the existing one. Near-run's curve bracket is that reader.
- Placement decides at the trim's certified error, for every reader of it. More patches get decided, and refusals that came from the blind band stop.
- A returning neighbour edge refuses by name.
- Your PR 7994 rule is unchanged.

**Not settled.**
- The cost beside a curved trim: measurement running.
- A real body whose neighbour edge returns into the band: it needs a curved-edge fixture.
- Whether placement's band margin was ever a ruling of yours: its provenance could not be traced.

**Confidence.**
- The band is spent twice: sure.
- The combined final state closes the window to the model's floor: likely.
- Its cost beside curved trims: unsure.
- Rule 2: likely. Items 3 and 4: sure.

## For the orchestrator

**1. What moves me: item 1's reading.**
- The other report's two-reading form decides the part exactly against the band. It is census's own number for the boundary half and needs no cell-filling. My cover-only form kept the measured cost.
- Corrections to its sentence: "one point of *each connected piece*", since the surface within the band of a part can be several pieces. Its refusal arm also needs stating.
- Items 2 to 4: I take its sentences, changing "stretch" to "stretches" (an edge can meet what is shared at both ends) and "first clears" to "first decided clear". I keep the typed wholeness refusal, because a budget stop is a different decision under `[tolerance.recourse]`, not one story with a payload flag.

**2. Root and final states: one final state, two parts.**
- **The root is placement's margin.** The other report says so in its own residue: the point door "closes only when the door takes the caller's certificate", and "that door change is the root fix".
- **Its argument against "only shrink the margin" is half right.**
  - It is wrong that the window does not close: at the trim's certified error it closes to the model's floor, which no reading can pass.
  - It is right about cost: the cover's cell-filling cost stays.
- **My argument against its form is answered only if the point door is fixed too.** Without the fix, a classifying point within half a band of the trim is undecided.
- **So the final state is its readings on top of my placement margin.** Neither alone is the final state.

**3. Results of the running measurement that would change this.**
- If (b) (the bracket plus one point) is no cheaper than (a) (the cover with the margin fixed) on the curved-trim cases, the second reading earns nothing over one. I would then recommend (a) alone: one reader, shared with the walk.
- If (a) does not clear the flap, placement's margin is not the whole cause, and my root claim is wrong.
- If (b) clears the flap with the point door still at the band, the margin change is needed only for the walk, not for parts.

**4. For the unit.**
- **Boundary reader:** `NearRun::of` re-aimed from the part to each boundary edge of the other face, closed forms kept.
- **Inside reader:** the connected pieces of surface within the band of the part; one placed point per piece.
- **Placement:** `Ball::clear_as` and the point door take a margin from the trim's certified error, separate from the question's band.
- **Pins:**
  - the flap clears;
  - fringe rows at 1.05, 1.5, 3 and 5 bands clear;
  - 0.5 and 1 band refuse by name;
  - a gap within the certified error of the band's edge refuses as ambiguous, not `Budget`;
  - a 15 nm coplanar slot through the walk clears.
- **Mutants:**
  - the band margin restored (the flap goes red);
  - one point for all pieces instead of one per piece;
  - the boundary half dropped.

**5. Unchecked.**
- The provenance of the band in placement (shallow clone).
- That a piece of surface within the band of a part can be several pieces on the tour's curved faces. This follows from the geometry; it was not seen in the tree.
- The second-order sentence's "the angle" and "the run" have no antecedent once the formula goes. This is the other report's note, and I agree it belongs to the lever-removal unit.
