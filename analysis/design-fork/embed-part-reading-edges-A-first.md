## For Ev

**Asked: two rulings and two wording fixes.**
1. **Near the other face's edge: keep the promise as written** ("more than the band clears it"). The window between one and two bands is a defect in how the bound is built, not a limit to state. (likely)
2. **An edge that meets what the two faces share is asked too**, past where it first clears the band. (likely)
3. **Wholeness** is "one point more than the band from the other face". The implementer's reading is the design. (sure)
4. **The flat-face formula** ("its run … times the sine … taken as one from a right angle on") comes out of the clause. (sure)

**Terms.**
- *Band*: ε to K·ε, 1e-8 m (ε = 1e-9 m, K = 10).
- *Part*: an edge or vertex of one face's boundary that does not meet what the two faces share.
- *Trim*: a face's boundary; the surface the face lies on continues past it.
- *Placement*: the tree's reading of whether a patch of surface is on its face, off it, or undecided.
- *Neighbour edge*: an edge that is not shared but ends at a shared vertex.

### 1. A part near the other face's edge

**Premise corrected.** On PR 8452 this was put to you as a stated limit ("valid but refused between one and about two bands"). I should not have offered it as one. The rule has no such window; one way of building its bound does.

**What the evidence is of: the band is spent twice (sure, read from the code).**
- To leave out surface outside the trim, the reading asks placement. Placement calls a patch "outside" only when it clears the trim *by the band*. So surface up to one band outside the edge is always kept.
- Then the distance to what is kept is asked against the band again. A part needs two bands to clear.
- `[tolerance.measure]` already forbids this: "any bound a kernel decision stands on … is refined against that decision, never to a resolution chosen ahead of it."
- In the code, placement fuses two things. One is a premise: a connected patch that holds no point of the trim lies wholly on the face or wholly off it, and one point says which. The other is one way to certify that premise: the patch clears the trim by the band.
- Every reader built on placement inherits the blind band, the walk's own distance reading included. Two coplanar faces across a 15 nm slot would be refused by budget on main (read, not run).

**Recommended final state.** A part's least distance to the other face is the lesser of two readings.
- **To that face's boundary**: edge against edge, curve against curve. This is `[topology.census]`'s number for two edges that share nothing, and it needs no placement.
- **To that face's inside.** Once the first reading is more than the band, the surface within the band of the part cannot hold any of the trim. So it lies wholly on the face or wholly off it, and one point of it says which. No margin is asked a second time.

It finds no nearest point, as you asked on PR 8452.

**The flap** (1.5 bands wide, far edge 1.5 bands past the plate's edge, which main certifies):
- Boundary reading: 1.5 bands, to the plate's edge. Clear.
- The surface under the far edge is off the plate, by one point.
- Verdict: clears, as it does on main.

**Cost.**
- The measured blow-up (part length ÷ (gap − band); 5M pairs for a 1 cm part at 3 bands) comes from filling the gap between two curves with square cells of surface.
- Curve against curve does not have that shape. Two straight edges have a closed form.
- How it runs beside a curved trim is unmeasured (unsure).

**Alternatives.**
- *State the window as a limit.* A valid body that main certifies is refused, and the cost stays.
- *Only shrink placement's margin from the band to ε.* The window narrows to (10ε, 11ε], but the cost stays and the two decisions stay stacked.

### 2. An edge that meets what the two faces share

**Rule.** Such an edge may be within the band of the other face only on the stretch that runs out from where it meets what they share. Past where it first clears the band, it is asked what a part is asked. An edge that never clears is refused as within the band over its whole length.

**Why.**
- A part within the band means its face ends before the gap to the other face has opened past the band: an unresolved sliver of material or of gap.
- The far stretch of a neighbour edge is in exactly that position. Only its first stretch is unavoidable, because every face is thin at its corner.
- Certifying a near-touch inside the band also contradicts the clause's own "A reading inside the band refuses as ambiguous, never as Holds".

**What it is evidence of.** The clause sorts whole edges by a key ("meets what they share" or not). What matters is a property of each point. An edge is long, and meeting the shared vertex at one end says nothing about its far points. A part is then the case with no first stretch, so one sentence covers both.

**Examples.**
- *The control tongue*: a wall's edge leaves a shared vertex 6e-7 rad under the other face, stays in the band for 1.7 cm, and its far end is 6e-8 m clear. One stretch from the vertex: valid.
- *A curved edge that leaves, clears, and swings back to half a band*: refused, naming the edge, the face and the gap. Once the lever is removed, nothing else would stop it.

**No extent is decided.** Where the stretch ends is never compared with anything. Only the order along the edge is used.

**Alternative: leave it legal.** `[topology.census]` asks an edge that shares a vertex with a face only for its greatest distance. Under that, a second near-touch within the band is certified. I lean against.

**The need.** No body with such an edge exists yet. Straight edges on flat faces cannot do it; only curved edges or faces can.

### 3 and 4. The two sentences

- **Wholeness.** The clause's own ask is "neither face lies wholly within the band of the other". One point of the face more than the band from the other proves that. "Its point farthest from what they share" was a search hint written as a definition. A part or neighbour edge that cleared is already such a point.
- **The formula.**
  - Run × sine is the distance to the other face's *plane*. That is a bound from below on the distance to the face, at the planes' own acute sine.
  - "Taken as one from a right angle on" is not a bound when the other face crosses the shared line past the edge's end (the tongue's shape).
  - As a bound that only clears, at the acute sine, it is sound, and it is already covered by "bounded from below over that face's surface". It needs no sentence.

### Ratified text I would change (`[topology.tiers]`)

All of it is agent text you approved on PR 8452 ("this broadly makes sense", "sure, i think this makes sense"). Your own words there asked only whether a nearest point was needed.

- **Old:** "each part of either face's boundary that does not meet what they share (an edge with no vertex on it, a vertex off it) is more than the band from the other face".
  **New:** "each edge of either face is more than the band from the other face over all of it but the stretch that runs out from where it meets what they share until it first clears the band (an edge that meets nothing shared has no such stretch; one that never clears refuses), and so is each vertex off what they share".
- **Old:** "bounded from below over that face's surface less what is decided outside its trim, and from above by points decided on the face, so nothing asks where on the face the least is attained."
  **New:** "the lesser of its distance to that face's boundary, read edge against edge, and its distance to the face's inside; where the first is more than the band, the surface within the band of the part holds none of that boundary, so it lies wholly on the face or wholly off it, and one point of it says which."
- **Old:** "A face with no such part is asked the distance to the other face of its point farthest from what they share, which between flat faces is its run … taken as one from a right angle on."
  **New:** "Neither face lies wholly within the band of the other: one point of each more than the band from the other shows it, and an edge or vertex that cleared is such a point."

**Confidence.**
- The band is spent twice, and the promise should stand: sure and likely.
- The two-reading form closes the window: likely (argued, not built).
- Its cost beside curved trims: unsure.
- Rule 2: likely.
- Items 3 and 4: sure.

## For the orchestrator

Nothing was built. I read: `[topology.tiers]`, `[topology.census]`, `[tolerance.epsilon]`, `[tolerance.recourse]` and `[tolerance.measure]` on `origin/main`; `cell_region.rs` and `part_distance_probe.rs` at `50b54a5ac9`; the M5 log entry; PR 8452's comments.

**Checked in the tree.**
- `cell_region_lifted` drops a cell only on `decide(row, Margin::of(distance − reach), band) == Ok(Sign::Positive)` for every edge and vertex, then one centre station. That is the premise and its certificate fused.
- The probe keeps `Inside` and `Undecided` cells. Its boundary arcs give "points on the face only", so they feed the bound from above and never the bound from below. The boundary reading I recommend is absent from it.

**The measurement that decides item 1's cost.**
- Run near-run's curve-against-curve bracket (`NearRun::of`) from the part to each boundary edge of the other face, on M5's cost cases: the 0.8 m part at 3.5 µm; 1 cm at 2 and 3 bands, straight and beside the elliptic edge; the flap.
- Then place one point of the surface under the part.
- Expect the straight cases at a few pairs.
- If the elliptic case still runs to 1e5 pairs, the bracket needs a chord-and-sagitta enclosure, not boxes.

**The residue to pin.**
- With the point door still margined at the band, a part more than 0.87 band above the surface and under a band outside the edge can stay undecided.
- It closes only when the door takes the caller's certificate that the patch is trim-free.
- That door change is the root fix.
- It also bears on the P0 row (a station 8.9e-10 m off a trim taken as on the face): the same placement, read the other way.

**Item 2, how it might be read (not normative).**
- From the shared end, the edge is certified leaving the other face. This is the sign the certificate already reads along a vertex piece's edge axis, `Zero::Point`.
- That continues up to a point certified clear. The rest is asked as a part.
- Where leaving is not certified before clearing, cut or refuse.
- A fixture needs a curved edge. The plane builder makes none, so this waits on one.

**Brief, checked or not.**
- The flap on main, the window and the costs are the lanes' numbers. I re-ran none.
- The flap is valid by the clause: its far edge is 1.5 bands from the plate's own edge.
- "The reading Ev was shown as a stated limit": my text on PR 8452 offered it, and I withdraw that.

**Off the question.**
- **File:** the walk's distance arm has the same one-to-two-band window between faces that do not meet. A sub-two-band slot between coplanar faces is the row. Read, not run.
- **The second-order sentence** in `[topology.tiers]` ("the angle is zero … half the run squared times their relative curvature passes by more than the band") still uses "the angle" and "the run". With the formula sentence gone, "the angle" has no antecedent. Its gate is a length gating a proof, which the clause now forbids. It belongs to the lever-removal unit's row.
- **`[topology.census]`** answers "whether they meet anywhere else" by the largest distance, which is complete for straight cells only. I leave it; rule 2 puts the rest on the embedding question.
- **The wholeness refusal:** "no such point was found" merges "in the band" with "budget ran out". Under `[tolerance.recourse]` (i) one story is fine, but the payload should say which.
