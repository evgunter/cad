# Designer report: two straight edges crossing within the band of an end

## Recommendation (likely)

**The premise is out of date, and what is left is a different reader.** The edge–edge question in the brief was answered on main on 12-25 (PR 11045). What still refuses pose w60 a4 is the census's edge-against-face reader. The fix belongs there: that reader should take the one curve-and-face reading that the Boolean already uses. The operation's records are right as they are, and the Boolean needs no change.

The rule behind it: **a meeting belongs to the smallest cell that holds it, and where a meeting lies along a cell is never decided against ε.**

- Two cells come within ε of each other over a stretch. If the stretch reaches a vertex or edge bounding either cell, the meeting is that bounding cell's.
- The pair meets "inside both" only where the stretch stays past K·ε from everything that bounds either.
- A bounding cell in the gap (between ε and K·ε) refuses, naming it.
- The stretch's length is ε / sin(angle of approach). That is not a distance between points of the model, so nothing is decided on it.

**For Ev or the orchestrator:** the orchestrator can settle the code fix. I would put one clarifying sentence for `[topology.census]` to Ev separately (below); the fix does not wait on it.

## Premise check, measured on HEAD `2c30bba7eb`

I ran the row once at ε = 1e-6 in a worktree of my own, then once more with a temporary print at the cross-solid backstop. Both are removed.

1. **The edge–edge crossing no longer divides by the sine.** `crossing_run` (`census.rs`) reads each end's distance from the other edge's line. An end within ε of that line means "no crossing: the meeting is that end's touch". The curve-pair table's `run_on_curve` does the same. This is PR 11045, closing `work/censusread/a-crossing-read-of-two-edges-answers-wrongly-where-their-vertices-rounding-is-divided-by-a-small-sine.md`. The row's `span_reading` and `pm_census_ee_span` no longer exist in the census.
2. **Pose w345 a3.8 now passes tier 3′ with no findings.** The `SHIPS_A_FINDING` pin is stale: the run says "the pinned findings moved (0 findings, pinned 1)".
3. **Pose w60 a4 stops differently from its pin.** Both unions give one finding: `CensusUndecidable` on the two solids, `MayOverlap`, "another finding left their boundaries unchecked". The pinned `ThinInBand` face-pair finding is gone.
4. **The finding behind it is an edge–face escalation, not an edge–edge one.**
   - `CensusEscalated { Edge(25v1), Face(1v1) }`, predicate `topo::ContainRead::Vertex`, margin `2.0404594e-6`.
   - In `cube ∪ prism` it is `Edge(13v1)` against `Face(7v1)`, with the same margin.
   - Nothing else stands for the pair.
5. **The row's numbers hold.** 2.0405e-6 × sin 5.625° = 2.0e-7, and the w345 pin's place is 1.0186e-5. I did not re-measure the 2e-7 offset directly.

**What the escalation is (likely; read from the code and the margin, keys not resolved to coordinates).** The cube's edge E has its ends on opposite sides of the plane of the prism's top face, so pass 4 takes its transversal branch (`EfPair::on_signs`):

- `pierce_span` places the pierce point q at `t = r₀/lever`, a quotient by the sine of the 5.625° between E and the plane.
- `pierce_inside` asks the point-in-face door where q lies.
- That door's boundary pre-pass asks first which vertex holds q. q is 2.04e-6 from V, in the gap, so it refuses.
- `pierce_inside` then discards the answer's cell anyway: it keeps only `at == In`.

At w345, q is 1.02e-5 from V, past K·ε. It reads on the top edge T, which is "not In", so the pair is clear.

**What this is evidence of.**

- **Two readings of one fact.** The census's planar edge-against-face lane has its own reading of "how a span meets a face": a quotient-placed point plus a point-in-face query. `geom-brep`'s curve-and-face reading (`curve_face::boundary`, `cross`) answers the same question, and the Boolean builds from it (`boolean/carrier_cross.rs`). Inside the band they decide differently, which is `[one-way.readings]`'s stated hazard.
- **A tie-break the answer does not depend on.** The census's reading asks vertex-or-edge when it only needs inside-or-not (`[verdicts]`, "An instrument represents no tie-break the band forbids it to make").
- **A decision on a non-distance.** It compares a place known to ε/sin θ against ε (`[intrinsic.epsilon]`).

## What the meeting is

Take the model as ε fixes it: every point may move by less than ε.

- V is 0.2ε from E, so V is on E. That is a Zero, and it is on record.
- T leaves V at 5.625°. Its far end is 0.2 m off E's line, which is definite.
- The exact crossing of T and E, and E's exact pierce of the top face, both lie in the one stretch where E is within ε of the top face. That stretch is ±ε/sin θ ≈ ±1.0e-5 about q, and it holds V.
- Moving V by 0.2ε onto E removes both. So neither is a fact of the model: they are V's touch seen twice more.

The design pages already say this:

- `crates/geom-brep/README.md`, "A curve and a face": "an end owns what is joined to it … however far off it was found. Otherwise one touch near a vertex would be counted twice."
- The same section: "Where the span is certified to stay on the surface from the crossing to a point where it meets the boundary, the two are one meeting, and it stands at that point."
- `[topology.census]`: "Near what two cells share every pair is within the band whatever its angle; that neighbourhood is no coincidence, and the census does not measure its extent."

**What the operation records:** what it records today, the vertex–edge record (V, E), with the top edge on the cube's near face and its other end on that face. It records nothing for T×E and nothing for E×top face.

**What the census reads:** (V, E) confirmed; T×E "no crossing, the end's touch" (on main); E×top face "no pierce: the crossing is joined to the boundary and stands at V" (the fix).

Both poses then pass by one rule, and the 5.625° / 1.125° difference decides nothing. That is what `[tolerance]`, "There is no angular tolerance", asks for.

## The answers as final states

**A. Pass 4's transversal lane reads the one curve-and-face reading (recommended).**

- Order: the span's ends, then the face's boundary through the curve-pair table, then the inside, with the end rule and the boundary-before-inside rule.
- A meeting comes back owned: inside the face is a pierce finding; on a boundary edge it is pass 5's; at a vertex it is pass 2's.
- An end or boundary cell in the gap refuses, naming it (`CrossWhy::End`).
- `pierce_span` and `pierce_inside` go.
- Makes true: the gate and the door cannot disagree in band about a span and a face, and no census answer rests on a quotient-placed point.
- Leaves possible: honest refusals where a bounding cell is in the gap. PR 11045's note has one such case, two edges opening from a corner with ends up to K·ε short.
- Reversible: yes.
- Not checked: that `curve_face`'s line-against-plane arm serves every pair this lane reads today, and what it costs at box scalars.

**B. Keep the lane; make its question two-valued.** `pierce_inside` asks "inside, past the band of the whole boundary" and never "which cell".

- Fixes w60 and removes the tie-break.
- Keeps the second reading and the quotient-placed point.
- Counter-case (likely, not run): an edge passes 0.2ε from a boundary edge at 1° to the plane. Its exact pierce lies about 11ε inside the face. B reports an interior pierce, which "no record makes valid". The model at ε has an edge–edge meeting on the boundary, which A returns.
- Acceptable only as a step towards A.

**C. The operation records more**: a (T, E) crossing, or an (E, top face) record.

- It records a meeting that ε does not determine.
- It counts one touch two or three times.
- At w60 the place that says which record is owed is itself in the gap, so nothing is decided.
- It is the old w345 pin's reading ("a contact the Boolean owes a record for"), which main has already left.

**D. The Boolean refuses the pose.**

- Every pointwise distance here is Zero or definite: 0.2ε, and the far ends. Only a derived place is in the gap, and no answer depends on it. `[intrinsic.no-guess]` is not engaged.
- It would refuse at 5.6° and build at 1.1°, which is an angular tolerance by another name.

**E. A record excuses the pair.** The census skips E against the faces round V because (V, E) is on record.

- Contradicts topo README C2: "A record licenses a coincidence, and never a side … it excuses no meeting and no face from being read".
- Ownership should come from the geometry, as A and PR 11045 have it.

**F. Leave it.** The gate refuses a body the door built, with the right volume, on a question its topology does not pose (`[verdicts.closeness]`, last sentence). Not coherent.

## Ratified text

Nothing ratified makes this hard. A applies `[one-way.readings]`, `[verdicts]` and the `geom-brep` end rule.

**One gap I would close, as a question for Ev.** `[topology.census]` says "one number per pair of cells … for cells that share nothing it is their least distance … a Zero is a coincidence, which the op … records". Read alone, that makes E×top face a Zero owed its own record: the least distance is 0.2ε. The row's 12-23 section and the w345 pin both read it that way. The clause does not say whose a Zero is when it is reached at a bounding cell.

Proposed sentence, in principle-first form:

> A meeting is the smallest cells' that hold it. Where two cells come within ε only over a stretch that reaches a cell bounding either, the Zero is that bounding cell's, and the pair has none of its own. How far such a stretch runs is no distance of the model, and is not read.

It generalises the clause's "near what two cells share" sentence from cells that share something to cells tied through a bounding cell. That extends ratified text, so it is Ev's. It can go as its own small `[ev]` PR after the fix.

**Provenance.** The checkout is shallow: `git log -S` shows every phrase added at 12-22/23 grafts. I could not tell whether Ev wrote the end rule or the census clause in person.

## For the orchestrator

- **I saw the row's "The options" heading line**, in grep output. It says only that several answers are viable and that the row is `design: true`. I did not read the section.
- **Brief's errors:**
  - The w345 finding is no longer shipped.
  - The w60 stop is no longer the `ThinInBand` face pair or an edge–edge span.
  - The layer in question is pass 4, not pass 5.
- **Both pins in `crates/sweep/tests/near_tangent_pierce_poses.rs` are stale on HEAD.** The nightly at 1e-6 will be red on them whatever is decided here.
  - The w345 entry of `SHIPS_A_FINDING` should come out. Its doc comment's claim, a crossing owed a record, is the reading A rejects.
  - The `pinned_red::row` text should move to the `MayOverlap` stop until the fix.
- **The row's 12-23 section should get a dated correction**: PR 11045 retired the edge–edge cause, and the remaining cause is `ContainRead::Vertex` under pass 4's pierce.
- **Off the question:** the refusal shown to the caller names only the two solids. The escalation that caused it, with edge, face and margin, is dropped. That is `work/censusread/an-escalated-census-finding-names-no-pair.md`; this pose is a second witness for it.
- **The same shape may remain elsewhere.** `ef_cuts` / `order_cuts` order quotient-placed cuts along an edge by `SpanGap`. The censusread row names two more: a chart region's outline crossings, and a ray's edge pass. I did not examine them.
- **Confidence:**
  - sure: items 1–3 of the premise check, and that `pierce_inside` discards the cell.
  - likely: that Edge 25 is E and Face 1 is the prism's top face; that A's reading returns "at V" for this pose (read from the docs, not run); B's counter-case.
  - unsure: the cost of A at enclosure scalars.
