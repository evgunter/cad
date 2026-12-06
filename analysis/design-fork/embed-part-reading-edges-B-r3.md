## For Ev

**Asked: two rulings and two wording fixes.**
1. **Near the other face's edge, keep the promise as written** ("more than the band clears it"). The window between one and two bands is a code defect, not a limit to state. No clause text changes. (likely)
2. **An edge that meets what the two faces share is asked too**, past where it first clears the band, at each end where it meets them. (likely)
3. **Wholeness** is shown by one point of the face more than the band from the other face. (sure)
4. **The flat-face formula** ("its run … times the sine … taken as one from a right angle on") comes out of the clause. (sure)

**Terms.**
- *ε*: the model's precision, 1e-9 m. *Band*: ε to K·ε, 1e-8 m (K = 10). A reading inside the band refuses as ambiguous.
- *Part*: an edge or vertex of one face's boundary that does not meet what the two faces share.
- *Trim*: a face's boundary. The surface the face lies on continues past it.
- *Placement*: the tree's test of whether a patch of surface is on its face, off it, or undecided. It runs in two steps: it checks that the patch is clear of the trim, then places the patch's centre point on or off the face.
- *Certified error*: how far a stored edge is proved to lie off its surface. It is at most ε on a valid body.
- *Neighbour edge*: an edge that is not shared but ends at a shared vertex.

### 1. A part near the other face's edge

**What the evidence is of (sure; read from the code).**
- Placement uses the verdict's band as its own margin, in both steps:
  - a patch counts as clear of the trim only past one band;
  - its centre point is placed only if that point is more than a band from every edge.
- So surface up to one band outside a trim is never left out, and a part needs two bands to clear.
- Placement needs a margin only for the trim's certified error. `[tolerance.measure]` already forbids the rest: "any bound a kernel decision stands on … is refined against that decision, never to a resolution chosen ahead of it."
- The walk's own distance reading between faces that do not meet uses the same placement, so it has the same window.

**Recommended final state: one fix in two parts.**
- **(a) Placement decides at the trim's certified error, in both steps.** Once the patch is certified clear of every edge and vertex, its centre cannot lie on the boundary, so only its side is read. Every reader of placement inherits this. This closes the window.
- **(b) Near a trim, the part is read against the other face's boundary, edge against edge.** Once that reading is more than the band, the surface within the band of the part holds none of the trim. So each connected piece of that surface is wholly on the face or wholly off it, and one placed point per piece says which.
  - This removes the cost of filling the gap with patches. That cost runs as part length ÷ (gap − band), and it would leave a long flap refused by budget.
  - (b) is a way of bounding the number, not its definition, so it is described on the crate page, not in the clause.
- **What remains:** a gap within the trim's certified error of the band's top cannot be read finer than the trim is defined. It refuses as ambiguous, naming the part, the face and the gap, never by budget.

**The flap.** 1.5 bands wide, with its far edge 1.5 bands past the plate's edge; main certifies it. It is 1.5 bands from the plate's edge, the surface under it is off the plate, and it clears.

**Why no clause text changes.** The sentence you approved reads "bounded from below over that face's surface less what is decided outside its trim, and from above by points decided on the face". That is right once "decided" means at the trim's certified error.

**Alternative: state the window as a limit.** It refuses a valid body that main certifies, and it puts a code margin into the clause. Rejected.

### 2. An edge that meets what the two faces share

**Rule.** Near where an edge meets what the two faces share, it may lie within the band of the other face; every face is thin at its corner. Past where it first clears the band, it is asked what a part is asked. An edge that never clears refuses.

**Why.**
- If a part lies within the band, its face ends before the gap to the other face has opened past the band. That is an unresolved sliver of material or of gap.
- The far stretch of a neighbour edge is in exactly that position.
- The clause concedes by geometry ("beside what two faces share they are within the band") but chooses what to ask by one key: whether the edge touches a shared vertex. The two disagree for an edge that leaves the band and returns.

**Examples.**
- *A wall edge (the control tongue).* It leaves a shared vertex 6e-7 rad under the other face, stays in the band for 1.7 cm, and ends 6e-8 m clear. Valid.
- *A curved edge that clears and swings back to half a band.* Refused, naming the edge, the face and the gap. Once the lever is removed, nothing else would stop it.
- *An edge that joins two shared vertices, in the band near each end and clear between.* Valid: each end is a stretch running out from what is shared.

**What it decides.** Where a stretch ends is compared with nothing. No extent is read.

**Alternative: leave it legal**, on `[topology.census]`'s largest-distance rule for cells that meet. The same near-touch would then be refused or certified according to whether the edge touches a shared vertex somewhere. I lean against it.

**The need.** No body with such an edge has been built. Straight edges on flat faces cannot return; curved edges or faces can.

### 3 and 4. The two sentences

- **Wholeness.** "Neither face lies wholly within the band of the other" is shown by any one point decided more than the band from the other face. The farthest point is only the best place to look.
  - It refuses *as within the band* only where every point of the face is decided so.
  - A search that ends with no such point is a budget refusal, and says so.
- **The formula.** Run × sine is the distance to the other face's *plane*. It is a bound from below only when the run is measured from the shared edge's line. "Taken as one from a right angle on" is no bound where the other face crosses that line past the edge's end. The clause's bound from below already covers what is right in it.

### Ratified text (`[topology.tiers]`)

All of this is agent text you approved on PR 8452.

- **Parts.**
  - *Old:* "each part of either face's boundary that does not meet what they share (an edge with no vertex on it, a vertex off it) is more than the band from the other face"
  - *New:* "each part of either face's boundary that does not meet what they share (an edge with no vertex on it, a vertex off it), and each edge that does, past where it first clears the band from each place it meets what they share, is more than the band from the other face; an edge that never clears refuses"
- **Wholeness.**
  - *Old:* "A face with no such part is asked the distance to the other face of its point farthest from what they share, which between flat faces is its run … taken as one from a right angle on."
  - *New:* "A face with no such part is cleared by a point of it decided more than the band from the other face, and refuses as within the band only where every point of it is decided so."
- **The bound sentence and placement's margin:** no clause change.
  - The `cell_region` row of `crates/topo/README.md` describes the door as built ("a patch is decided against the trim at the trim's certified error, in both steps"). That lands with the code, since it records no new decision.

**What you would be accepting.**
- Placement's margin moves from the band to the trim's certified error, in both of its steps, for every reader of it, including the walk's distance reading.
- A returning neighbour edge refuses by name.
- Your PR 7994 rule is unchanged: cells of the two faces still only clear.

**What would change this.**
- A measurement is running. If moving placement's margin does *not* close the window on the flap, the window has a cause beyond placement, and item 1's diagnosis is wrong.
- If the cover alone, margin fixed, clears long flaps well inside the gate's budget, then (b) is only an optimisation. Nothing put to you changes.

**Confidence.**
- The window comes from placement's band margin in both steps: sure.
- (a) closes it: likely.
- (b) removes the cost: likely for straight edges, unsure beside curved trims.
- Rule 2: likely.
- Items 3 and 4: sure.

## For the orchestrator

**Your summary of the final state is mine**, with one addition: the neighbour-edge rule applies from *each* place an edge meets what is shared.

**1. The bound sentence: I take the other designer's position (no clause change).**
- The number is defined by "least distance to the other face as trimmed".
- The cover reading and the two readings are both ways of bounding it.
- The ratified sentence describes the cover, which is correct once placement's margin is fixed. (b) is how the unit makes it cheap, and it belongs on the crate page.
- I withdraw my rewrite.

**2. The neighbour-edge sentence: one text, combining both.**
- I take the other designer's frame (the parts sentence kept, plus the rest of meeting edges).
- I take its "first clears" over my "first decided clear". The rule should be geometric, and how a search finds the point is the unit's business.
- I keep "from each place it meets what they share". As written, its "the rest … past where it first clears the band" refuses a valid edge joining two shared vertices: the stretch coming back into the band near the second vertex lies past where it first cleared.
- If the other designer still differs, the one line for Ev is: "Is an edge joining two shared vertices, in the band near both ends and clear between, valid (each end conceded) or refused (only the first end conceded)?"

**3. Where placement's margin is written: no DESIGN sentence owed.**
- `[tolerance.measure]`'s last sentence already forbids a bound decided at a resolution chosen ahead of its decision.
- The certified error is `[tolerance.residuals]`' own bound.
- The README row describes the door as built, landing with the change.

**4. The other designer's fact: confirmed by reading at `50b54a5ac9`.**
- `cell_region_lifted` calls `place(body, face, stored, at, band)`.
- `place` calls `contfp(body, face, normal, station, band).ok()` on a plane, and `curved_face_placement(…, band).ok()?` otherwise. A refusal or an `OnEdge`/`OnVertex` reading becomes `Undecided`.
- So both steps must move. The pre-pass is redundant once the ball is certified clear of every edge and vertex at the certified error: the station lies in the ball.
- The change belongs to `cell_region_lifted`'s call path only. `station_region`'s other callers keep their own margins until each is checked.

**Measurement predictions.**
- **(a) with only `clear_as` moved:** the window stays at (10ε, 20ε].
- **(a) with both steps moved:** the window closes to about (10ε, band + certified error], and cost scales as length ÷ (gap − band).
- **(b):** straight cases in tens of pairs. The elliptic case is unknown. If it runs to 1e5 pairs, the bracket needs chord-and-sagitta enclosures; the design stands.

**Unchecked.**
- Band-margined decisions inside `carrier_loop_side` and `curved_face_placement` themselves.
- The flap's length.
- Provenance of the band in placement (shallow clone).
- Nothing was built or run.
