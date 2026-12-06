## For Ev

**Asked: two rulings and two wording fixes.**
1. **Near the other face's edge: keep the promise as written** ("more than the band clears it"). The window between one and two bands is a defect in the code, in two parts, and both are mended. (likely)
2. **An edge that meets what the two faces share is asked too**, past where it first clears the band. (likely)
3. **Wholeness** is shown by one point more than the band from the other face. (sure)
4. **The flat-face formula** ("its run … times the sine … taken as one from a right angle on") comes out of the clause. (sure)

**Terms.**
- *Band*: ε to K·ε, 1e-8 m (ε = 1e-9 m, K = 10).
- *Part*: an edge or vertex of one face's boundary that does not meet what the two faces share.
- *Trim*: a face's boundary; the surface the face lies on continues past it.
- *Placement*: the tree's reading of whether a patch of surface is on its face, off it, or undecided. It first checks the patch is clear of the trim, then places the patch's centre point.
- *Certified error*: how far a stored edge is proved to lie off its surface, at most ε on a valid body.
- *Neighbour edge*: an edge that is not shared but ends at a shared vertex.

### 1. A part near the other face's edge

**Premise corrected.** On PR 8452 this window was put to you as a stated limit. It is not a limit of the rule.

**What the evidence is of (sure, read from the code).**
- Placement uses the band as its own margin, in both of its steps. A patch counts as clear of the trim only past one band. Its centre point is placed on or off the face only if it is more than a band from every edge.
- So surface up to one band outside a trim is never left out, and a part needs two bands to clear.
- Placement's own need is only the trim's certified error. The band is the threshold of the verdict, not of the bound under it.
- `[tolerance.measure]` says so: "any bound a kernel decision stands on … is refined against that decision, never to a resolution chosen ahead of it."
- Separately, the reading fills the gap between the part and the trim with square patches of surface. That is why its cost runs as part length ÷ (gap − band).

**Recommended final state: two changes, parts of one.**
- **(a) Placement decides at the trim's certified error, in both steps.** Every reader of placement inherits this, including the walk's own distance reading between faces that do not meet. This closes the window.
- **(b) Near a trim, the part is read against the other face's boundary, edge against edge.** Once that reading is more than the band, the surface within the band of the part holds none of the trim. So it is wholly on the face or wholly off it, and one placed point says which. This removes the cost.

**Why both.**
- **(a) alone** closes the window but keeps the cost. By the measured scaling, the flap's far edge (1.5 bands out) needs about its length ÷ 4 nm pairs. Past roughly a centimetre that exceeds the 5M-pair cap, and a valid body main certifies is refused by budget (estimated, not run).
- **(b) alone** clears the flap cheaply but leaves the walk's window open, and leaves a corner case undecided.

**The flap** (1.5 bands wide, far edge 1.5 bands past the plate's edge, certified by main):
- Edge against edge it is 1.5 bands from the plate's edge: clear.
- The surface under it is off the plate, by one point.
- Verdict: clears.

**What remains.** A gap within the trim's certified error of the band's top is refused as ambiguous, naming the part, the face and the gap. It is never a budget refusal.

**No clause text changes for item 1.** The sentence you approved already reads "bounded from below over that face's surface less what is decided outside its trim". The defect is in what "decided" was built to mean.

**Alternative: state the window as a limit.** It refuses a valid body main certifies and puts a code margin in the clause. Rejected.

### 2. An edge that meets what the two faces share

**Rule.** Such an edge may be within the band of the other face only on the stretch that runs out from where it meets what they share. Past where it first clears the band, it is asked what a part is asked. An edge that never clears is refused.

**Why.**
- A part within the band means its face ends before the gap to the other face has opened past the band: an unresolved sliver.
- The far stretch of a neighbour edge is in exactly that position. Only its first stretch is unavoidable, because every face is thin at its corner.

**What it is evidence of.** The clause concedes by geometry ("beside what two faces share they are within the band") but chooses what to ask by a key: whether the edge touches a shared vertex. The two disagree for an edge that leaves the band and returns.

**Examples.**
- *The control tongue*: a wall's edge leaves a shared vertex 6e-7 rad under the other face, stays in the band for 1.7 cm, and ends 6e-8 m clear. One stretch from the vertex: valid.
- *A curved edge that leaves, clears, and swings back to half a band*: refused, naming the edge, the face and the gap. Once the lever is removed, nothing else would stop it.

**No extent is decided.** Where the stretch ends is compared with nothing.

**Alternative: leave it legal**, on `[topology.census]`'s greatest-distance rule for cells that meet. The same near-touch would then be refused or certified according to whether the edge touches a shared vertex somewhere. I lean against.

**The need.** No body with such an edge exists yet. Straight edges on flat faces cannot return; curved edges or faces can.

### 3 and 4. The two sentences

- **Wholeness.** "Neither face lies wholly within the band of the other" is shown by any one point decided more than the band from the other face; the farthest point is only the best place to look. The implementer's reading is the design, on one condition: it refuses *as within the band* only where every point of the face is decided so. "No point found" is a budget refusal.
- **The formula.** Run × sine is the distance to the other face's *plane*, a bound from below, and only when the run is measured from the shared edge's line. "Taken as one from a right angle on" is no bound when the other face crosses that line past the edge's end. The plane distance needs no run and no angle, and the clause already covers it.

### Ratified text I would change (`[topology.tiers]`)

All of it is agent text you approved on PR 8452 ("this broadly makes sense", "sure, i think this makes sense").

- **Old:** "each part of either face's boundary that does not meet what they share (an edge with no vertex on it, a vertex off it) is more than the band from the other face".
  **New:** "each part of either face's boundary that does not meet what they share (an edge with no vertex on it, a vertex off it), and the rest of each edge that does, past where it first clears the band, is more than the band from the other face; an edge that never clears refuses".
- **Old:** "A face with no such part is asked the distance to the other face of its point farthest from what they share, which between flat faces is its run … taken as one from a right angle on."
  **New:** "A face with no such part is cleared by a point of it decided more than the band from the other face, and refuses as within the band only where every point of it is decided so."

**What you would be accepting.**
- Placement's margin moves from the band to the trim's certified error, for every reader of it. More surface is decided off its face, and the refusals that caused stop.
- A returning neighbour edge refuses by name.
- Your PR 7994 rule is unchanged: cells of the two faces still only clear.

**Confidence.**
- The window comes from placement's band margin, in both steps: sure.
- (a) closes it: likely.
- (b) removes the cost: likely for straight edges, unsure beside curved trims.
- Rule 2: likely.
- Items 3 and 4: sure.

## For the orchestrator

**1. What moves me, on item 1.**
- The other report's change is the root of the window, and mine was not. Every reader of placement inherits the margin, so the walk's distance arm keeps its window under my reading alone. I had filed that as a side row; it belongs in the fix.
- I withdraw "only shrinking placement's margin keeps two decisions stacked". With the margin at the certified error, the bound is certified and the band is asked once.
- I take its naming of the residue: a gap within the trim's error of the band's top refuses as ambiguous, not by budget.

**2. Whether each argument is answered by the other.**
- **Its "C patches one reader"**: right about my reading taken alone. Conceded.
- **Mine, "the cost stays"**: its report agrees ("Cost does not go away") and accepts a budget refusal. I do not accept it. A final state in which the flap passes only when short does not keep the promise that the report's own item 1 keeps. Cost of running is a property of the final state.
- **A fact its report does not have (read at `50b54a5ac9`).** Its unit note says "the station's point-in-face placement keeps its own margins". The station door is banded too:
  - `cell_region_lifted` calls `place(body, face, stored, at, band)`, which calls `contfp(…, band)`.
  - `contfp`'s boundary pre-pass escalates on an in-band margin; `.ok()` turns that into `None`, which is `Undecided`, and the cell is kept.
  - So moving only `Ball::clear_as` leaves a cell whose centre is within a band of the trim undecided, and the window does not move.
  - The margin has to move in both steps. Once the ball is certified clear of every edge and vertex, the station cannot be on the boundary, so the pre-pass is redundant and only the side is read. That is the "premise and its certificate" point of my first report; it completes the other report's change rather than competing with it.
- **One final state, two parts.** Placement at the certified error in both steps is the root of the window. The edge-against-edge reading with one placed point is the root of the cost.

**3. Text.**
- **Item 1**: I take "no clause text changes" and withdraw my rewrite of the "bounded from below…" sentence. The two-reading form belongs in the crate page.
- **Neighbour edges**: I take its sentence frame (a smaller edit). I keep "past where it first clears the band" over "past its first point decided more than the band": the second makes the rule depend on what a search happened to find.
- **Never clears**: I keep "an edge that never clears refuses". Its unit note concedes such an edge to "tier 3's wholeness and the certificate". I did not find that either reads it: the certificate proves only non-crossing, and wholeness is satisfied by a witness elsewhere on the face.
- **Wholeness**: I take its sentence whole. Its typed refusals are better than my "the payload should say which".

**The measurement: what I predict and what would change my recommendation.**
- **Run (a), only `clear_as` moved**: the window stays at (10ε, 20ε]. If it closes, my reading of the station door is wrong.
- **Run (a), both margins moved**: the window closes to about (10ε, 11ε], and the cost cases scale as length ÷ (gap − 11ε).
  - If the flap and the 1 cm cases clear well inside the gate's budget, part (b) is an optimisation and comes out of the decision.
- **Run (b)**: the straight cases in tens of pairs.
  - If the elliptic case still runs to 1e5 pairs, the bracket needs chord-and-sagitta enclosures. The design stands.

**Unchecked.**
- Whether the parity walk after the pre-pass (`carrier_loop_side`) has band-margined decisions of its own.
- The curved door (`curved_face_placement`); I read only the plane door.
- The flap's length, on which the estimate under (a) alone depends.
- Provenance of the band in placement: the checkout is shallow, and I found no ratified sentence for it either.
- Nothing was built or run.
