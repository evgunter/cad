# Reconciliation round 1, designer B

## Recommendation

1. **Sides: A's answer, with a stronger rule than A wrote (likely). I give up mine.** Tier 3′ reads the sides at every tie, between two solids as within one. The rule must be "every side of every tie is read, along all of it, the boundary curves of an area tie included". A's sentence, "a connected shell that holds a tie read Rest is outside", passes an overlapping body as written. A shell with no tie gets the one-point probe.
2. **Pairs: A's R1 (likely).** Every cross-solid pair in a group goes to the embedding question, planar pairs included.

You read our agreement correctly. One precision: an area tie does answer its own pair, because two faces on one carrier meet exactly where their regions overlap, and the confirmed record states that overlap. That is a complete reading of the pair, not an excuse from one.

## Two corrections to my first report

- **The I-profile is not what I said.** I said its boundaries meet only at stated places. They do not. Its end caps lie at z = 0 and z = 2, and the slab runs from z = −1 to 3. So each cap crosses the slab's faces y = 0 and y = 1 along x ∈ (0.5, 1.5), inside both faces, where no record states a meeting. The search refuses it under either answer to 1. The tracker's log-in-a-wall body is the same.
- **My fact 3 was misworded.** I removed only curve and point ties before placing the pieces. The contact area is then itself a piece lying on the other solid, never decided outside, so **no valid seat could pass**. Every tie's whole locus has to be removed, areas included.

## The body that tests question 1: the spool

The spool is a revolved I-profile, head and tail discs on a round waist. It runs through a slab **with no hole**, the discs seated on the slab's two faces. The boundaries meet exactly in two flat rings, both recorded with opposed senses. The waist wall meets each slab face only along a ring's inner circle, which is part of the tie. Nothing crosses elsewhere and no vertex is inside, yet the waist overlaps the slab.

- **A as written passes it:** the shell holds a tie read Rest.
- **A with the strong rule refuses it:** at the inner circle the waist wall leaves into the slab's material, at 90°.
- **Mine, corrected, refuses it:** a point of the waist wall is inside the slab.

The valid twin has a hole in the slab. Both pass it.

## The hand tests

"A+" is A with the strong rule; "B+" is mine with all loci removed.

| pose | A+ | B+ |
|---|---|---|
| tied along a closed curve: ball less tube (valid) | passes: the two wedges at the circle are apart | passes: one point per piece |
| the same kind, overlapping: the spool | refuses at the inner circle | refuses |
| tangent line from outside: kissing rods (valid) | passes: senses opposed, 1/r + 1/R > 0 | passes |
| tangent line, rod r in a wider bore R (valid) | passes if 1/r − 1/R is decided | the same, since the search needs that number too |
| tangent line, rod wider than the bore (overlap) | refuses: senses opposed, curvature sign negative | refuses |
| tangent line, rod inside a larger rod (overlap) | refuses at first order: senses agree | refuses |
| block seated on a plate, with its rim (valid) | passes: opposed area, each rim edge's walls leave outward | passes, after cutting the plate's face along the rim |
| I-profile (overlap) | the search refuses; so does the side at the waist edges | the search refuses |
| ball wholly inside a ball, touching at a point (overlap) | refuses: senses agree | refuses |
| ball in a cavity, touching its wall (valid) | passes; the untied outer shell is probed | passes |
| cube inside a cube, corner on a face from inside (overlap) | refuses, **only if the vertex tie's sides are read**; its confirm reads none today | refuses |
| `A ∖ B` of equal cylinders, two nodes (valid) | needs the second-order reading: the stubs' tangent cones are flat there | passes |
| seat across a groove between 1 and 2 bands wide (valid) | passes: the rim angle is read over the wall's depth | **never passes**: no point of the strip over the groove is more than a band from its rims |

- **An overlapping body passed:** A as written (the spool). Neither A+ nor B+ passes one here.
- **A valid body that can never pass:** B+ on the narrow groove; my fact 3 as first worded on every seat. A+ would refuse a touch whose sides tie beyond second order. The search might still certify such a point touch from its point key alone. I know of no door that builds one.

## The two sufficiency arguments

**Shared step.** Remove all ties from ∂A and ∂B. Given the search, each connected piece left misses the other boundary, so it lies wholly in or out of the other's material. If all are out and area ties are opposed, the overlap's boundary lies in curves and points, which cannot bound a non-empty bounded open set. So there is no overlap.

- **Mine holds once every locus is removed**, areas included, and both solids are placed.
- **A's does not hold as written; the spool is the counterexample.** The gap is "beside it": beside an area tie means across its rim, and opposed senses say nothing there.
- **A+ holds.** In a connected shell with any tie, every piece reaches some tie. If every side of every tie reads outside, each piece is outside beside one, hence everywhere.
- **One reading per run of a curve tie is enough.** Two sheets can swap sides along a shared curve only by meeting off it, which the search catches.

Both are likely: the topology is sure, but the ε conceded beside a tie is argued, not proved.

## Question 1: what moved me

- **My main reason was wrong.** I said everything beside a touch is in the band, so sides are only definite away from it. The ratified reading takes an angle over the cells' own extent (`[topology.census]`, d = r·θ), which is as definite as a far point. In the groove it is more so.
- **The local reader stays in any case.** `[topology.tiers]` has tier 3′ read the sides at every tie within a solid, and the search uses how the sheets leave there. My answer would add a second way to establish a side, plus a step that cuts faces along tie curves. A+ needs neither.
- **The reader is already of the right form.** `link::rest::one_material` checks that the material around a point is covered once. Two solids are apart at a point exactly when their links taken together pass that check. `link::second_order` has a case for lens-shaped links like the nodes'. That it reads the two stubs together is likely, not run.
- **It says more.** A refusal names the tie and the cells.

**What survives of mine:** the need to say what one Rest covers, which gave the strong rule, and the independence of a far point from a wrong local reader. The second is real but does not justify two readers.

**What A+ makes load-bearing.** These become prerequisites of the door census:
- `work/censusread/the-edge-edge-and-point-record-confirms-read-no-material-sides.md` (P1): the point, edge–face, vertex and crossing confirms read no side.
- `work/censusread/a-confirmed-face-pair-swallows-the-crossing-lanes-side-verdict.md` (P2): a confirmed seat drops side verdicts at its rim. That is the spool's failure, so I would raise it.
- The whole-link reading at a point (`sweep_self_touch_points`) is grouped per solid and must take both solids'. Two solids' links go to `rest::judge`, which refuses curved ones.

## Question 2: R1

- My first report already asked this of every pair. A's report adds the reason I would lead with: R2 splits one fact by surface kind, which PR 9621 rejected within a solid, where the question already reads planar pairs.
- R2's one real advantage is naming the owed record's cells. At an op's door the finding is the op's defect, so two faces and a place are enough.
- **Condition:** the separations arm 1 uses today stay as the walk's first test on a whole pair. In my probe a rod 2e-8 off a plate exhausted the budget on two pairs the census clears. Planar pairs that close need the same check, which I did not run. If they fail it, R2 is the fallback, and switching is a change of scope only.

## What the ratified text should say

**Principle:**
- Two faces of a body meet only where the body states it, whichever solids they belong to, and one search establishes that for every pair.
- A tie states where two cells meet and nothing else: neither a side, nor that their faces are apart elsewhere.
- The sides are read at every tie, along the whole of it and across its boundary. A side that cannot be read refuses.
- Two solids do not overlap when every tie between them reads apart and neither has an untied shell inside the other.
- What a failure means belongs to who asked. Within a solid it always refuses. Between solids it is the op's defect, or a finding where the overlap is between pieces of an assembly (PR 7068, unchanged).

**Today's means, marked as such:**
- the embedding question as the search, tier 3′ as the reader of sides, and second order as its limit;
- one point per untied shell (`clearance::buried`, with arm 2 merged into it);
- whole-face separations tried first, and embedding facts carried for unchanged pairs;
- the census's sweeps as what finds touches at a `⊔`;
- the finding's form (two faces and a place).

The sentence to replace is "asked of each solid against itself and never of two solids' faces". Its principle, that embedding is each solid's own promise, stays.

## Confidence and limits

- Strong rule over A's wording: **sure** (the spool). A+ over B+: **likely**. R1: **likely**.
- That every cross-solid tie kind gets a side reading: **likely**. The kinds are the in-solid ones, but several are open rows.
- My earlier probe certified the search at the cylinder nodes. It did **not** read the sides there, because the tied-point reading was still grouped per solid. Do not count it as evidence for A+.
- This round was by hand and by reading code. I built and committed nothing, and the probe directory is in place.
- Suggested test bodies: the spool with its holed twin, and the narrow groove.

