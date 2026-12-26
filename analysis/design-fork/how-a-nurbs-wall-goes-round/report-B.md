# Designer B: how a NURBS wall goes round

## Recommendation (likely)

**One wall per run at every angle, with the same faces and edges as every other revolved wall.**

- **Full turn:** one face closed on one seam, which is the wrap edge and ends at the poles where the meridian reaches the axis.
- **Partial turn of any angle:** one face between the two caps.
- **Net:** the door mints a net that is one smooth rational map of the whole turn, so `[topology.conventions]` owes it no cut.

The reason: which faces a body has should follow from what the author wrote (a run, an angle), not from which net the door picked. A net that needs no cut exists for every angle, so any cut inside the turn would be one that neither the author wrote nor a reader needs.

Today's means is a turn direction parametrised by `s = tan(θ/4)`, with θ measured from the middle of the turn and `s ∈ [−tan(α/8), tan(α/8)]` for a turn of α. It is one quintic span; at the full turn its weights are 1, ⅕, ⅕, ⅕, ⅕, 1.

## Premise check

1. **"Which nets are smooth over how much of a turn" depends on degree, not on the circle.** One rational span with positive weights covers an arc below 180° at degree 2, below 240° at degree 3, below 360° at degree 4, and the full circle at degree 5. Nothing in the mathematics forces a cut. (sure; checked by arithmetic, below)
2. **The quintic is one construction for every angle.** A partial turn's net is the restriction of the full turn's map.
   - Circle residual is at most 1e-15 at 30°, 90°, 180°, 240°, 300°, 350°, 359.9° and 360°.
   - The smallest weight ratio falls from 0.99 at 30° to 0.20 at 360° and never reaches 0.
   - The quartic's ratio does reach 0 at 360°, which is why the degree is 5.
   - Across the full turn's seam the map is C¹ (the derivative is equal at both ends) and not C².
   - A 359.9° wedge and the full turn differ continuously. (sure)
3. **"Four quarter walls is the one full turn that works today" is a fact about readers.** The one-wall refusals are two open rows: `every-driven-boolean-on-a-closed-spline-wall-refuses` (P1) and `a-closed-collapsed-side-has-no-turn-or-side-reading` (P2). Both were filed from walls that are not revolves (a barrel, a NURBS cone), so they are owed whatever this fork decides. Four walls routes the revolve round them. Designer §4 says not to weigh that.
4. **The four-way cut of the textbook quarter net comes from how the rule is read.** The quadratic net with double knots is C¹ as a map at its joints (equal end speeds; only the second derivative jumps). The kernel cuts there because the rule is read "by its knot structure", exactly and on no band (Ev, PR 5913; commit `059d89a175d`, "except when not C¹"). That rule is right for a foreign net. A minting door chooses its net.
5. **What the issue is evidence of:** nothing in the tree constructs "the net of a turn". The probe hand-built four different ones, and the wall count was read off each. The missing part is one constructor of the turn's chart, with topology independent of it.

## The rule, and ratified text

**Rule proposed:** a door that mints a net mints one that owes no kernel cut. The cuts of `[topology.conventions]` are for carriers the kernel was handed, not for ones it chose.

- It follows from "Maximal faces and maximal edges", and from the sweep README's "Walls: one per run" ("they make no edge that a merge would have to undo").
- I would add it as one sentence beside the cut clause. That text binds future work, so it is Ev's to sign.
- No ratified decision changes. `[surfaces]` ("the exact rational `Nurbs` surface", Ev PR 7289, commit `86377cd798b`) stands. The sweep README's "A full revolve sweeps every wall in one band… the smallest sphere is one face, one edge and two vertices" then holds for an egg as written.
- The quintic, the `tan(θ/4)` map and any knot refinement are the current means, and should be written as such.

## The recommended final state

**What it makes true**

- **An egg is one face, one seam edge and two pole vertices.** A vase wall is one face, with its seam the strut's wrap edge and two full-period rims. A wedge wall of 30° or 300° is one face.
- **`RevolvedKind::Full` and `Partial` carry it with no new field.** `walls`, `rims` and `meridians` per canonical segment already describe it.
- **A kind change moves no cell.** A segment going arc → ellipse arc → spline, or an ellipse arc's centre crossing off the axis (`Spheroid` ↔ `Nurbs`), changes only the surface slot. `[verdicts.consumers]` calls the stored kind of a wall a "lane choice" that "makes no cells one"; here the neighbouring choice changes no cell either. Every name survives. (likely: I read the clause, not the name-resolution code)
- **The angle is not a topological parameter.** No predicate sits at 90° or 180°, which are the angles authors actually write.
- **One home for the turn's chart** (`[one-way]`). The revolve, the path sweep's arc leg, the loft's turn, and import's rest case of `SURFACE_OF_REVOLUTION` (`a-surface-of-revolution-is-refused-at-import` says "the rest is an exact rational NURBS") all call one constructor, so the kernel's own export reads back as the body it wrote.

**What it leaves possible that should not be:** nothing new.

**What it leaves as it is**

- A foreign file that writes the same locus on a quarter net still imports as four walls (PR 5913). That is true of every foreign net and is not this fork.

**Consequences to state plainly**

- **The control hull is loose.** At the full turn the quintic's hull reaches 4.12 R (1.36 R at 180°, 1.08 R at 90°), so hull-based boxes are loose until subdivided. This is a property of the net, not the map: the same map with single knots inserted (C⁴ by knot structure, so no cut) has hull 1.05 to 1.11 R at four spans. How many single knots is a measurement, and no topology rides on it.
- **Chart speed varies 2:1 round a full turn**, against about √2:1 on a quarter net. Mesh sizing and marching see it.
- **A rational meridian gives weights varying along both parameters under every option.** `a-spline-wall-whose-weights-vary-along-both-parameters-has-no-ring-winding` is hit regardless.

**Reversible:** yes. Cutting a wall later is a split along iso lines; the map stays.

**Feasibility, separate from the ranking**

- The full turn cannot meet the unit's "at rest at every lane scalar" until the two closed-wall rows in premise 3 land. Until then the door refuses the full turn typed, naming them (`Refusal::Unbuilt`).
- Partial turns do not wait on those rows. Only the quarter has been measured.
- I would not mint four walls in the interim. That would write names and goldens for a body the final state does not have.

## Worked example

Profile: line, spline, line, closing on the axis (an egg-ended plug), revolved 360°.

- **Recommended:** the spline's wall is one face. Its rim against the cylinder wall is one closed circle edge. The author fillets "the rim" as one edge.
- **Four walls:** the rim is four edges, and four vertices stand on the cylinder's rim, which the cylinder never had.
  - Replace the spline with an arc: the four rim edges, three meridian edges and three faces vanish. The fillet's reference resolves to nothing, at a flip the author sees only as "I changed a curve".
  - Change the angle from 90° to 91°: a wall is born.
  - A level plane cut gives a section disc bounded by four arcs where a sphere gives one circle.

## Alternatives, and why each lost

1. **Four quarter walls (quadratic nets).** The only full turn that passes every stage today, with tight hulls and the textbook net.
   - Topology depends on kind (see the worked example).
   - A partial turn's wall count steps at 90°, 180° and 270°, the most commonly written angles, where the verdict sits in its own band. Either a sliver wall appears at 90° + δ, or the pieces are equal and every edge moves when the count steps.
   - Its cuts are neither authored nor needed by a reader of a net the kernel could have chosen, so it is against "Maximal faces".
2. **Two half walls (cubic, weights 1, ⅓, ⅓, 1).** Same defects with a threshold at 180° and one unauthored meridian. Measured worse than four: its own export refuses at import, and it refuses at `Interval`.
3. **One wall, but the net left to each door.** Loses to `[one-way]`: the revolve, sweep, loft and import would each draw the turn their own way, and two nets of one locus are what `two-faces-on-one-spline-surface-are-not-read-as-one` (P0) cannot yet compare.
4. **A `Revolved { meridian, axis }` surface kind** with chart (θ, v), exactly periodic.
   - Attractive: latitude circles are exact, no weight varies both ways, and it is STEP's own entity.
   - It contradicts the `[surfaces]` sentence Ev ruled a month ago (PR 7289) and that clause's test for a kind: "a line meets it in a closed form and a plane cuts it in a curve kind that exists". A revolved spline fails the test, so the kind would buy a row in every pair table and still march.
   - It does not answer the loft or the sweep along a curve. I would not reopen it. (likely)
5. **Read C¹ off the map instead of the knots**, so the quarter net needs no cut. Deciding C¹ of a map is a measurement with a band; the structural reading is exact (PR 5913). It would also leave the door free to pick any net. Lost.

## Confidence

| Claim | Confidence |
|---|---|
| One wall per run at every angle | likely |
| A single-span positive-weight net exists for every angle; C¹ at the seam | sure (arithmetic) |
| Names survive a kind change under it and not under four walls | likely |
| The one-wall refusals are the two rows named and nothing deeper | unsure (the Result itself says "likely" for the pole row) |
| A partial one-span wall above 90° passes what the quarter passes | unsure (unmeasured) |

## What the orchestrator needs

**Not measured, and worth a probe cell before the `[ev]` PR claims feasibility:**
- a 270° one-span quintic wedge at every stage;
- the full quintic with three single knots inserted, against the bare span. The Result's "one wall refuses at rest / every level cut refuses" may partly be the loose hull and not only the closed chart.

**Assumed, not checked:**
- that a closed `Nurbs` chart's seam, being an edge, is outside "strictly inside its cell", so C¹-but-not-C² at the seam owes nothing;
- that `chart_singularity` reads a quintic pole row of six coincident points as it reads a quadratic one.

**Brief:** no error found. The statement's "a fact of the construction" is the sentence I would not carry into the PR unqualified (premise 1).

**Off the question:**
- `a-surface-of-revolution-is-refused-at-import` (P3) should name the shared turn constructor as its rest case once this lands.
- Nothing filed; I am read-only here.

Scratch script: `/tmp/claude-0/s/130945223317/scratchpad/fork-turn-B/turn.py`
