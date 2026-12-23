ROUND 2 C: a-loops-direction

## What moved me

**I take the shell ruling's form, and my disc goes.** The kernel reads a loop's direction off a ray aimed at one of its edges, refuses only on a pair of edges, and falls back to the sign of the area where rays meet only corners. Fact 2 and B's objection are right: my "twice the distance to the loop" was a second judge of thinness.

Answered or withdrawn, of my own:
- **The clear point and its width.** It refused loops whose every pair is definite (question 3).
- **My tier 3 sentence**, "a face covers some point clear of its boundary". It was a thinness test on a face (question 5).
- **"Tie or slit, whether zero or in band."** A record answers only for a pair that reads Zero (A's point).
- **Asking `face_extent` as a clear point.** A and B are right that it goes.

Kept: geometry before the record; no direction from a sign that rounding could have chosen; one reading for the section.

**What I ran.** A 2-D version of the ruled reader (`f64`, straight edges only, ε = 1e-9), on poses and on the distinct loops I dumped from the kernel in round 1. Of 37,982 distinct loops, 6,623 have a curved edge and were not read. Of the other 31,359:

| Today, by `2A/P` | The ray reader |
|---|---|
| 31,116 definite | 31,115 same direction. The other is a fixture that is not flat and crosses itself |
| 142 in band | 83 decided, same sign as the area; 59 refuse on a pair |
| 100 Zero | 100 refuse on a pair |
| 1 with no normal (NaN) | not a reading |

All 148 zero ring runs end on a pair whose number is exactly 0. All 24 runs with a tie and a real region are decided by a ray.

## 1. One dimension down

| The ruling, for a shell | For a loop |
|---|---|
| A ray aimed at one of its faces | A ray in the face's surface, from outside the loop, aimed at the middle of one of its edges, at 60° to that edge's normal. The first ray that reads answers |
| Signed count of crossings | The same. The first nonzero count is the direction |
| Meeting an edge within the band counts half for each face | Meeting a vertex within the band counts half for each of its two edges |
| Refuses only on two faces that do not meet, crossings in band | Refuses only on **two edges whose one census number is not definite** |
| A corner or a wedge reads nothing | The same |
| No ray reads: the volume's sign, by its enclosure alone | No ray reads and no ray met such a pair: the area's sign, by its enclosure alone |

An edge that the loop runs both ways is dropped first. A record may answer for the pair before the refusal (question 2).

**It is stricter than the shell in two places, both on the pair:**
- **Edges that meet can be a pair.** Two arcs over one chord, 0.3ε apart, share both ends. "Do not meet" would call them a corner and hand the loop to its area. `[topology.census]` already gives such a pair a number: the largest distance over the shorter cell.
- **A Zero is a pair too.** `side_reader::aimed_ray` sets a ray aside on a Zero gap, and the volume then answers. For a loop that is case 2, where the sign is rounding.

The reason for the difference: an operation builds cells on the answer, and it is the operation that knows its own coincidences. A shell is read when it is finished. I think the shell reader has the same hole (a lens-shaped shell thinner than ε, read from the code and not run); it wants a row.

## 2. The runs with a record

**Geometry first, then the record.** `ties` holds two strut halves and their order round one vertex. `tie_winding` checks only that an end of the run faces one of them. So a tie says how two sections *leave* the vertex, and not that the run comes *back* along the other one.

All 24 runs come from one test, `a_flush_partner_over_two_lumps_touching_along_an_edge_builds`. The one I looked at goes round a 0.3 m × 1 m rectangle: its chord leaves along the tied ray, and the run goes round the rest of the face.

**What a run needs before a record may answer:** the ray's refusal names two edges, and the record must be about those two. Today's test for that is A's: the pair reads Zero, and the run lies within ε of what the record names. An in-band pair is not the coincidence that the record states, so it refuses.

**What would let the record come first:** the joiner keeping, for each chord, the germ it serves, and for each edge copy, the slit it copies. "This run is that germ's chord, retraced" is then a lookup by key. The record and the ray could no longer disagree, and the order would stop mattering. I would do that as a later unit.

## 3. A second judge of thinness?

- **In my round 1 design, yes.** An equilateral triangle of side 12ε has a disc 6.9ε wide, so I refused it. Its edges' pair number is 10.4ε, definite.
- **In this design, no, by construction.** A refusal names a pair whose own census number is not definite. No other refusal for thinness exists.

| Pose | Reads |
|---|---|
| Strip 1 m × 0.3ε, 3ε | refuses, naming the two long sides |
| Strip 1 m × 6ε, 9ε, 12ε | direction, right both ways round |
| Triangle, 1 m base, 9ε high | refuses on the pair, 9.0ε |
| Same, 12ε and 18ε high | direction |
| Equilateral, side 10.5ε / 12ε | refuses on the pair, 9.1ε / area's sign, right |
| Needle, 1 m, far side 12ε | direction |
| 1 m tail 0.3ε wide, 1 µm square lobe | direction, off the lobe |
| Horseshoe, sides 2ε apart | refuses, naming the pair |
| Case 2, 20,000 runs | all refuse on a Zero pair, so the record answers |

The 28 slabs exactly Kε thick now read. The author of a refused loop is told which two edges are too close, and how far apart they are.

**It can be laxer than the gate, never stricter.** At 60° the gap along the ray is twice the strip's width, so strips from 5ε up read here. That is safe: moves of ε cannot swap sides 5ε apart. The gate judges the pair.

## 4. A guess?

Yes: trusting the sign of an unrecorded 0.3ε sliver is a guess, though a repeatable one. B is right that `f64` reads the *stored* sign correctly. But stored points are only promised within ε, so the stored sign is not the geometry's.

What is built on it: which half of the split face is the new face and which keeps the old key, which loop is the outline and which a hole, and which side is kept. If it is wrong, a person sees a missing or inside-out face, or a later operation's error far from the cause.

`[verdicts.consumers]` does allow refusing at the gate. That is enough only when the gate asks about that pair, and today it does not. Even then the gate reports the result's cells, not the operands' two edges that the author can move. The ray already has the pair in hand, so refusing there costs no extra search.

## 5. Check 6 and the face

**My sentence was a judgement of thinness. It is not wanted beside the embedding question, and I withdraw it.**

Check 6 uses the same loop reader:
- A definite wrong direction is a defect, as now.
- A loop that ends on an unrecorded pair refuses as undecided, as check 7 does for a solid. This is not a new threshold: the pair is one that the embedding question refuses.
- Of 47,282 outer loops, I expect it to newly refuse none. The only candidates are the 60 zero-area pillow digons, which tier 3 already refuses.

**The frame, 0.3ε wide:** both loops read, check 6 passes, and the embedding question refuses the outer edge and the hole edge as a pair. On a plane, check 9's contact arm refuses it earlier. Off a plane, only the embedding question will.

## 6. The sites off the operations

| Site | Answer | Traced |
|---|---|---|
| `chart_region` orientation | Delete the measurement. The loop's role and the face's sense give it, and check 6 has held them to the geometry | `chart_region_overlap` is called through `RegionLane`, by the census. Not traced: `glued_pair_overlap`, or whether every body there has passed tier 3 |
| `props` signs | Flux needs no side on a cylinder. A hole's direction is compared with the *outer loop's* (A), each by the reader; on a finished body, both are the stored role and sense | Cylinder. Not the cone, torus or sphere |
| `face_extent` | Delete, with its `DegenerateFace`. An enclosure wholly below zero stays a defect; one that holds zero refines, then refuses as the quadrature's (B) | Its body, not its callers |
| `chart_region_area` | Not a direction: it asks whether two faces share an area. A's pose is right, a point definitely inside both, and `interior_witness` already searches for one. Give it a row of its own | `shared_area` only |

## 7. Before the embedding question lands

Refusals that go, and what then ships:
- **Real thin regions** (triangles, needles, the lobe): correct to ship.
- **Loops with a bad pair that another ray reads past** (the 0.3ε tail, a strip of 5 to 10ε): these would ship with the right direction, but thinner than the gate will allow.
- **The off-plane frame**, once `props` and `face_extent` stop measuring: it would ship. This is the one that matters, because nothing else catches it.

**Order that avoids the last:** do the operation sites now, and hold the `props` and `face_extent` changes until the embedding question is asked at the gate. The second group does not justify waiting: `2A/P` catches it only where a site happens to read that loop, and its direction is right.

## 8. The words

In `[topology.operators]`, as A proposes, after "Orientation is one rule":

> **Which way a loop turns is read as a shell's role is** ([coincidence.booleans]): from outside it, off a ray aimed at one of its edges, and off the certified sign of its area where rays meet only corners. An edge that it runs both ways is left out. The reading refuses only on two of its edges that are not definitely apart ([topology.census]). Where those two are one place by a record, the record gives the order.

Nothing in tier 3 changes. `[tolerance.margins]`'s *Not yet* shrinks as sites land.

## The plan

1. **First unit: the planar reader, and `ring_run_ccw`'s planar lane.** Drop both-way edges, cast the ray, then record or typed refusal. It touches `loop_winding.rs` and `boolean/join.rs`, and replaces the match on an error's message text with the named pair. It is right by itself: it fixes the order of tie and geometry, and the refusal that today reads as a kernel defect.
2. **The other planar operation sites:** the section's one reading, `loop_holds_outer`, `merged_outline_ring`, `fate::ring_winding`, sweep's `loop_turn`. The copies of the sum go. Waits on 1.
3. **Check 6 on a plane, and the cylinder's chart** (an isometry, so the same reader). Waits on 1.
4. **`chart_region`'s orientation.** Waits on 3, which is what makes role and sense trustworthy.
5. **The other curved lanes.** `path_island_winding` already asks which side a point is on, not an area, so it can stay until then.
6. **`props` and `face_extent`.** Wait on `embedgate`.
7. **The joiner's lineage**, making the record a lookup. Waits on 1.

**If Ev rules otherwise, what the first unit undoes:** for B's answer (never refuse here), one arm, where a pair with no record would take the area's sign. If the record is to come first, one swap, but only after unit 7. The ray and the area fallback stand either way.

## Confidence

- `sure`: a refusal always names a pair that is not definite; geometry before today's tie.
- `likely`: the design as a whole; the area's sign is safe where it is reached, since every pair the rays met there was definite.
- `unsure`: curved edges and charts, not prototyped in this form. The largest distance between two arcs that meet needs a closed form or a search.

## Final state

An operation reads a loop's direction as the kernel reads a shell's role. It drops the edges that the loop runs both ways, aims a ray at an edge from outside, and takes the first nonzero count. If rays meet only corners, it takes the area's certified sign. If a ray meets two edges that are not definitely apart, and no other ray reads, the operation's record of that coincidence gives the order, and without one it refuses, naming the two edges. Check 6 reads a finished face the same way. How thin a face or a body is stays the embedding question's alone. No mean width decides anything.

**Left for Ev, one question:** You ruled that a shell's inside is read by a ray, refusing only when two of its faces are too close to tell apart. Should a loop on a face be read the same way, so that an operation stops when two edges of the loop are too close to tell apart, and names them? The alternative is to go on with whichever side the stored numbers give, and leave the finished-body check to refuse the result.
