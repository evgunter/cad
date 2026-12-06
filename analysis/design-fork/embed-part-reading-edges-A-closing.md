## For Ev

**Asked: four rulings on `[topology.tiers]`, and one optional sentence in `[tolerance.measure]`.**
1. **A part near the other face's edge: keep the promise as written** ("more than the band clears it"). The window between one and two bands is a code defect, not a limit to state. (likely)
2. **An edge that ends on what the two faces share is asked too**, past where it first leaves the band of the other face. (likely)
3. **Wholeness** is shown by one point of the face more than the band from the other face. (sure)
4. **The flat-face formula** ("its run … times the sine … taken as one from a right angle on") comes out. (sure)
5. **Optional:** one sentence saying the band is spent once, by the decision, and not again by a reading that feeds it. (likely)

**Terms.**
- *ε*: the model's precision, 1e-9 m. *Band*: ε to 10ε (1e-8 m). A reading inside the band refuses as ambiguous.
- *Part*: an edge or vertex of one face's boundary that does not meet what the two faces share.
- *Neighbour edge*: an edge that is not shared but ends at a shared vertex.
- *Trim*: a face's boundary. The surface the face lies on continues past it.
- *Placement*: the code's test of whether a patch of surface is on its face, off it, or undecided. It has two steps: it checks the patch is clear of the trim, then places the patch's centre on or off the face.
- *Certified error*: how far a stored edge is proved to lie off its surface. It is at most ε on a valid body.

### 1. A part near the other face's edge

**What the evidence is of (sure; read from the code).**
- Placement uses the band as its own margin in both steps. A patch counts as clear of the trim only past one band, and its centre is placed only when more than a band from every edge.
- So surface up to one band outside a trim is never left out, and a part there needs two bands to clear. The band is spent twice.
- The walk's own distance reading between faces that do not meet uses the same placement and has the same window.

**Recommended final state.**
- **(a) Placement decides at the trim's certified error, in both steps**, wherever it only feeds a distance. This closes the window, for this reading and for the walk's.
- **(b) Near a trim, the part is read against the other face's boundary, edge against edge.** Where that distance is more than the band, the surface within the band of the part holds none of the trim. So each connected piece of that surface is wholly on the face or wholly off it, and one placed point says which.
  - This removes the cost of filling the gap with patches, which runs as part length ÷ (gap − band) and refuses long parts by budget.
- **What remains:** a gap within the certified error of the band's top cannot be read finer than the trim is defined. It refuses as ambiguous, naming the part, the face and the gap.

**Example: the flap.** It is 1.5 bands wide, with its far edge 1.5 bands past the plate's edge. Main certifies it. The first prototype refused it by budget. Under (a) and (b) it is 1.5 bands from the plate's edge, the surface under it is off the plate, and it clears.

**Alternative: state the window as a limit.** It refuses a valid body that main certifies, and writes a code margin into the clause. Rejected.

### 2. An edge that ends on what the two faces share

**Rule.** Near its shared end a neighbour edge may lie within the band of the other face, since every face is thin at its corner. Past where it first leaves the band it is asked what a part is asked. An edge that never leaves the band refuses.

**Why.** A part within the band means its face ends before the gap to the other face has opened past the band. The far stretch of a neighbour edge is in the same position. The clause as ratified exempts the whole edge because one end touches a shared vertex.

**Examples.**
- *A wall edge (the control tongue).* It leaves a shared vertex 6e-7 rad under the other face, stays in the band for 1.7 cm, and ends 6e-8 m clear. Valid.
- *A curved edge that clears, then swings back to half a band.* Refused, naming the edge, the face and the gap. With the formula of item 4 gone, nothing else stops it.
- *An edge joining two shared vertices, in the band near each end and clear between.* Valid: each end is conceded.

**Alternative: leave it legal.** The same near-touch is then refused or certified according to whether the edge touches a shared vertex somewhere. I lean against it. No body with such an edge has been built; straight edges on flat faces cannot return, curved ones can.

### 3 and 4. Two sentences that could not be built as written

- **Wholeness.** One point of the face decided more than the band from the other face shows it. The farthest point is only the best place to look.
  - The face refuses *as within the band* only where every point of it is decided so. A search that ends without such a point is a budget refusal and says so.
- **The formula.** Run × sine is the distance to the other face's *plane*, and bounds the distance to the face only for points beside the shared edge. "Taken as one from a right angle on" is no bound where the other face ends short.

### 5. The optional sentence

- The defect in item 1 is one rule misapplied twice: a reading that only feeds a distance applied the band itself, and the decision then applied it again.
- `[tolerance.measure]` ends: "any bound a kernel decision stands on … is refined against that decision, never to a resolution chosen ahead of it." That speaks of how finely a bound is refined. It does not say which margin a reading inside the bound uses, and the general rule "a reading inside the band refuses" points an implementer the wrong way.
- Without the sentence, the fix is recorded for one door on one crate page, and the next reading built from two readings can repeat it.

### Ratified text

All of the `[topology.tiers]` text below is agent text you approved on PR 8452.

- **Parts.**
  - *Old:* "each part of either face's boundary that does not meet what they share (an edge with no vertex on it, a vertex off it) is more than the band from the other face, and neither face lies wholly within the band of the other."
  - *New:* "each part of either face's boundary that does not meet what they share (an edge with no vertex on it, a vertex off it) is more than the band from the other face, and so is the rest of each unshared edge that does meet it, past where the edge, followed from each of its ends on what they share, first leaves the band of that face (an edge that never leaves it refuses); and neither face lies wholly within the band of the other."
- **What is asked.**
  - *Old:* "Each such part is asked its least distance to the other face as trimmed, read on the part's own pieces: …"
  - *New:* "Each such part, and each such rest of an edge, is asked its least distance to the other face as trimmed, read on its own pieces: …"
- **How the distance is bounded: no change (my choice of two put to me).**
  - Kept: "bounded from below over that face's surface less what is decided outside its trim, and from above by points decided on the face, so nothing asks where on the face the least is attained".
  - It stays true under (b): edge against edge is a way of deciding what is outside the trim, a connected piece at a time.
  - It keeps the answer to your question on PR 8452 (no nearest point is found).
  - The rewrite I was offered names edge against edge in the clause. That puts a method there before it is measured beside curved trims.
- **Wholeness and the formula.**
  - *Old:* "A face with no such part is asked the distance to the other face of its point farthest from what they share, which between flat faces is its run … taken as one from a right angle on."
  - *New:* "A face is shown not to lie wholly within the band of the other by one point of it decided more than the band from the other face, and a part or a rest that cleared is such a point; a face refuses as within the band only where every point of it is decided so."
- **`[tolerance.measure]`: add the sentence (my choice of two put to me).**
  - After "never to a resolution chosen ahead of it", add: "A reading that only builds such a bound keeps or drops what it reads on certified error, and asks no band of its own."
  - The other choice is no change, on the view that the existing sentence already covers it.
- **Not in DESIGN either way:** placement's margin is described on the `cell_region` row of `crates/topo/README.md` and lands with the code.

**What you would be accepting.**
- Placement's margin moves from the band to the certified error wherever placement feeds a distance, including the walk's distance reading.
- A returning neighbour edge refuses by name.
- Your PR 7994 rule is unchanged: between cells of the two faces themselves a distance only clears.

**Not settled: a measurement is still running.**
- If moving placement's margin in both steps does not close the window on the flap, the window has another cause and item 1's diagnosis is wrong.
- If edge against edge is no cheaper than patches with the margin fixed, (b) is not built. No text above changes in that case.

**Confidence.**
- The window comes from placement's band margin in both steps: sure. (a) closes it: likely.
- (b) removes the cost: likely for straight edges, unsure beside curved trims.
- Rule 2: likely. Items 3 and 4: sure. Item 5 is owed: likely.

## For the orchestrator

**1. The frame: signed, with one sentence amended.** The amendment keeps the draft's frame; each change stops a reading that changes meaning.
- *Draft:* "the rest of each edge that does meet it, past where the edge first clears the band from each place it meets what they share (an edge that never clears refuses)"
- *Mine:* "the rest of each unshared edge that does meet it, past where the edge, followed from each of its ends on what they share, first leaves the band of that face (an edge that never leaves it refuses)"
- **"unshared".** A shared edge "does meet" what the faces share and never clears, so as drafted it refuses, for every pair of adjacent faces.
- **"first leaves the band of that face".** "Clears the band from each place it meets" can be read as "is more than a band away from the shared vertex". That reading asks the control tongue 1e-8 m from its corner, where it is in the band for 1.7 cm, and refuses it. "Within the band of the other" is the clause's own idiom two lines later.
- **"each of its ends on" for "each place it meets".** A closed edge through one shared vertex has two ends there, and both are conceded. This is the least of the three; drop it if you prefer the draft's words.
- The rest of the draft I sign as written.

**2. [BOUND]: choice 1.** I withdraw my round-3 rewrite. This is not a move to converge; the reason is one I had not seen.
- In round 3 I said the ratified sentence describes the reading being replaced. It does not. Under (b) the surface within the band of the part is decided off the face by connected piece, which is still "that face's surface less what is decided outside its trim".
- So choice 1 is true in every outcome of the measurement. Choice 2 is the better text in only one of them.
- Choice 2 also drops "so nothing asks where on the face the least is attained", the clause's answer to Ev's own question.
- What choice 1 does not pin is the cost. Pin it on the crate page and with tests: the flap certified, and the 0.8 m part at 3.5 µm inside the gate's budget.

**3. `[tolerance.measure]`: choice 2.** Here I differ from B's round 3.
- `[tolerance.residuals]` gives the number (residual ≤ ε). It gives no rule for which margin a reading inside a bound uses.
- `[tolerance.measure]`'s last sentence is about resolution. `cell_region` passes `band` at both steps and no review read that as a breach of it.
- The cause has two instances today: this reading's window and the walk's.
- The sentence is scoped by "only builds such a bound". A caller of `station_region` for whom placement is itself the verdict keeps the band, which matches B's caution.
- If B holds, the one line for Ev is: "Should DESIGN say that a reading which only feeds a bound uses no band of its own, or does `[tolerance.measure]`'s last sentence already say it?"

**Unchecked.**
- Provenance of `[tolerance.measure]`'s last sentence (Ev's words or approved agent text).
- Whether the P0 station-off-trim row has the same cause. I did not re-read it this round and do not count it as a third instance.
- Nothing was built or run this round.
