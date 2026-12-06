## For Ev

**Asked: two rulings, two wording fixes, one added sentence.**
1. **Near the other face's edge, keep the promise as written.** More than the band clears a part. The window in which a valid part 1 to 2 bands away is refused is a code defect, mended in two places. (likely)
2. **An edge that meets what the two faces share is asked too**, past where it first clears the band. (likely)
3. **Wholeness** is shown by one point of the face more than the band from the other face. (sure)
4. **The flat-face formula sentence goes.** (sure)
5. **One sentence is added to `[tolerance.measure]`**, so the class of defect behind item 1 is ruled out in words. (likely)

**Terms.**
- *ε*: the model's precision, 1e-9 m.
- *Band*: ε to K·ε, so 1e-8 m (K = 10). A reading inside the band refuses as ambiguous.
- *Part*: an edge or vertex of one face's boundary that does not meet what the two faces share.
- *Trim*: a face's boundary. The surface the face lies on continues past it.
- *Placement*: the tree's test of whether a patch of surface is on its face, off it, or undecided. It first checks the patch is clear of the trim, then places the patch's centre point on or off the face.
- *Certified error*: how far a stored edge is proved to lie off its surface. It is at most ε on a valid body.
- *Neighbour edge*: an edge that is not shared but ends at a shared vertex.

### 1. A part near the other face's edge

**What the window is evidence of (sure, read from the code).**
- Placement uses the verdict's band as its own margin in both of its steps. So surface up to one band outside a trim is never left out, and a part needs two bands to clear.
- Placement needs a margin only for the trim's certified error. The band belongs to the verdict.
- The walk's own distance reading between faces that do not meet uses the same placement. It has the same window: two coplanar faces across a 15 nm slot would be refused (read from the code, not run).
- Separately, the reading fills the gap between the part and the trim with square patches of surface. That is why its cost grows as part length ÷ (gap − band), up to millions of pairs.

**Final state.**
- **Placement decides at the trim's certified error, in both steps, for every reader.** Once a patch is certified clear of every edge and vertex, its centre cannot lie on the boundary, so only its side is read. This closes the window, the walk's included.
- **A part's distance to the other face is the lesser of two readings:**
  - *to that face's boundary*, edge against edge. This is `[topology.census]`'s number for two edges that share nothing.
  - *to that face's inside*. Where the boundary reading is more than the band, the surface within the band of the part holds none of the trim. So each connected piece of that surface is wholly on the face or wholly off it, and one point of each piece says which.
- No nearest point is needed anywhere.

**The flap** (main certifies it): 1.5 bands wide, its far edge 1.5 bands past the plate's edge. Edge against edge, it is 1.5 bands from the plate's edge. The surface under it is off the plate, shown by one point. It clears.

**What remains.** A gap within the trim's certified error of the band's top cannot be read finer than the trim is defined. It refuses as ambiguous, naming the part, the face and the gap, never as a budget refusal.

### 2. An edge that meets what the two faces share

**Rule.** Near where an edge meets what the two faces share, it may lie within the band of the other face: every face is thin at its corner. Past where it first clears the band, from each place it meets what they share, it is asked what a part is asked. An edge that never clears refuses.

**Why.**
- A part within the band is an unresolved sliver of material or of gap. The far stretch of a neighbour edge is in the same position.
- The clause concedes by geometry ("beside what two faces share they are within the band"). But it chooses what to ask by one key: whether the edge touches a shared vertex. The two disagree for an edge that leaves the band and returns.

**Examples.**
- *A wall edge:* in the band for 1.7 cm from a shared vertex, then 6e-8 m clear at its far end. Valid.
- *A curved edge that clears and swings back to half a band:* refused by name. Once the lever is removed, nothing else would stop it.
- *An edge joining two shared vertices, in the band near both ends and clear between:* valid.

**Need.** No body with a returning edge has been built yet. Straight edges on flat faces cannot return; curved edges or faces can.

**Alternative: leave it legal**, on `[topology.census]`'s largest-distance rule for cells that meet. The same near-touch would then pass or refuse according to whether the edge happens to touch a shared vertex. I lean against.

### 3 and 4. The two sentences

- **Wholeness.** Any one point decided more than the band from the other face shows a face is not wholly within the band. "Its point farthest from what they share" was a search hint written as a definition.
  - A face refuses *as within the band* only where every point of it is decided so.
  - A search that ends with no such point is a budget refusal, and says so.
- **The formula.** Run × sine is the distance to the other face's plane. It is a bound from below only when the run is measured from the shared edge's line. "Taken as one from a right angle on" is no bound where the other face crosses that line past the edge's end. The inside reading already gives what is right in it.

### 5. The `[tolerance.measure]` sentence

The clause already says a bound a decision stands on is "refined against that decision, never to a resolution chosen ahead of it". Placement's band margin broke that in spirit, but the sentence can be read as being about bracket widths only.

Three open findings share this cause:
- this window;
- the walk's window;
- a point 8.9e-10 m off a trim taken as on its face.

### Ratified text

The `[topology.tiers]` text being changed is agent text you approved on PR 8452 ("this broadly makes sense"; "sure, i think this makes sense"). The new passage, replacing "It asks what it asks of pieces that do not meet …" through "… taken as one from a right angle on.":

> It asks what it asks of pieces that do not meet: each part of either face's boundary that does not meet what they share (an edge with no vertex on it, a vertex off it) is more than the band from the other face, and so is the rest of each edge that does meet it, past where the edge first clears the band from each place it meets what they share (an edge that never clears refuses); and neither face lies wholly within the band of the other. It reads both as distances to the other face itself, never to the surface or the curve a cell lies on continued past it ([topology.census]). Each such part, and each such rest of an edge, is asked its least distance to the other face as trimmed, read on its own pieces: the lesser of its distance to that face's boundary, read edge against edge, and its distance to the face's inside: where the first is more than the band, the surface within the band of the part holds none of that boundary, so each connected piece of it lies wholly on the face or wholly off it, and one point of it says which. More than the band clears it, and a reading inside the band refuses, naming the part, the face and the gap. This is a distance between pieces that do not meet, and it may refuse; between cells of the two faces themselves a distance only clears. A face is shown not to lie wholly within the band of the other by one point of it decided more than the band from the other face, and a part or a rest that cleared is such a point; a face refuses as within the band only where every point of it is decided so.

The sentence beginning "the lesser of its distance to that face's boundary" is my choice; the alternative keeps the approved "bounded from below over that face's surface less what is decided outside its trim, and from above by points decided on the face, so nothing asks where on the face the least is attained".

**`[tolerance.measure]`** (my choice; the alternative is no change). After "never to a resolution chosen ahead of it", add:

> A reading that only builds such a bound keeps or drops what it reads on certified error, and asks no band of its own.

**Not in DESIGN:** placement's margin is written on the `cell_region` row of `crates/topo/README.md` and lands with the code.

**What you would be accepting.**
- Placement's margin moves from the band to the trim's certified error, in both steps, for every reader of it. More surface is decided off its face, and the refusals the blind band caused stop.
- An edge-against-edge reading beside the surface one.
- A returning neighbour edge refuses by name.
- Your PR 7994 rule is unchanged: cells of the two faces still only clear.

**Not settled, and what would settle it.**
- **Cost beside a curved trim.** A measurement is running.
  - If edge against edge is no cheaper than patches of surface once placement is fixed, the second reading earns nothing on cost, but the identity in the passage still holds.
  - If fixing placement does not close the window on the flap, item 1's diagnosis is wrong.
- **A real body whose neighbour edge returns into the band.** This needs a curved-edge fixture.
- **Whether placement's band margin was ever your ruling.** Its history could not be traced.

**Confidence.** That the band is counted twice: sure. That the two-part fix closes the window: likely. Cost beside curved trims: unsure. Item 2: likely. Items 3 and 4: sure. Item 5: likely.

## For the orchestrator

**New this round:**
- I sign the draft's frame unchanged, and take "first clears" over "first decided clear".
- I reverse my round-3 position on [BOUND] to choice 2, on its merits.
- I choose 2 for `[tolerance.measure]`.
- With the other designer's round-3 choices, I believe we now agree on every sentence. If not, each remaining difference is the one-line choice already marked in For Ev.

**For the unit (item 2's reading):**
- Pieces from the shared end decided within the band, then at most one undecided piece at the crossing, then pieces decided clear to the end.
- A second in-band or undecided piece after a clear one refuses by name.
- The straddling piece never refuses.

**Unchecked, carried:**
- Band-margined decisions inside `contfp`'s parity walk and `curved_face_placement`.
- The flap's length.
- That the refusal near a trim is never typed as a coincidence on a surface distance alone (the other designer's note).
- The second-order sentence's "the angle" and "the run" lose their antecedent once the formula goes; the lever-removal unit owns that.
- Nothing was built or run.
