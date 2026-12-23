REPORT A: a-loops-direction

## Recommendation (likely)

**Read which way a loop goes round at a point that it goes round. If the loop encloses a point that lies definitely off it, its turn is its winding number about that point. If it encloses no such point, the geometry gives it no turn: the operation takes the order from its own record that the run retraces itself, or refuses.**

Why:
- **It is the exact condition.** While the loop moves by less than its distance to a point p, its winding number about p cannot change. If no enclosed point is farther than ε from the loop, moving each point by at most ε can exchange its two sides. So the turn is determined exactly when such a point exists.
- **It uses a real pointwise distance.** Call the diameter of the largest disc the loop encloses its **breadth**. Hold that against the band: breadth > Kε with K > 2 puts the disc's centre more than ε from the loop. DESIGN `[verdicts]` already requires K > 2, for the same reason.
- **It is well-posed at `f64`, with no interval arithmetic.** At such a point the winding number is a sum of angles that comes to a whole number. The worst departure I measured was 9e-16 of a turn. A signed area is a difference of large terms.

The order of questions, the same at every site:
1. **Topology.** Leave out each edge that the loop runs both ways. If nothing is left, the loop encloses nothing.
2. **Geometry.** If the breadth is definite, the turn is the winding about the disc's centre.
3. **Record.** Only in the boolean's ring lane: if the run lies within ε, at every point, of the ray or slit that the record names, use the record's order.
4. **Refuse**, with the lever "widen the region". No smaller tolerance is offered unless the breadth found would decide at one.

**Today's means for 2.** `f64` proposes places: from the midpoint of each edge, the largest disc touching the loop there. If none decides, halve the edges, up to a fixed count. The scalar `T` then checks two things at the place: its distance to each edge, and the winding. A bad proposal can only cause a refusal, never a wrong turn.

## Corrections to the premise

1. **The mean width never gave a wrong definite answer; its Zero did the harm.** For a simple loop, |2A|/P ≤ breadth, since A ≤ r·P for inradius r (sure). So today's Positive and Negative stand, and the new reading decides everything they decide. But "2A/P reads Zero" does not mean "encloses nothing", and that is how `ring_run_ccw` uses it.
2. **The real thin region is refused today, but mostly by a factor of about two.** A needle triangle's mean width is half its far side. The gap is large only when a long coincident stretch carries a small real region: a 1 m seam with a 1 µm square at its end has 2A/P = 1.1e-12, which reads Zero. In the ring lane a tie would then order it, without looking at the square. (I built this as a loop, not as a boolean.)
3. **In every sliver I drove through the kernel, an earlier decision refused first** (table below). I have no proof that one always does, so the reading must still refuse.
4. **An in-band ring winding is worded as a kernel defect** (`SelfCheck::RingWinding`, `Ending::Defect`), and a Zero as `JoinDesync`. A sharp knife edge just through a face is legal input with such a loop, so the ending should be the lever.

## Each site

| Site | What it asks | Undetermined loop |
|---|---|---|
| `ring_run_ccw` | the run closed by its chord, steps 1 to 4 | record if there is one, else refuse with the lever |
| `loop_sense`, `certify_section_area` | **one reading, not two**: the join reads the section loop's turn, keeps it on the completed section, and the finish and the section query read it from there. "Is there an area" is "does it have a turn". The two loops of a section are antiparallel, so one read serves both | refuse as a degenerate section |
| `loop_holds_outer` (plane) | **one turn, not two**: the new loop holds the old outer loop exactly when it runs clockwise about the old face's outward normal. The outer loop's own turn is the orientation rule, so nothing is measured. The curved arm already works this way | refuse |
| `merged_outline_ring` | the outline is the loop that turns counterclockwise. One found is enough: an undetermined loop beside it is a ring, where today it refuses the merge | refuse only if no loop is counterclockwise |
| `fate::ring_winding` | the same reader on the edges' own curves, in place of 7 samples on the closing curve and bare corners elsewhere | refuse |
| `contact::loop_turn` | the same reader. The source cap's turn needs no reading (orientation rule) | refuse, as now |
| Check 6, plane | the same reader; only a definite contradiction is a defect | exempt, as now: thinness is the census's question |
| `chart_side` | the same question in the chart, with the place's distance taken to metres near that place, not by the least stretch over the whole region (unsure how much of the tiling this retires) | exempt, as now |

- **Cylinder ring runs** (`chart_island_winding`): the unrolled chart is an isometry, so it is the same reader, and the closed-form section integral goes.
- **Sphere, cone, torus, spline** (`path_island_winding`): these already ask which side a point is on, not an area. They ask only at the chord's midpoint, and should try other edges when that place is in band.
- **Loops that wind round a closed chart** keep their integer winding count. They enclose no disc.

**What the ring lane knows without measuring.** The null edges' senses say which side of each edge is inside the other solid, but not whether that side is the bounded one. That is the only thing left to read. A tie (`PierceRingRecord::ties`) records that two germs leave along one ray, and their order. It does not record that the run stays on that ray, so that is the distance to ask: the run's farthest point from the ray. For a slit, either order is right (`glued_slit_roles` says so), once the run is shown to lie along it.

## Poses

ε = 1e-9, K = 10. The first table is a prototype at `f64` on polygons.

| Pose | 2A/P today | New reading |
|---|---|---|
| Case 1: strip 1 m × 2ε, and with its sides swapped | ±2.0e-9, in band | breadth 2ε, refuses |
| Case 1: horseshoe, sides 2ε apart | 2.0e-9, in band | breadth 2ε, refuses |
| Case 2: 20,000 segments split at two places | exact sign nonzero 82%, half positive; all Zero in the band | no turn found in the 1,000 run; the record decides |
| Case 3: retraced walks, 4 and 10 corners | nonzero 23% and 66% | nothing left after step 1 |
| Thin real: needle 1 m, far side 15ε | 7.5e-9, in band | breadth 15ε, counterclockwise |
| Thin real: 1 m seam and a 1 µm square | 1.1e-12, Zero | breadth 1 µm, correct turn |

**The kernel's own loops.** I dumped the loops that `loop_winding` read over part of topo's tests (both runs hit my time limit): 5,700 distinct.
- 5,548 straight-edged loops decide today. The new reading agrees on all of them, each at the first rung (edge midpoints).
- 15 refuse in band today and now decide, at breadth 10 to 11ε.
- 31 read Zero, 14 of them ring runs. All 31 lie exactly on a line, so the step 3 distance would read Zero on those runs.
- 24 have a curved edge and were not compared; 82 did not parse.

**The kernel on slivers:**
- **Boolean**: a 0.02 rad knife edge through a face, all three operations. Section strips from 2ε to 20ε refuse at `Containment` or `SectorSide`; under ε it ends as `UnpairedLooseEnds`, a defect; at 200ε it builds and passes the census.
- **Split** of the same knife: refuses at the edge's parameter span or at `SliverSector` up to 20ε, and builds at 200ε.
- **Needle prism**, far side 12 to 19ε: `profile`'s loop orientation refuses it on its mean width. At 25ε it extrudes and splits.

**Cost.** A typical loop takes one proposal: one pass over its edges to place the disc and one to check. An undetermined loop is quadratic in its edges: 1,500 discs for the 50-edge horseshoe.

## Text to change

**DESIGN `[topology.operators]`**, after "Orientation is one rule, and reversal is exact":

> **Which way a loop turns is read at a point it goes round.** An edge that a loop runs both ways bounds nothing and is left out. What remains turns the way it winds about a point that it encloses and that lies definitely off it: no movement within ε changes that winding. Where it encloses no such point, the geometry does not determine a turn. An operation then takes the order from its own record that the loop runs back along itself, once every point of the loop is shown to lie along what the record names, and otherwise refuses. Today's means: the point is the centre of a disc inside the loop, and the disc's diameter is the length held against the band.

- `[intrinsic.epsilon]`: no change. Its Not yet in `[tolerance.margins]` narrows as sites land.
- `loop_winding.rs`: the module docs' argument for the mean width goes, and so does the `2A/P` row in `docs/predicate-dimension-audit.md`.
- **Provenance:** the checkout is shallow. I found no Ev comment approving the words "decides nothing against ε" themselves; the quoted objection is about V/A. I kept the clause because it is right.

## What Ev decides, and what follows already

**One question:** approve the rule above, including that a loop with no definite point inside is refused even where the operands' faces would tell the side (alternative C)?

Already settled: the mean width goes (`[intrinsic.epsilon]`), a loop's sign is not guessed (`[intrinsic.no-guess]`), and there is no interval arithmetic at `f64` (PR 9892). The search for the place, the rungs and the merged reads are ours to change.

## Alternatives

- **A. Trust the area's sign with no band.** Simplest, but wrong in case 2: the sign is rounding 82% of the time. It is sound only where another decision has already shown every pair of the loop's edges apart. That is the implementer's ground, so **their sites need no change**.
- **B. Keep the area as a proof of breadth.** |2A|/P > Kε does prove the breadth definite, so the present code is sound once its Zero stops meaning "encloses nothing". This is the runner-up and the smallest state, and a good first step. It loses because it still decides on a mean width, refuses the thin real regions above, and keeps a separate area integral for the plane, the cylinder and the spline chart.
- **C. Sum the turns at the corners, from the faces' directions.** This decides the knife's 2ε strip, which breadth refuses. It loses because a corner that nearly doubles back is ambiguous by a whole turn, and because it needs the loop to be simple, which nothing has shown. What it saves is a face with two edges in band of each other, which `[topology.census]` refuses anyway.
- **D. Read the turn at one extreme corner.** It fails on the horseshoe: exchanging sides 0.2ε apart flips the topmost corner's turn while its margin stays at 2e-3.
- **E. Show every pair of the loop's edges apart, then trust the sign.** Coherent, but it is the census's question asked early, over all pairs, and it needs every curve pair read.

## Confidence

- **Sure:** the criterion; |2A|/P ≤ breadth; Zero is not "encloses nothing".
- **Likely:** the reader as designed; one reading for the section; one turn in `loop_holds_outer` (I assumed the old outer loop still obeys the orientation rule mid-operation, and did not test it).
- **Likely, not proved:** the proposals find a disc wherever today's code decides. No miss in 5,548 kernel loops or 1,173 random ones.
- **Unsure:** curved edges. Not prototyped; the design is to halve an edge until each piece's cover misses the point, then use the chord's angle.
- **One known cost:** near the threshold, breadth is up to 1.73 times stricter than the census's pair distance (an equilateral triangle). Such a loop has sides under about 2Kε.

## For the tracker (nothing filed)

- `SelfCheck::RingWinding` ends as a defect on legal input (correction 4).
- A sub-ε knife strip ends the boolean as `UnpairedLooseEnds`, a defect, where the input is a thin section.
- `profile`'s loop orientation refuses needle triangles with a far side up to 2Kε: the same class, on the implementer's side.
