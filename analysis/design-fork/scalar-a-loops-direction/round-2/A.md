ROUND 2 A: a-loops-direction

## What moved me

- **I give up the disc as the rule and take the solid ruling's form (fact 1).** I had not compared against it. A loop has no reason to be read by a different instrument from a shell. It needs one added condition (question 1).
- **B's objection of a second judge of thinness is right against my round 1.** My rule refused an equilateral triangle of side 12ε, whose every pair is apart. The new form refuses only on a pair.
- **B is half right about the record.** A record that names *edges* should come first. Today's tie names a direction at one vertex, so it must come last (question 2).
- **C's check 6 sentence is already answered by ratified text** (PR 9726, Ev, 2026-12-21, "sounds good!"): how far apart parts lie is not tier 3's question.
- **What I hold, against B:** the area's sign is not trusted while two of the loop's edges are in band of each other. The reason is a measured fact (question 1), not a wish to judge thinness.
- **Corrected from my addendum:** my re-posing of `chart_region_area` was too strict by a factor of two (question 6).

## 1. One dimension down

| The ruling for a shell | For a loop |
|---|---|
| A ray aimed at a face from beyond the shell | A ray in the loop's surface (or unrolled chart), aimed at each edge's midpoint in turn, from either side |
| The first nonzero running count of signed crossings is the side | The same count is the turn |
| Within the band of an edge: half a crossing for each face | Within the band of a vertex: half a crossing for each of its two edges |
| A corner or a wedge reads nothing | A ray that runs along an edge reads nothing |
| Refuses only on two faces that do not meet, in band | Refuses only on two edges that do not meet, in band |
| Where no ray reads, the volume's sign alone | Where no ray reads, the area's sign alone, **provided no two of the loop's edges are in band of each other** |

**Why the added condition.** A shell bounds something. A loop inside an operation may legitimately enclose nothing: C dumped 148 such runs, and I dumped 14 distinct ones. The ruling, taken whole, sends those to the sign:
- Out along one edge and back along two on the same line: every pair of edges meets, so no pair refuses. All 5,000 random cases fell to the area's sign, which was rounding.
- Two edges that do not meet, at a gap that reads *Zero*: the solid's reader treats that as a graze and goes on to the volume (`RayHit::pair_as`; read in the code, not run). That is safe at rest, where the gate finds the pair later. Here the sign would pick which cells become the new face.

So a Zero pair counts as a pair here. For two edges that meet, the number is the census's own (`[topology.census]`: the largest distance over the shorter one). The all-pairs check runs only when no ray read, which means tiny, needle-like or area-free loops.

**Checked** in an `f64` prototype on polygons:

| Set | Result |
|---|---|
| My kernel dump: 5,548 straight-edged loops decided today | all agree (5,530 by ray, 18 by area) |
| The dump's 15 in band today | all decide |
| The dump's 31 Zero, all on a line | all undetermined |
| 2,358 random thin loops with every pair apart, plus 26,024 tiny ones | none refused, none turned wrongly |
| 88,509 readings after moving every corner by ε | none reversed |

- **Two faults on the way, both useful to the implementer.** A crossing shallow to the ray must span the whole stretch where its edge is in band of the ray (`Crossings::push_span` already does this). My first version placed it at a point, and gave one wrong turn and two reversals. And the ray should only nominate a pair: the pair's own distance decides the refusal.
- **What it gives up:** of 886 thin random loops that hold a pair in band *and* have a clear lobe, the disc read all and the ray 707. Every one of the other 179 holds a pair in band.
- **Not prototyped:** curved edges. `curve_pair::meet` has a method for a line against every curve kind.

## 2. The runs with a record

**Order: records that name edges, then the geometry, then today's tie, then refuse.**

- **What a tie holds:** two strut halves at one ring vertex, and which germ is first clockwise. `tie_winding` checks only that *one end* of the run faces one of them. It says nothing about where the run goes next. So C's 15 are no contradiction: the tie answers another question.
- **What a record must hold to come first:** the two *edges* (the chord minted along each germ, or a slit's edge and its glued copy), decided one place, and which lies on which side. Then "the run is the chord's partner" is a lookup, the same step as dropping an edge run both ways. Nothing is measured again (`[verdicts.closeness]`).
- **Until the joiner records that,** a tie or slit answers only where the geometry read nothing *and* every point of the run lies within ε of what the record names.
- **Why C's version is not enough.** A run can leave the ring by a third germ, turn after 5ε, and run beside the chord on the *other* side from the tied germ. The tie's order is then wrong. The ε check catches this at 5ε and not at 0.5ε, which is why recording edges is the final state. (Constructed on paper, not built.)
- **In band, a record does not answer.** It records a Zero, and a structural act in band refuses (`[verdicts.consumers]`).

## 3. A second judge of thinness

- **In round 1, yes, but only for loops of two or three edges** (sure for straight edges). The largest disc in a loop of four or more straight edges touches two that do not meet, so its diameter is at least their distance. Triangles escape that: of 20,693 tiny legal ones, the disc refused 1,101.
- **Now there is none, by construction.** A refusal names two edges and their gap, both in band. The author is told which two edges to move apart, and is offered a smaller tolerance only where that gap would decide at one.
- **One strictness is left:** a run closed by its chord may be cut again, so its pair may not survive into the result. I accept that, because the order is needed now.
- C's 28 slabs exactly Kε thick are not this case. The ratified text asks for *more than* Kε, so the embedding question refuses them too.

## 4. A guess? (B's question, one line)

The ruling's first clause does not pass such a sliver at 5ε: the ray refuses on the pair and the volume is not asked. At 0.3ε the solid's reader would reach the sign, and question 1 says why an operation may not.

## 5. Check 6 and the face

- **C's sentence is a judgement of thinness, and it is not wanted.** `[topology.tiers]` now says "how far apart parts that do not meet lie is the embedding question's".
- **Check 6 stays exempt on an undetermined loop, and that hides nothing.** Undetermined now always means a named pair in band. For edges that do not meet, the planar arm being built for `tier3-never-checks-a-planar-loop-is-simple` refuses 5ε as undecided and hands a touch to the gate. For edges that do meet, it is the embedding question's "neither face lies wholly within the band of the other".
- **The frame round a hole:** both loops have a turn, so check 6 passes it.
   - On a plane it ends at check 9 (`RingMeetsOuter`, or `RingContactEscalated` in band).
   - Off a plane it ends at the embedding question, and earlier at check 9 once that arm exists.

## 6. The sites off the operations

| Site | Answer | Traced |
|---|---|---|
| `chart_region`'s orientation | **Delete the reading.** Order the polygon by the face's sense and the carriers' agreement. `DegenerateLoop` goes. | Every production caller of its doors is in `census.rs`, which runs after tier 3 has held the sense against the loops. Not traced: that every census door runs tier 3 on the same body first |
| `props` signs | **A measurement reads no sign.** The traversal carries the flux, and the area is an absolute value. Whether a hole turns against its face is check 6's: each hole's own turn against the outer loop's, by the one reader. Rims that wind are read together | `cylinder_face` and `cylinder_chart`: only the hole check reads a sign. Cone read, not traced. Sphere and torus not worked out |
| `face_extent` | **Remove the band.** Keep the defect for an enclosure wholly below zero | Its own body only |
| `chart_region_area` | **Its own row.** Proof of a shared area is a stretch of a ray inside both faces, longer than the band. My "point definitely inside both" would refuse a shared strip 15ε wide that passes today | `interior_witness` read; it declines off a plane |

## 7. Before the embedding question lands

- **Refusals that go:** needles and triangles between Kε and 2Kε; loops with a clear lobe and a thin tail; `face_extent` and the `props` signs on thin faces; `chart_region`'s orientation.
- **What would newly ship:**
   - *From the operations:* only a tail with a small lobe. The same tail with a larger lobe already ships today, so no new kind of body does. A run that is thin everywhere still refuses.
   - *From `props` and `face_extent`:* sliver faces and the cylinder frame, which nothing else refuses today.
- **So the order is:** operations now; `props` and `face_extent` after `embedgate`'s P0 row. No stop-gap is needed.

## 8. The words

One paragraph, in `[topology.operators]` after "Orientation is one rule", since it says how that rule is read off geometry:

> **A loop's turn is taken only from a reading that no movement within ε reverses.** Today's means is the reader of a shell's role one dimension down ([coincidence.booleans]): a ray in the loop's surface aimed at one of its edges, and the certified sign of its area where no ray reads and no two of its edges are in band of each other. An edge the loop runs both ways, or runs back along one that an operation recorded as the same place, encloses nothing, and its order is the record's. Where nothing reads, the operation refuses, naming the two edges.

`[intrinsic.epsilon]` needs no change. The *Not yet* in `[tolerance.margins]` narrows as sites land.

## The plan

1. **First unit: the reader, behind `loop_winding`'s two plane doors** (`planar_loop_winding_decided`, `planar_run_winding_decided`). It drops edges run both ways, and returns a turn or the pair. This converts plane ring runs, `loop_holds_outer`, `merged_outline_ring` and check 6. The ring lane asks the tie or slit only with the ε check above, and its refusal becomes a lever instead of a defect.
2. **The copies:** `loop_sense` and `certify_section_area` as one kept reading; `fate::ring_winding`; `contact::loop_turn`. After 1.
3. **Charts:** `chart_island_winding` and `chart_side`. After 1. The path readings on quadrics are not areas and stay.
4. **The joiner records the partner edges,** and the ε check goes. After 1.
5. **`chart_region`'s orientation deleted.** Waits on nothing.
6. **`props` signs and `face_extent`.** After 1 and `embedgate`.
7. **`chart_region_area`,** its own row.

**What unit 1 would undo if Ev rules otherwise:**
- "Trust the sign always": delete the pair refusal and the condition on the sign, one arm of the reader. Edges run both ways still drop, and the records then have to come first, so unit 4 becomes urgent.
- "The tie comes first": one call moves in `ring_run_ccw`.
- "A disc, not a ray": the reader's inside only; no caller changes.

## Final state

One reader answers which way a loop turns, in the form Ev ruled for a shell: rays first, refusing only on two edges in band of each other, then the area's sign where no such pair exists. Topology and records that name edges say what encloses nothing before anything is measured. No site holds an area against ε, and no site judges how thin a face or result is: tier 3 and the embedding question do that, by pairs.

**Confidence.** Sure: the added condition is needed; the tie names a vertex's order and not a run; check 6 stays exempt. Likely: the ray reader on straight edges, the order of work, the `chart_region` deletion. Unsure: curved edges, sphere and torus.

## Left for Ev, one question

You ruled that a shell's outside is read by a ray, which refuses only on two faces too close to tell apart, and by the sign of its volume where no ray reads. We would read which way a loop runs the same way, with one difference: **while an operation is still building, a loop may enclose nothing at all, and the sign of its area is then rounding. May the operation refuse there, naming the two edges that are too close, instead of trusting the sign?**

To mention, not ask: once the finished-body gate searches for near-meetings, measuring a sliver face gives its small area instead of refusing.
