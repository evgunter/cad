## For Ev

**Asked: two rulings, two wording fixes, and one optional sentence.**
1. **Near the other face's edge: keep the promise as written** ("more than the band clears it"). The window between one and two bands is a defect in the code, mended in two places that make one design. (likely)
2. **An edge that meets what the two faces share is asked too**, past where it first clears the band. (likely)
3. **Wholeness** is shown by one point more than the band from the other face. (sure)
4. **The flat-face formula sentence goes.** (sure)
5. **Optional:** one sentence added to `[tolerance.measure]`, so the class of defect behind item 1 is ruled out in words. (likely)

**Terms.**
- *Band*: ε to K·ε, 1e-8 m (ε = 1e-9 m, K = 10). A reading inside it refuses as ambiguous.
- *Part*: an edge or vertex of one face's boundary that does not meet what the two faces share.
- *Trim*: a face's boundary; the surface the face lies on continues past it.
- *Placement*: the tree's reading of whether a patch of surface is on its face, off it, or undecided. It checks that the patch is clear of the trim, then places the patch's centre point.
- *Certified error*: how far a stored edge is proved to lie off its surface, at most ε on a valid body.
- *Neighbour edge*: an edge that is not shared but ends at a shared vertex.

### 1. A part near the other face's edge

**What the window is evidence of (sure, read from the code).**
- Placement uses the band as its own margin, in both of its steps. So surface up to one band outside a trim is never left out, and a part needs two bands to clear.
- Placement's own question is whether a patch holds any of the trim. Its margin only needs to cover the trim's certified error. The band belongs to the verdict.
- Every reader of placement inherits the blind band. That includes the walk's distance reading between faces that do not meet: two coplanar faces across a 15 nm slot would be refused (read, not run).
- Separately, the reading fills the gap between the part and the trim with square patches of surface. That is why its cost runs as part length ÷ (gap − band), up to millions of pairs.

**Final state.**
- **Placement decides at the trim's certified error, in both steps, for every reader.** This closes the window, the walk's included.
- **A part's distance to the other face is the lesser of two readings.**
  - *To that face's boundary*: edge against edge. This is `[topology.census]`'s own number for two edges that share nothing.
  - *To that face's inside*: where the first reading is more than the band, the surface within the band of the part holds none of the trim. So each connected piece of it is wholly on the face or wholly off it, and one point says which.
- No nearest point is found, as you asked on PR 8452.

**The flap** (1.5 bands wide, far edge 1.5 bands past the plate's edge; main certifies it): edge against edge it is 1.5 bands from the plate's edge; the surface under it is off the plate, by one point; it clears.

**What remains.** A gap within the trim's certified error of the band's top refuses as ambiguous, naming the part, the face and the gap. It is never a budget refusal.

**A measurement is running; the result that would change this.** If edge against edge is no cheaper than patches of surface with placement fixed, on straight and curved trims alike, the second change earns nothing. Then only placement changes, and the clause's bound sentence stays as you approved it.

### 2. An edge that meets what the two faces share

**Rule.** Each edge of either face is more than the band from the other face, except on the stretches that run out from where it meets what they share until it first clears the band.
- An edge that meets nothing shared has no such stretch: that is a part.
- An edge that never clears refuses.

**Why.** Every face is thin at its corner, so an edge is unavoidably within the band as it leaves a shared vertex. Coming back into the band farther along is an unresolved sliver, the same defect as a part within the band.

**What it is evidence of.** The clause concedes by geometry ("beside what two faces share they are within the band") but chooses what to ask by a key: whether the edge touches a shared vertex. The two disagree for an edge that leaves the band and returns.

**Examples.**
- *The control tongue's wall edge*: in the band for 1.7 cm from the shared vertex, then 6e-8 m clear at its far end. Valid.
- *A curved edge that clears and swings back to half a band*: refused by name. With the lever gone, nothing else would stop it.

**Alternative: leave it legal**, since `[topology.census]` asks an edge sharing a vertex only for its greatest distance. A returning near-touch is then certified. I lean against.

**Need.** No such body is built yet. Straight edges on flat faces cannot return; curved edges or faces can.

### 3 and 4. The two sentences

- **Wholeness.** Any one point decided more than the band from the other face shows a face is not wholly within the band; "its point farthest from what they share" was a search hint written as a definition. It refuses *as within the band* only where every point is decided so. A search that ends without a point is a budget refusal.
- **The formula.** Run × sine at the planes' own angle is the distance to the other face's plane, a bound from below that the inside reading already gives. "Taken as one from a right angle on" is not a bound where the other face crosses the shared line past the edge's end.

### 5. The optional sentence

- **Why.** `[tolerance.measure]` says a bound a decision stands on is "refined against that decision, never to a resolution chosen ahead of it". Placement's band margin broke the spirit of that but arguably not its letter: it is a verdict used as an ingredient, not a bracket's width.
- **What it rules out.** Three open findings share the cause: this window, the walk's window, and a point 8.9e-10 m off a trim taken as on its face.
- **If you would rather not add to DESIGN**, the specific fact still goes on the crate page and nothing else here depends on it.

### Ratified text (`[topology.tiers]`: agent text you approved on PR 8452)

- **Old:** "each part of either face's boundary that does not meet what they share (an edge with no vertex on it, a vertex off it) is more than the band from the other face".
  **New:** "each edge of either face is more than the band from the other face over all of it but the stretches that run out from where it meets what they share until it first clears the band (an edge that meets nothing shared has none; one that never clears refuses), and so is each vertex off what they share".
- **Old:** "bounded from below over that face's surface less what is decided outside its trim, and from above by points decided on the face, so nothing asks where on the face the least is attained."
  **New:** "the lesser of its distance to that face's boundary, read edge against edge, and its distance to the face's inside: where the first is more than the band, the surface within the band of the part holds none of that boundary, so each connected piece of it lies wholly on the face or wholly off it, and one point of it says which."
- **Old:** "A face with no such part is asked the distance to the other face of its point farthest from what they share, which between flat faces is its run … taken as one from a right angle on."
  **New:** "Neither face lies wholly within the band of the other: one point of each more than the band from the other shows it, and an edge or vertex that cleared is such a point; a face refuses as within the band only where every point of it is decided so."
- **Optional, `[tolerance.measure]`**, after "never to a resolution chosen ahead of it": "A reading that only builds such a bound keeps or drops what it reads on certified error, and asks no band of its own."

**What you would be accepting.**
- Placement's margin moves from the band to the trim's certified error for every reader. More surface is decided off its face, and the refusals the blind band caused stop.
- An edge-against-edge reading beside the surface one.
- A returning neighbour edge refuses by name.
- Your PR 7994 rule is unchanged: cells of the two faces still only clear.

**Not settled.**
- The cost beside a curved trim (measurement running).
- A real body whose neighbour edge returns (needs a curved-edge fixture).
- Whether placement's band margin was ever your ruling: its history could not be traced.

**Confidence.** The band is spent twice: sure. The combined state closes the window: likely. Cost beside curved trims: unsure. Rule 2: likely. Items 3 and 4: sure.

## For the orchestrator

**Your reading of my position is right**, with one precision: "placement decides at the trim's certified error" means both steps, the ball's clearance (`Ball::clear_as`) and the station's own placement (`place` → `contfp(…, band)`). Moving only the first leaves the window where it is.

**1. The bound sentence: I take B's rewrite.**
- "The lesser of its distance to the boundary and to the inside" is an identity of the number. Its boundary half is the census's own number, so the question and tier 3 read one distance between two edges once. That is definition.
- "Each connected piece … one point" is the theorem that makes the inside half decidable with no margin of its own.
- I had left the old sentence standing because it stays literally true. But it describes the reading being replaced, and "decided outside its trim" is the phrase the window was built from. A clause that describes a reading no longer built is the worse state.
- It stays conditional on the measurement, as in Ev's section. My condition is narrower than B's: B drops the second reading if it is no cheaper on curved trims; I would drop it only if it is no cheaper on straight ones too, since the flap and the 0.8 m case are straight.

**2. The neighbour-edge sentence: B's, with one phrase changed.**
- **Taken from B:** its frame, "stretches" (an edge can meet what is shared at both ends), and the vertices clause.
- **Kept from mine:** "until it first clears the band", not "until it is first decided clear".
- **What the difference decides:** whether the verdict may depend on depth. A brief clearing before a return, seen only on refinement, moves the "first decided" point, so one body passes shallow and refuses deep. "Clears" fixes the rule on the body.
- **What B's word was protecting, for the unit:** the piece that straddles the crossing can never be decided either way and must not refuse. The reading wants pieces decided within the band from the shared end (bounded from above by the shared vertex or points decided on the face), one undecided piece at the crossing, then decided clear to the end. A second undecided or in-band piece after a clear one refuses by name.
- This is not worth a choice for Ev unless B holds to "decided".

**3. Where placement's margin is written.**
- **Crate page:** B's sentence on the `cell_region` row of `crates/topo/README.md`, widened to the station: "a patch is decided clear of the trim, and its station placed, by the trim's certified error, never by a verdict's band". The row exists today and says nothing of margins.
- **DESIGN:** a sentence is owed, I think, and it is offered as optional item 5. `[tolerance.measure]`'s sentence covers it in spirit but reads as being about bracket widths. It binds future work, so it is Ev's to accept.
- I could not trace who wrote `[tolerance.measure]`'s last sentence (shallow checkout).

**4. The wholeness sentence** is B's round-2 text with the pronoun fixed ("a face refuses", for "it refuses").

**Still unchecked.**
- Whether the parity walk after `contfp`'s pre-pass has band-margined decisions of its own.
- The curved door (`curved_face_placement`).
- **A refusal's type near a trim.** Where the boundary reading is in the band and the part stands over the surface just outside the trim, the bound from below can reach zero. The unit must not report a coincidence there on a surface distance alone.
- The second-order sentence's "the angle" and "the run" lose their antecedent once the formula goes (the lever-removal unit's).
- Nothing was built or run.
